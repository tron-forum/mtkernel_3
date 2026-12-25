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
 *	ptimer_rx74m.c
 *
 *	Physical timer (for RX74M)
 */
#include <tk/tkernel.h>
#include <tk/syslib.h>

#if USE_PTMR

typedef struct {
	UW	baddr;		/* Register Base Address */
	INT	mode;		/* Timer mode */
	UW	limit;		/* Counter Limit */
	FP	ptmrhdr;	/* Timer Hnadler */
	PRI	intptr;		/* Interrupt priority */
	UINT	intno;		/* Interrupt No. */
	UW	clock;		/* Source clock */
	void	*exinf;		/* Extended information */
} T_PTMRCB;

T_PTMRCB ptmrcb[TK_MAX_PTIMER] = {
	{ TMR01_BASE, -1, 0, (FP)NULL, INTPRI_PTMR1, INTNO_PTMR1, TMR01_CLOCK, 0 },
	{ TMR23_BASE, -1, 0, (FP)NULL, INTPRI_PTMR2, INTNO_PTMR2, TMR23_CLOCK, 0 },
};

#define	TMR_TCR		(p_cb->baddr + TCR)
#define	TMR_TCSR	(p_cb->baddr + TCSR)
#define	TMR_TCOR	(p_cb->baddr + TCORA)
#define	TMR_TCNT	(p_cb->baddr + TCNT)
#define	TMR_TCCR	(p_cb->baddr + TCCR)
#define	TMR_TCSTR	(p_cb->baddr + TCSTR)

/*
 * Physical timer interrupt handler
 */
LOCAL void ptmr_int_main( UINT intno, T_PTMRCB *p_cb)
{
	UINT	imask;
	FP	ptmrhdr;
	void	*exinf;

	DI(imask);
	if( p_cb->mode == TA_ALM_PTMR)  {
		/* Stop Physical timer */
		DisableInt( intno);
		out_h(TMR_TCCR, 0);			/* Timer Stop */
	}

	ClearInt( intno);

	/* Get user handler */
	ptmrhdr = p_cb->ptmrhdr;
	exinf = p_cb->exinf;
	EI(imask);

	if(ptmrhdr != NULL) {
		(*ptmrhdr)(exinf);
	}
}

LOCAL void ptmr1_inthdr( UINT intno ) { ptmr_int_main( intno, &ptmrcb[0]); }
LOCAL void ptmr2_inthdr( UINT intno ) { ptmr_int_main( intno, &ptmrcb[1]); }

LOCAL void (* const inthdr_tbl[])() = {
	ptmr1_inthdr, ptmr2_inthdr
};

#define INTFN_CMIA(no)	(no==1?INTFN_CMIA0:INTFN_CMIA2)
#define INTFN_OVI(no)	(no==1?INTFN_OVI0:INTFN_OVI2)

/*
 * Start of physical timer operation
 */
EXPORT ER StartPhysicalTimer( UINT ptmrno, UW limit, UINT mode)
{
	T_DINT		dint;
	T_PTMRCB	*p_cb;
	ER		err;
	UINT		imask;

	/* parameter check */
	if( ptmrno == 0 || ptmrno > TK_MAX_PTIMER ) {
		return E_PAR;
	}
	if( limit == 0 || limit > PTMR_MAX_CNT ) {
		return E_PAR;
	}
	if( mode > TA_CYC_PTMR ) {
		return E_PAR;
	}

	p_cb = &ptmrcb[ptmrno - 1];

	DI(imask);
	/* Timer initialization */
	DisableInt( p_cb->intno);
	out_h(TMR_TCCR, 0);			/* Timer Stop */
	out_h(TMR_TCNT, 0);			/* Counter Clear */

	if( limit != PTMR_MAX_CNT ) {
		out_h(TMR_TCOR, (UH)limit);				/* Set Compare match register */
		out_b(TMR_TCR, TCR_CMIEA | TCR_CCLR_CMA);	/* Enable CMIAn */
		err = SetPERI(p_cb->intno, INTFN_CMIA(ptmrno));
	} else {
		out_b(TMR_TCR, TCR_OVIE);			/* Enable OVIn */
		err = SetPERI(p_cb->intno, INTFN_OVI(ptmrno));
	}
	if(err != E_OK) {
		goto error_exit;
	}

	/* Register interrupt handler */
	dint.intatr	= TA_HLNG;
	dint.inthdr	= inthdr_tbl[ptmrno - 1];
	err = tk_def_int( p_cb->intno, &dint);
	if(err != E_OK) {
		DisableInt( p_cb->intno);
		goto error_exit;
	}

	p_cb->limit	= limit;
	p_cb->mode	= (INT)mode;

	EnableInt( p_cb->intno, p_cb->intptr);

	/* Start Physical Timer */
	out_h(TMR_TCCR, (UH)((TCCR_CSS_16BIT<<8) | p_cb->clock));	/* 16bit mode & Clock set */

    error_exit:
	EI(imask);

	return err;
}

EXPORT ER StopPhysicalTimer( UINT ptmrno )
{
	T_PTMRCB	*p_cb;
	UINT		imask;

	/* parameter check */
	if( ptmrno == 0 || ptmrno > TK_MAX_PTIMER ) {
		return E_PAR;
	}

	p_cb = &ptmrcb[ptmrno - 1];

	DI(imask);
	/* Stop Physical Timer */
	DisableInt( p_cb->intno);
	out_h(TMR_TCCR, 0);			/* Timer Stop */
	EI(imask);

	return E_OK;
}


IMPORT ER GetPhysicalTimerCount( UINT ptmrno, UW *p_count )
{
	T_PTMRCB	*p_cb;

	/* parameter check */
	if( ptmrno == 0 || ptmrno > TK_MAX_PTIMER ) {
		return E_PAR;
	}

	p_cb = &ptmrcb[ptmrno - 1];
	if(p_cb->mode < 0) {
		return E_PAR;
	}

	/* Get Physical timer counter */
	*p_count = (UW)in_h(TMR_TCNT);	/* Read counter. */

	return E_OK;
}


EXPORT ER DefinePhysicalTimerHandler( UINT ptmrno, CONST T_DPTMR *pk_dptmr )
{
	T_PTMRCB	*p_cb;
	UINT		imask;

	/* parameter check */
	if( ptmrno == 0 || ptmrno > TK_MAX_PTIMER ) {
		return E_PAR;
	}

	p_cb = &ptmrcb[ptmrno - 1];

	DI(imask);
	/* Set user Handler */
	if(pk_dptmr != NULL) {
		p_cb->ptmrhdr	= pk_dptmr->ptmrhdr;
		p_cb->exinf	= pk_dptmr->exinf;
	} else {
		p_cb->ptmrhdr	= NULL;
	}
	EI(imask);

	return E_OK;
}


EXPORT ER GetPhysicalTimerConfig(UINT ptmrno, T_RPTMR *pk_rptmr)
{
	T_PTMRCB	*p_cb;
	UW		ptmrclk;

	/* parameter check */
	if( ptmrno == 0 || ptmrno > TK_MAX_PTIMER ) {
		return E_PAR;
	}

	p_cb = &ptmrcb[ptmrno - 1];

	switch(p_cb->clock) {
		case 0x08:
			ptmrclk = SYSCLK_PCLKB;
			break;
		case 0x09:
			ptmrclk = SYSCLK_PCLKB/2;
			break;
		case 0x0A:
			ptmrclk = SYSCLK_PCLKB/8;
			break;
		case 0x0B:
			ptmrclk = SYSCLK_PCLKB/32;
			break;
		case 0x0C:
			ptmrclk = SYSCLK_PCLKB/64;
			break;
		case 0x0D:
			ptmrclk = SYSCLK_PCLKB/1024;
			break;
		case 0x0E:
			ptmrclk = SYSCLK_PCLKB/8192;
			break;
		default:
			ptmrclk = 0;		/* Unknown */
	}
	pk_rptmr->ptmrclk	= ptmrclk;
	pk_rptmr->maxcount	= PTMR_MAX_CNT;
	pk_rptmr->defhdr	= TRUE;

	return E_OK;
}

#endif	/* USE_PTMR */
#endif	/* CPU_RX74M */
