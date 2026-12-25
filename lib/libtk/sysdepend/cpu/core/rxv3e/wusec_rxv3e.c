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
 *	wusec_rxv3e.c
 *
 *	Micro Wait: Busy loop wait time in micro-sec (RXv3e Core)
 */

#include <tk/tkernel.h>

/* Use only after the CMTW0 system timer has started. */
LOCAL void wait_us( UW usec )
{
	UW	max, pre, cur, ofs, rem, period;

	/* Convert wait time to counts */
	max = in_w(CMTW_COR(0)) + 1;		/* Read counter cycle */
	period = TIMER_PERIOD * 1000U;
	/* The first count may cover only part of a timer clock. */
	rem = (UW)(((UD)max * usec + period - 1) / period) + 1;

	cur = in_w(CMTW_CNT(0));

	for ( ;; ) {
		pre = cur;
		cur = in_w(CMTW_CNT(0));

		ofs = (pre <= cur) ? (cur - pre) : (max + cur - pre);
		if ( ofs >= rem ) {
			break;
		}
		rem -= ofs;
	}
}

/* maximum time (in microseconds) that wait_us() can handle at a time */
#define WAIT_US_STEP 10000

EXPORT void WaitUsec( UW usec )
{
	for ( ; usec >= WAIT_US_STEP; usec -= WAIT_US_STEP ) {
		wait_us(WAIT_US_STEP);
	}
	wait_us(usec);
}

EXPORT void WaitNsec( UW nsec )
{
	for ( ; nsec >= (WAIT_US_STEP * 1000); nsec -= (WAIT_US_STEP * 1000) ) {
		wait_us(WAIT_US_STEP);
	}
	wait_us(nsec / 1000 + 1);
}

#endif /* CPU_CORE_RXV3E */
