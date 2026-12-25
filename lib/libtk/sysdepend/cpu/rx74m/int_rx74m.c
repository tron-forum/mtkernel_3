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
 *	int_rx74m.c
 *
 *	Interrupt control (RX74M )
 */
#include <tk/tkernel.h>
#include <tk/syslib.h>

/*
 * Set interrupt mode
 */
EXPORT void SetIntMode(UINT intno, UINT mode)
{
	UINT	imask, irq;
	UB	irqmd, irqcr, ier, ien;

	if(intno >= ICU_IRQ_NO_MIN && intno <= ICU_IRQ_NO_MAX) {
		irq = intno - ICU_IRQ_NO_MIN;
	} else if(intno >= ICU_SLIXR_NO_MIN && intno <= ICU_SLIXR_NO_MAX) {
		irq = intno - ICU_SLIXR_NO_MIN + 16;
	} else {
		return;
	}

	switch (mode) {
	case (IM_LEVEL | IM_LOW):
		irqmd = ICU_IRQCR_IRQMD_LOW;
		break;
	case (IM_EDGE | IM_LOW):
		irqmd = ICU_IRQCR_IRQMD_FALL;
		break;
	case (IM_EDGE | IM_HI):
		irqmd = ICU_IRQCR_IRQMD_RISE;
		break;
	case (IM_EDGE | IM_BOTH):
		irqmd = ICU_IRQCR_IRQMD_BOTH;
		break;
	default:
		return;
	}

	DI(imask);
	if(irq >= 16 && in_h(ICU_SLIXR(intno)) != ICU_SLIXR_IRQ) {	/* Check IRQ assignment */
		EI(imask);
		return;
	}

	/* Save and mask interrupt */
	ier = in_b(ICU_IER(intno));				/* Read enable register */
	ien = ier & ICU_IER_IEN(intno);
	out_b(ICU_IER(intno), ier & (UB)~ICU_IER_IEN(intno));	/* Disable target interrupt */

	/* Set interrupt trigger mode */
	irqcr = in_b(ICU_IRQCR(irq));				/* Save filter settings */
	out_b(ICU_IRQCR(irq), irqcr & (UB)~ICU_IRQCR_FLTEN);	/* Disable noise filter */
	irqcr = (irqcr & (UB)~ICU_IRQCR_IRQMD_MASK) | irqmd;
	out_b(ICU_IRQCR(irq), irqcr & (UB)~ICU_IRQCR_FLTEN);	/* Write IRQMD */

	if(irqmd != ICU_IRQCR_IRQMD_LOW) {
		ClearInt(intno);
	}

	out_b(ICU_IRQCR(irq), irqcr);				/* Restore filter enable bit */

	if(ien != 0) {
		out_b(ICU_IER(intno), in_b(ICU_IER(intno)) | ien);	/* Restore enable bit */
	}
	EI(imask);
}

/*----------------------------------------------------------------------*/
/*
 * Software Configurable Interrupt Control
 *
 */

#if USE_SFTCNF_INT
/*
 * Set Software Configurable Interrupt
 *	intno: Interrupt number 128-255
 *	fctno: Interrupt factor number
 */
EXPORT ER SetPERI(UINT intno, UINT fctno)
{
	UINT	imask;

	if(intno < 128 || intno >= N_INTVEC0) {
		return E_PAR;
	}
	if(fctno > ICU_SLIXR_IRQ) {
		return E_PAR;
	}

	DI(imask);
	if(in_b(ICU_SLIPRCR) != 0) {		/* Check register protection */
		EI(imask);
		return E_RONLY;
	}

	out_b(ICU_IER(intno), in_b(ICU_IER(intno)) & (UB)~ICU_IER_IEN(intno));	/* Disable interrupt */

	if(intno <= 143) {
		out_h(ICU_SLIXR(intno), (UH)fctno);	/* Set shared vector source */
	} else {
		out_h(ICU_SLIR(intno), (UH)fctno);	/* Set peripheral vector source */
	}

	out_b(ICU_IR(intno), 0);					/* Clear interrupt request */
	out_b(ICU_IER(intno), in_b(ICU_IER(intno)) | ICU_IER_IEN(intno));	/* Enable interrupt */
	EI(imask);

	return E_OK;
}
#endif /* USE_SFTCNF_INT */


/*----------------------------------------------------------------------*/
/*
 * Group Interrupt Control
 *	These APIs are internal APIs.. Do not call from the user program!
 */

#if USE_GROUP_INT
/*
 *  Enable group interrupts
 */
EXPORT void knl_enable_gint( UINT intno)
{
	UW	gen;
	UW	fctno;
	UINT	imask;

	/* Resolve group and request bit */
	switch((intno - INTNO_GROUP_TOP) / 32) {
	case 0:
		gen = ICU_GENIL0;
		break;
	case 1:
		gen = ICU_GENIL1;
		break;
	case 2:
		gen = ICU_GENBL0;
		break;
	case 3:
		gen = ICU_GENBL1;
		break;
	case 4:
		gen = ICU_GENAL0;
		break;
	case 5:
		gen = ICU_GENAL1;
		break;
	case 6:
		gen = ICU_GENAL2;
		break;
	case 7:
		gen = ICU_GENAL3;
		break;
	case 8:
		gen = ICU_GENAL4;
		break;
	case 9:
		gen = ICU_GENAL5;
		break;
	case 10:
		gen = ICU_GENAL6;
		break;
	default:
		return;
	}
	fctno = (intno - INTNO_GROUP_TOP) % 32;

	DI(imask);
	out_w(gen, in_w(gen) | (1UL << fctno));	/* Enable group request */
	EI(imask);
}

/*
 *  Disable group interrupts
 */
EXPORT void knl_disable_gint( UINT intno)
{
	UW	gen;
	UW	fctno;
	UINT	imask;

	/* Resolve group and request bit */
	switch((intno - INTNO_GROUP_TOP) / 32) {
	case 0:
		gen = ICU_GENIL0;
		break;
	case 1:
		gen = ICU_GENIL1;
		break;
	case 2:
		gen = ICU_GENBL0;
		break;
	case 3:
		gen = ICU_GENBL1;
		break;
	case 4:
		gen = ICU_GENAL0;
		break;
	case 5:
		gen = ICU_GENAL1;
		break;
	case 6:
		gen = ICU_GENAL2;
		break;
	case 7:
		gen = ICU_GENAL3;
		break;
	case 8:
		gen = ICU_GENAL4;
		break;
	case 9:
		gen = ICU_GENAL5;
		break;
	case 10:
		gen = ICU_GENAL6;
		break;
	default:
		return;
	}
	fctno = (intno - INTNO_GROUP_TOP) % 32;

	DI(imask);
	out_w(gen, in_w(gen) & ~(1UL << fctno));	/* Disable group request */
	EI(imask);
}

/*
 *  Clear group interrupts
 */
EXPORT void knl_clear_gint( UINT intno)
{
	/* Clear level requests at the source. */
	(void)intno;
}

/*
 *  Check group interrupts
 */
EXPORT BOOL knl_check_gint( UINT intno)
{
	UW	grp;
	UW	fctno;
	UINT	intno_o;

	/* Resolve group and request bit */
	switch((intno - INTNO_GROUP_TOP) / 32) {
	case 0:
		grp = ICU_GRPIL0;
		intno_o = INTNO_GROUPIL0;
		break;
	case 1:
		grp = ICU_GRPIL1;
		intno_o = INTNO_GROUPIL1;
		break;
	case 2:
		grp = ICU_GRPBL0;
		intno_o = INTNO_GROUPBL0;
		break;
	case 3:
		grp = ICU_GRPBL1;
		intno_o = INTNO_GROUPBL1;
		break;
	case 4:
		grp = ICU_GRPAL0;
		intno_o = INTNO_GROUPAL0;
		break;
	case 5:
		grp = ICU_GRPAL1;
		intno_o = INTNO_GROUPAL1;
		break;
	case 6:
		grp = ICU_GRPAL2;
		intno_o = INTNO_GROUPAL2;
		break;
	case 7:
		grp = ICU_GRPAL3;
		intno_o = INTNO_GROUPAL3;
		break;
	case 8:
		grp = ICU_GRPAL4;
		intno_o = INTNO_GROUPAL4;
		break;
	case 9:
		grp = ICU_GRPAL5;
		intno_o = INTNO_GROUPAL5;
		break;
	case 10:
		grp = ICU_GRPAL6;
		intno_o = INTNO_GROUPAL6;
		break;
	default:
		return FALSE;
	}
	fctno = (intno - INTNO_GROUP_TOP) % 32;

	if(in_b(ICU_IR(intno_o)) == 0) {		/* Check parent request */
		return FALSE;
	}
	return ((in_w(grp) & (1UL << fctno)) != 0);	/* Check group request */
}

#endif /* USE_GROUP_INT */
#endif /* CPU_RX74M */
