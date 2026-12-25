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
 *    tm_com_ek_rx74m.c
 *    T-Monitor Communication low-level device driver (EK-RX74M)
 */
#include <tk/tkernel.h>

#if USE_TMONITOR
#include "../../libtm.h"

#if TM_COM_SERIAL_DEV

#define RSCI_CH			12

#define RSCI_BASE(n)		(0x87458000 + (n) * 0x100)
#define RSCI_RDR(n)		(RSCI_BASE(n) + 0x00)
#define RSCI_TDR(n)		(RSCI_BASE(n) + 0x04)
#define RSCI_SCR0(n)		(RSCI_BASE(n) + 0x08)
#define RSCI_SCR1(n)		(RSCI_BASE(n) + 0x0C)
#define RSCI_SCR2(n)		(RSCI_BASE(n) + 0x10)
#define RSCI_SCR3(n)		(RSCI_BASE(n) + 0x14)
#define RSCI_SCR4(n)		(RSCI_BASE(n) + 0x18)
#define RSCI_SSR(n)		(RSCI_BASE(n) + 0x48)
#define RSCI_SSCR(n)		(RSCI_BASE(n) + 0x68)

#define SCR0_RE			(1U << 0)
#define SCR0_TE			(1U << 4)
#define SCR1_SPB2DT		(1U << 4)
#define SCR1_SPB2IO		(1U << 5)
#define SCR2_BGDM		(1U << 4)
#define SCR2_ABCS		(1U << 5)
#define SCR3_CPHA		(1U << 0)
#define SCR3_CPOL		(1U << 1)
#define SCR3_DDIR		(1U << 12)
#define SSR_ORER		(1U << 24)
#define SSR_APER		(1U << 27)
#define SSR_AFER		(1U << 28)
#define SSR_TDRE		(1U << 29)
#define SSR_RDRF		(1U << 31)
#define SSCR_RDRFC		(1U << 31)

#define SCR2_BRR_115200		(((SYSCLK_SCICLK + 8U * 115200U / 2U) / (8U * 115200U) - 1U) << 8)	/* BGDM = ABCS = 1 */
#define SCR3_CHR_8BIT		(2U << 8)
#define SSR_ERR			(SSR_ORER | SSR_APER | SSR_AFER)

/*
 * Send monitor data
 */
EXPORT	void	tm_snd_dat( const UB* buf, INT size )
{
	for( ; size > 0; size--, buf++) {
		while((in_w(RSCI_SSR(RSCI_CH)) & SSR_TDRE) == 0);	/* Wait transmit empty */
		out_b(RSCI_TDR(RSCI_CH), *buf);			/* Write transmit data */
	}
}

/*
 * Receive monitor data
 */
EXPORT	void	tm_rcv_dat( UB* buf, INT size )
{
	UW	ssr;

	for( ; size > 0; size--, buf++) {
		while(1) {
			ssr = in_w(RSCI_SSR(RSCI_CH));	/* Read receive status */
			if(ssr & SSR_ERR) {
				if(ssr & (SSR_ORER | SSR_RDRF)) {
					(void)in_b(RSCI_RDR(RSCI_CH));	/* Discard receive data */
				}

				/* SSCR error bits match their SSR positions. */
				out_w(RSCI_SSCR(RSCI_CH), ssr & SSR_ERR);	/* Clear receive errors */
			} else if(ssr & SSR_RDRF) {
				*buf = in_b(RSCI_RDR(RSCI_CH));	/* Read receive data */
				break;
			}
		}
	}
}

/*
 * Initialize monitor communication
 */
EXPORT	void	tm_com_init(void)
{
	/* Release RSCI12 module stop */
	out_w(MSTPCRB, in_w(MSTPCRB) & ~MSTPCRB_MSTPB0);		/* Clear MSTPB0 */
	while(in_w(MSTPCRB) & MSTPCRB_MSTPB0);			/* Wait module start */

	out_w(RSCI_SCR0(RSCI_CH), 0);				/* Disable transmit and receive */

	/* Configure asynchronous operation */
	out_w(RSCI_SCR3(RSCI_CH), SCR3_CHR_8BIT | SCR3_DDIR | SCR3_CPOL | SCR3_CPHA);	/* Set SCICLK and 8N1 */
	out_w(RSCI_SCR2(RSCI_CH), SCR2_BGDM | SCR2_ABCS | SCR2_BRR_115200);		/* Set baud rate */
	out_w(RSCI_SCR1(RSCI_CH), SCR1_SPB2IO | SCR1_SPB2DT);	/* Idle transmit high */
	out_w(RSCI_SCR4(RSCI_CH), 0);				/* Use default sampling */

	/* Start polling communication */
	out_w(RSCI_SSCR(RSCI_CH), SSCR_RDRFC | SSR_ERR);		/* Clear receive status */
	out_w(RSCI_SCR0(RSCI_CH), SCR0_TE | SCR0_RE);		/* Enable transmit and receive */
}

#endif /* TM_COM_SERIAL_DEV */
#endif /* USE_TMONITOR */
#endif /* EK_RX74M */
