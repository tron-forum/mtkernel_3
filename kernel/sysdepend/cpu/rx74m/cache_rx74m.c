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
#ifdef CPU_RX74M

/*
 *	cache_rx74m.c (RX74M)
 *	Cache control
 */
#include <tk/tkernel.h>
#include <kernel.h>
#include "sysdepend.h"
#include "cpu_status.h"

#if USE_CACHE && CPU_HAS_CACHE

/* ------------------------------------------------------------------------ */
/*
 * Check cache control range
 */
LOCAL BOOL knl_check_cache_range(UW addr, SZ len)
{
	if(len <= 0) {
		return FALSE;
	}
	if(addr >= INTERNAL_RAM_START && addr < INTERNAL_RAM_END) {
		return (UW)len <= INTERNAL_RAM_END - addr;
	}
	if(addr >= CODE_MRAM_START) {
		return (UW)len - 1U <= CODE_MRAM_LAST - addr;
	}

	return FALSE;
}

/* ------------------------------------------------------------------------ */
/*
 * Operate on enabled D-cache
 */
LOCAL void knl_control_dcache(UW mode)
{
	if((in_w(OACACTL) & OACACTL_EN) != 0) {			/* Check D-cache enable */
		while(in_w(OACAFCT) != 0);			/* Wait for idle */
		out_w(OACAFCT, mode);				/* Start D-cache operation */
		while(in_w(OACAFCT) != 0);			/* Wait for completion */
	}
}

/* ------------------------------------------------------------------------ */
/*
 * Clean D-cache with interrupts disabled
 */
EXPORT void knl_clean_dcache(void)
{
	knl_control_dcache(OACAFCT_WB);
}

/* ------------------------------------------------------------------------ */
/*
 * Set cache mode
 */
EXPORT SZ SetCacheMode(void *addr, SZ len, UINT mode)
{
	UINT	imask;
	UW	wta, ctl;

	mode &= ~CM_CONT;
	if(mode != CM_OFF && mode != CM_WB && mode != CM_WT) {
		return E_PAR;
	}
	if(!knl_check_cache_range((UW)addr, len)) {
		return E_PAR;
	}

	DI(imask);
	wta = in_w(OACAWTA);					/* Read write attribute */
	if((in_w(OACACTL) & OACACTL_EN) != 0) {			/* Check D-cache enable */
		/* Select cache disable operation */
		ctl = OACACTL_FL;
		if((wta & OACAWTA_WT) == 0) {
			ctl |= OACACTL_WB;
		}

		/* Disable D-cache */
		while(in_w(OACAFCT) != 0);			/* Wait for idle */
		out_w(OACACTL, ctl);				/* Start disable operation */
		while(in_w(OACAFCT) != 0);			/* Wait for completion */
	}

	if(mode != CM_OFF) {
		/* Set write policy */
		wta &= ~OACAWTA_WT;
		if(mode == CM_WT) {
			wta |= OACAWTA_WT;
		}
		out_w(OACAWTA, wta);				/* Write cache attribute */

		/* Enable D-cache */
		out_w(OACACTL, OACACTL_EN);			/* Set enable bit */
		while(in_w(OACAFCT) != 0);			/* Wait for reset flush */
	}
	EI(imask);

	return len;
}

/* ------------------------------------------------------------------------ */
/*
 * Control cache
 */
EXPORT SZ ControlCache(void *addr, SZ len, UINT mode)
{
	UINT	imask;

	if(!knl_check_cache_range((UW)addr, len)) {
		return E_PAR;
	}
	if(mode == CC_INVALIDATE) {
		return E_NOSPT;
	}
	if(mode != CC_FLUSH && mode != (CC_FLUSH | CC_INVALIDATE)) {
		return E_PAR;
	}

	DI(imask);
	knl_clean_dcache();

	/* Invalidate caches */
	if((mode & CC_INVALIDATE) != 0) {
		knl_control_dcache(OACAFCT_FL);
		if((in_w(IFCACTL) & IFCACTL_EN) != 0) {		/* Check I-cache enable */
			while(in_w(IFCAFCT) & IFCAFCT_FL);	/* Wait for idle */
			out_w(IFCAFCT, IFCAFCT_FL);		/* Invalidate I-cache */
			while(in_w(IFCAFCT) & IFCAFCT_FL);	/* Wait for completion */
		}
	}
	EI(imask);

	return len;
}

#endif	/* USE_CACHE && CPU_HAS_CACHE */
#endif	/* CPU_RX74 */
