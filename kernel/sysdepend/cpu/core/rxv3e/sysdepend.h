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

/*
 *	sysdepend.h (RXv3e)
 *	System-Dependent local defined
 */

#ifndef _SYSDEPEND_CPU_CORE_SYSDEPEND_
#define _SYSDEPEND_CPU_CORE_SYSDEPEND_

/*
 *    Reset Handler (reset_hdl.src)
 */
IMPORT void Reset_Handler(void);		/* Reset Handler */

/*
 *    Exception Handler (exc_hdr.c)
 */
IMPORT void SuperVisorInst_Handler(void);	/* Supervisor Instruction Exception */
IMPORT void AccessInst_Handler(void);		/* Access Instruction Exception */
IMPORT void UndefinedInst_Handler(void);	/* Undefined Instruction Exception */
IMPORT void FloatingPoint_Handler(void);	/* Floating Point Exception */
IMPORT void NMI_Handler(void);			/* NMI Handler */

IMPORT void Default_Handler(UW intno);	/* Default HLL Interrupt Handler (Undefine Interrupt) */

/*
 * Dispatcher (dispatch.S)
 */
IMPORT void knl_dispatch_entry(void);		/* dispatch entry */
IMPORT void knl_dispatch_to_schedtsk(void);	/* force dispatch */

/*
 * Interrupt Control (interrupt.c)
 */
IMPORT FP knl_int_vect_ram[N_INTVEC0];		/* Interrupt Vector table (RAM) */
#if !USE_STATIC_IVT && !USE_KNL_VECTBL
IMPORT const FP *knl_fsp_int_vect;		/* Original FSP vector table */
#endif
IMPORT FP knl_hll_inthdr_ram[N_INTVEC0];		/* HLL Interrupt Handler Table (RAM) */

IMPORT	W knl_int_nest;			/* Interrupt nest counter */

IMPORT void knl_systim_inthdr(void);		/* System-timer Interrupt handler */

/*
 *	Kernel start routine (sys_start.c)
 */
IMPORT void knl_start_mtkernel(void);

/*
 * Task context block
 */
typedef struct {
	void	*ssp;		/* System stack pointer */
} CTXB;

/*
 *	Control register operation
 */
#if defined(__CCRX__)
#pragma inline_asm knl_set_intb
static void knl_set_intb(UW intb)
{
	mvtc r1, intb;
}


#pragma inline_asm knl_get_intb
static UW *knl_get_intb(void)
{
	mvfc intb, r1;
}

#else
Inline void knl_set_intb(UW intb)
{
	Asm("mvtc %0, intb" :: "r"(intb) : "memory");
}

Inline UW *knl_get_intb(void)
{
	UW	*intb;

	Asm("mvfc intb, %0" : "=r"(intb));

	return intb;
}
#endif

#endif /* _SYSDEPEND_CPU_CORE_SYSDEPEND_ */
