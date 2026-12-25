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
#ifdef EK_RX74M

/*
 *	hw_setting.c (EK-RX74M)
 *	startup / shoutdown processing for hardware
 */

#include "kernel.h"
#include <tm/tmonitor.h>

#include "sysdepend.h"

/*
 * Startup hardware
 */
EXPORT void knl_startup_hw(void)
{
	/* Release CMTW0 module stop */
	out_w(MSTPCRF, in_w(MSTPCRF) & ~MSTPCRF_MSTPF13);	/* Clear MSTPF13 */
	(void)in_w(MSTPCRF);					/* Read back MSTPCRF */

#if USE_PTMR
	/* Release TMR0 to TMR3 module stop */
	out_w(MSTPCRF, in_w(MSTPCRF) & ~(MSTPCRF_MSTPF7 | MSTPCRF_MSTPF6));	/* Clear MSTPF7 and MSTPF6 */
	(void)in_w(MSTPCRF);							/* Read back MSTPCRF */
#endif /* USE_PTMR */

	startup_clock();			/* Startup CPU Clock */
}

#if USE_SHUTDOWN
/*
 * Shutdown hardware
 */
EXPORT void knl_shutdown_hw( void )
{
	disint();
	shutdown_clock();

	while(1);
}
#endif /* USE_SHUTDOWN */

/*
 * Re-start hardware
 *	mode = -1		reset and re-start	(Reset -> Boot -> Start)
 *	mode = -2		fast re-start		(Start)
 *	mode = -3		Normal re-start		(Boot -> Start)
 */
EXPORT ER knl_restart_hw( W mode )
{
	switch(mode) {
	case -1: /* Reset and re-start */
		SYSTEM_MESSAGE("\n<< SYSTEM RESET & RESTART >>\n");
		return E_NOSPT;
	case -2: /* fast re-start */
		SYSTEM_MESSAGE("\n<< SYSTEM FAST RESTART >>\n");
		return E_NOSPT;
	case -3: /* Normal re-start */
		SYSTEM_MESSAGE("\n<< SYSTEM RESTART >>\n");
		return E_NOSPT;
	default:
		return E_PAR;
	}
}

#endif /* EK_RX74M */
