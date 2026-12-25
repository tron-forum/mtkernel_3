/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.09.B0
 *
 *    Copyright (C) 2026 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2026/12.
 *
 *----------------------------------------------------------------------
 */

#include <sys/machine.h>
#ifdef CPU_CORE_RXV3E

/*
 *	dispatch.S (RXv3e core)
 *	Dispatcher
 */

#define	_in_asm_source_

#include <sys/machine.h>
#include <config.h>
#include <tk/errno.h>
#include <sys/sysdef.h>
#include <sys/knldef.h>

#include "offset.h"

	.extern	Csym(knl_tmp_stack)
	.extern	Csym(knl_dispatch_disabled)
	.extern	Csym(knl_ctxtsk)
	.extern	Csym(knl_schedtsk)
	.extern	Csym(knl_lowpow_discnt)
	.extern	Csym(low_pow)
#if USE_DPFPU
	.extern	Csym(knl_dpfpu_ctxtsk)
#endif

/* ------------------------------------------------------------------------*/
/*
 * Dispatcher
 *	dispatch_to_schedtsk:
 *		Destroys the current context and forces dispatch to "schedtsk".
 *			Called directly by a jump (jmp), but does not return.
 *			Called with an undefined stack state (undefined 'ssp').
 *			Called when interrupts are disabled.
 *	dispatch_entry:
 *		Normal dispatch processing.
 *	ret_int_dispatch:
 *		Called when dispatch is required with "tk_ret_int ()".
 *
 *	Contexts to save
 *		Saves registers other than SP to the stack. Save the SP to TCB.
 *
 *		   High Address	+---------------+
 *				| SPSW(32bit)	| Saved by interrupt entry
 *				| SPC(32bit)	| routines until here.
 *				+---------------+
 *				| R15		|
 *				| R14		|
 *				| R13		|
 *				|  :		|
 *				| R3		|
 *				| R2		|
 *	Saved to TCB  SP =>	| R1		|-> If USE_FPU,	  | R1		  |-> If USE_DSP,  | R1		   |
 *		    Low Address	+---------------+	 SP =>	  | FPSW	  |		   | ACC1	   |
 *						      Low Address +---------------+	SP =>	   | ACC0	   |
 *										       Low Address +---------------+
 */
	.globl Csym(knl_dispatch_to_schedtsk)
	.globl Csym(knl_dispatch_entry)
	.globl Csym(ret_int_dispatch)

	.section .text
Csym(knl_dispatch_to_schedtsk):				// Forces dispatch entry
	; During interrupt disable (PSW.IPL=INTPRI_MAX_INT_PRI)
#if USE_USP
	mvtc	#(Csym(knl_tmp_stack) + TMP_STACK_SIZE), usp	// Set temporal stack
	setpsw	U					// Select USP
	mvtc	#INTSTACK_TOP, isp			// Set interrupt stack
#else
	mov.l	#(Csym(knl_tmp_stack) + TMP_STACK_SIZE), r0	// Set temporal stack
#endif

	mov.l	#Csym(knl_dispatch_disabled), r1
	mov.l	#1, [r1]				// Dispatch disable

	mov.l	#Csym(knl_ctxtsk), r7			
#if USE_DBGSPT != 0
	mov.l	[r7], r2				// r2 := ctxtsk
#endif
	mov.l	#0, [r7]				// ctxtsk = NULL
	mvtipl	#0					// IPL = 0 (Lowest level)
	bra	l_dispatch1

Csym(knl_dispatch_entry):				// Normal dispatch entry
	// During interrupt disable (PSW.IPL=INTPRI_MAX_INT_PRI)
	mvfc	psw, r1
	xchg	[r0], r1
	push.l	r1

Csym(ret_int_dispatch):					// tk_ret_int() dispatch entry
	// During interrupt disable (PSW.IPL=INTPRI_MAX_INT_PRI)
	pushm	r14-r15
	mov.l	#Csym(knl_dispatch_disabled), r15
	mov.l	#1, [r15]				// Dispatch disable
	pushm	r1-r13					// Context save

#if USE_FPU						// Save FPU registers
	mvfc	fpsw, r1
	push.l	r1
#endif

#if USE_DSP						// Save DSP registers
	mvfaclo #0,a1,r2
	mvfachi #0,a1,r3
	mvfacgu	#0,a1,r4
	pushm	r2-r4
	mvfaclo #0,a0,r2
	mvfachi #0,a0,r3
	mvfacgu	#0,a0,r4
	pushm	r2-r4
#endif

	mov.l	#Csym(knl_ctxtsk), r7
	mov.l	[r7], r2
	mov.l	r0, (TCB_tskctxb + CTXB_ssp)[r2]	// Save SSP to ctxtsk's TCB

	mvtipl	#0				// IPL = 0 (Lowest level)
l_dispatch1:
	mvtipl	#INTPRI_MAX_INT_PRI		// Interrupt disable

	mov.l	#Csym(knl_schedtsk), r2
	mov.l	[r2], r6
	cmp	#0, r6				// ? schedtsk == NULL
	bne	l_dispatch2			//	No. goto l_dispatch2
						//	Yes.
	// Move to power saving mode because there are no tasks to perform.
	mov.l	#Csym(knl_lowpow_discnt), r1 
	mov.l	[r1], r1			// Is 'low_pow' disabled?
	cmp	#0, r1
	bne	l_dispatch11

	mov.l	#Csym(low_pow), r1
	jsr	r1				// Move to power saving mode. call low_pow().
l_dispatch11:

	mvtipl	#0				// Interrupt enable (PSW.IPL = 0)
	bra	l_dispatch1

l_dispatch2:					// Switch to 'schedtsk'
	// During interrupt disable (PSW.IPL=INTPRI_MAX_INT_PRI)
	mov.l	r6, [r7]				// ctxtsk := schedtsk
	mov.l	(TCB_tskctxb + CTXB_ssp)[r6], r0	// Restore SSP from TCB

	mov.l	#Csym(knl_dispatch_disabled), r2
	mov.l	#0, [r2]				// Dispatch enable

#if USE_DPFPU						// Restore DPFPU register (only for TA_COP2 task)
	mov.l	TCB_tskatr[r6], r1
	and	#0x4000, r1				// ? TA_COP2 (0x00004000)
	beq	l_dispatch_dpfpu_end			// No.  Skip DPFPU operation.

	mov.l	#Csym(knl_dpfpu_ctxtsk), r1
	mov.l	[r1], r2
	cmp	r2, r6					// ? schedtsk == dpfpu_ctxtsk
	beq	l_dispatch_dpfpu_end			// Schedtsk holds the DPFPU, NO operation needed.

	cmp	#0, r2					// Is dpfpu_ctxtsk == NULL
	beq	l_dispatch_dpfpu_restore		// No save needed.

	mov.l	(TCB_tskctxb + CTXB_ssp)[r2], r0	// Restore SSP from dpfpu_ctxtsk's TCB
	dpushm.d	dr0-dr15			// Save DR0-DR15
	dpushm.l	dpsw-decnt			// Save DPSW,DCMR,DECNT
	mov.l	r0, (TCB_tskctxb + CTXB_ssp)[r2]	// Save SSP to dpfpu_ctxtsk's TCB

l_dispatch_dpfpu_restore:
	mov.l	r6, [r1]				// dpfpu_ctxtsk := schedtsk
	mov.l	(TCB_tskctxb + CTXB_ssp)[r6], r0	// Restore SSP from TCB(schedtsk)
	dpopm.l	dpsw-decnt				// Restore DPSW,DCMR,DECNT
	dpopm.d	dr0-dr15				// Restore DR0-DR15

l_dispatch_dpfpu_end:
#endif

#if USE_DSP					// Restore DSP register.
	popm	r2-r4
	mvtacgu	r4,a0
	mvtachi r3,a0
	mvtaclo r2,a0
	popm	r2-r4
	mvtacgu	r4,a1
	mvtachi r3,a1
	mvtaclo r2,a1
#endif

#if USE_FPU					// Restore FPU register.
	pop	r1
	mvtc	r1, fpsw
#endif

	popm	r1-r15				// Restore context.
	rte

	.end

#endif	/* CPU_CORE_RXV3E */
