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
 *	reset_hdl.S (RXv3e)
 *	Reset handler
 */

#define	_in_asm_source_

#include <config.h>

#if !DONT_USE_RESETHDR

#include <sys/sysdef.h>

/*
 * ---------------------------------------------------------------------- 
 *	Entry Point at Reset
 * ----------------------------------------------------------------------
 */
	.section .text
	.global Csym(Reset_Handler)

	.extern Csym(reset_main )

Csym(Reset_Handler):
	mvtc	#INTSTACK_TOP, ISP		/* initialise interrupt stack pointer */

	mvtc	#_exvectors_start, extb		/* setup exception vector */
	mvtc	#_rvectors_start, intb		/* setup interrupt vector */

	mvtc	#FPSW_VAL, fpsw			/* setup FPSW */

	mov    #Csym(reset_main),r7		/* goto reset_handler main routine  */
	jsr    r7				/* no return */

loop_here:
	bra loop_here

	.end

#endif /* !DONT_USE_RESETHDR */
#endif	/* CPU_CORE_RXV3E */
