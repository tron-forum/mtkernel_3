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
 *	sys_timer.h (RXv3e)
 *	Hardware-Dependent System Timer (SysTick) Processing
 */

#ifndef _SYSDEPEND_CPU_CORE_SYSTIMER_
#define _SYSDEPEND_CPU_CORE_SYSTIMER_

/*
 * Timer start processing
 *	Initialize the timer and start the periodical timer interrupt.
 */
Inline void knl_start_hw_timer( void )
{

	/* set Timer Count */
	out_h(CMTW_IOR(0), CMTW_IOR_CMWE);					/* Enable compare match */
	out_w(CMTW_COR(0), SYSCLK_PCLKB/CMWCR_DIV/1000*TIMER_PERIOD - 1);	/* Set compare value */

	/* Interrupt is Enable, Set Frequency Dividing */
	out_h(CMTW_CR(0), CMTW_CR_CMWIE | CMTW_CR_CKS_PCLKB8);	/* Set periodic 32-bit mode */

	/* CMWI0 Interrupt Enable, Interrupt Level is INTPRI_MAX_INT_PRI. */
	EnableInt( INTNO_SYS_TICK , INTLEVEL_SYS_TICK);

	/* Start timer count */
	out_h(CMTW_STR(0), CMTW_STR_STR);		/* Set STR bit */
}

/*
 * Clear timer interrupt
 *	Clear the timer interrupt request. Depending on the type of
 *	hardware, there are two timings for clearing: at the beginning
 *	and the end of the interrupt handler.
 *	'clear_hw_timer_interrupt()' is called at the beginning of the
 *	timer interrupt handler.
 *	'end_of_hw_timer_interrupt()' is called at the end of the timer
 *	interrupt handler.
 *	Use either or both according to hardware.
 */
Inline void knl_clear_hw_timer_interrupt( void )
{
	/* Nothing required to do at this point */
}

Inline void knl_end_of_hw_timer_interrupt( void )
{
	/* Nothing required to do at this point */
}

/*
 * Timer stop processing
 *	Stop the timer operation.
 *	Called when system stops.
 */
Inline void knl_terminate_hw_timer( void )
{
	DisableInt( INTNO_SYS_TICK );	/* Disable timer interrupt */

	out_h(CMTW_STR(0), 0);	/* Stop timer count */
	out_h(CMTW_CR(0), 0);	/* Disable compare match interrupt */
}

/*
 * Get processing time from the previous timer interrupt to the
 * current (nanosecond)
 *	Consider the possibility that the timer interrupt occurred
 *	during the interrupt disable and calculate the processing time
 *	within the following
 *	range: 0 <= Processing time < TIMER_PERIOD * 2
 */
Inline UW knl_get_hw_timer_nsec( void )
{
	UW	ofs, max;
	BOOL	unf;
	UINT	imask;

	DI(imask);

	max = in_w(CMTW_COR(0)) + 1;			/* Timer Count */
	do {
		unf = CheckInt(INTNO_SYS_TICK);		/* Get Interrupt Status */
		ofs = in_w(CMTW_CNT(0));		/* Current Count */
	} while ( unf != CheckInt(INTNO_SYS_TICK));	/* Check Interrupt Status */
	if ( unf != 0 ) {
		ofs += max;
	}

	EI(imask);

	return (UW)((UD)ofs * 1000 * CMWCR_DIV / (SYSCLK_PCLKB/MHz));
}

#endif /* _SYSDEPEND_CPU_CORE_SYSTIMER_ */
