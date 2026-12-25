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
 *	sysdef.h
 *
 *	System dependencies definition (RX74M CPU depended)
 *	Included also from assembler program.
 */

#ifndef __TK_SYSDEF_DEPEND_CPU_H__
#define __TK_SYSDEF_DEPEND_CPU_H__


/* CPU Core-dependent definition */
#include "../core/rxv3e/sysdef.h"

/* ------------------------------------------------------------------------ */
/*
 * Internal Memorie (Main RAM)  0x82000000 - 0x8217FFFF  (1536KB)
 */
#define INTERNAL_RAM_SIZE	0x00180000

#define INTERNAL_RAM_START	0x82000000
#define INTERNAL_RAM_END	(INTERNAL_RAM_START+INTERNAL_RAM_SIZE)

/*
 * Internal code MRAM (linear mode)
 */
#define CODE_MRAM_START		0xFFF00000
#define CODE_MRAM_LAST		0xFFFFFFFF

/* ------------------------------------------------------------------------ */
/*
 * Cache control registers
 */
#define CPU_HAS_CACHE		1

#define IFCACTL			(0x81010000)
#define IFCAFCT			(0x81010004)
#define OACACTL			(0x81010040)
#define OACAFCT			(0x81010044)
#define OACAWTA			(0x8101004C)

#define IFCACTL_EN		(1U << 0)
#define IFCAFCT_FL		(1U << 0)
#define OACACTL_EN		(1U << 0)
#define OACACTL_FL		(1U << 8)
#define OACACTL_WB		(1U << 9)
#define OACAFCT_FL		(1U << 0)
#define OACAFCT_WB		(1U << 1)
#define OACAWTA_WT		(1U << 0)

/* ------------------------------------------------------------------------ */
/*
 * Initial Stack pointer (Used in initialization process)
 */
#define	INTSTACK_TOP		INTERNAL_RAM_END


/* ------------------------------------------------------------------------ */
/*
 * Module Stop Control
 */

/* Module Stop Control register */
#define	MSTPCRA		(0x87803000)
#define	MSTPCRB		(0x87803004)
#define	MSTPCRC		(0x87803008)
#define	MSTPCRD		(0x8780300C)
#define MSTPCRF		(0x87803014)

#define MSTPCRB_MSTPB0		(1U << 0)
#define MSTPCRF_MSTPF6		(1U << 6)
#define MSTPCRF_MSTPF7		(1U << 7)
#define MSTPCRF_MSTPF13		(1U << 13)

/* ------------------------------------------------------------------------ */
/*
 * System Clock Control
 *     Use CMTW0: Compare match timer W ch.0
 */

/* CMTW Registers */
#define CMTW_BASE(n)		(0x87826100 + (n) * 0x40)
#define CMTW_STR(n)		(CMTW_BASE(n) + 0x00)
#define CMTW_CR(n)		(CMTW_BASE(n) + 0x04)
#define CMTW_IOR(n)		(CMTW_BASE(n) + 0x08)
#define CMTW_CNT(n)		(CMTW_BASE(n) + 0x10)
#define CMTW_COR(n)		(CMTW_BASE(n) + 0x14)

#define CMTW_STR_STR		(0x0001U)
#define CMTW_CR_CMWIE		(0x0008U)
#define CMTW_IOR_CMWE		(0x8000U)

#define CMTW_CR_CKS_PCLKB8	(0x0000U)

#define MHz			(UW)(1000000UL)

#define CMWCR_DIV		(8)		/* CMTW clock divider */

#define SYSCLK_ICLK		(UW)(300*MHz)
#define SYSCLK_PCLKA		(UW)(150*MHz)
#define SYSCLK_PCLKB		(UW)(75*MHz)
#define SYSCLK_PCLKD		(UW)(150*MHz)
#define SYSCLK_SCICLK		(UW)(120*MHz)

/*
 * Settable interval range (milli second)
 */
#define MIN_TIMER_PERIOD	1
#define MAX_TIMER_PERIOD	50

/* Reset control registers */
#define SYSTEM_RSTSR0	(0x87019A40)
#define SYSTEM_RSTSR1	(0x870190C0)
#define SYSTEM_RSTSR2	(0x87019A44)
#define SYSTEM_SWRR	(0x870190B0)


/*----------------------------------------------------------*/
/*
 * Interrupt Control
 */

/* 
 * RX74 have software configurable interrupt and group interrupt functions.
 */
#define USE_SFTCNF_INT		(TRUE)		/* Software Configurable Interrupt */
#define USE_GROUP_INT		(TRUE)		/* Group Interrupt */

/*
 * ICU (Interrupt Controller) register
 */
#define ICU_IR_BASE	0x87006000UL		/* Interrupt request reg. */
#define ICU_IR(x)	(ICU_IR_BASE + (x))
#define	ICU_IR_IR	(0x01)

#define ICU_IER_BASE	0x87006200UL		/* Interrupt enable reg. */
#define ICU_IER(x)	(ICU_IER_BASE + ((x) >> 3))
#define ICU_IER_IEN(x)	(0x01 << ((x) & 7))

#define ICU_IPR_BASE	0x87006300UL		/* Interrupt priority reg. */
#define ICU_IPR(x)	(ICU_IPR_BASE + (x))

#define ICU_IRQCR_BASE	0x87006C20UL		/* Interrupt request control reg. */
#define ICU_IRQCR(x)	(ICU_IRQCR_BASE + (x))

#define ICU_IRQCR_IRQMD_MASK	0x03U
#define ICU_IRQCR_FLTEN		(1U << 7)

#define ICU_IRQCR_IRQMD_FALL	0x00U
#define ICU_IRQCR_IRQMD_RISE	0x01U
#define ICU_IRQCR_IRQMD_BOTH	0x02U
#define ICU_IRQCR_IRQMD_LOW	0x03U

#define ICU_IRQ_NO_MIN	(64)
#define ICU_IRQ_NO_MAX	(79)

/* Software Configurable Interrupt factor reg. */
#define ICU_SLIXR_NO_MIN	(128)
#define ICU_SLIXR_NO_MAX	(143)

#define ICU_SLIXR_BASE		(0x87006900UL)		/* n = 128 ~ 143 */
#define ICU_SLIR_BASE		(0x87006920UL)		/* n = 144 ~ 255 */
#define ICU_SLIXR(n)		(ICU_SLIXR_BASE + 2 * ((n) - 128))
#define ICU_SLIR(n)		(ICU_SLIR_BASE + 2 * ((n) - 144))

#define ICU_SLIPRCR		(0x87006A04UL)

#define ICU_SLIXR_IRQ		0x03FFU

/* Group interrupts reg. */
#define ICU_GRPIL0		(0x87006550UL)
#define ICU_GRPIL1		(0x87006554UL)
#define ICU_GRPBL0		(0x87006640UL)
#define ICU_GRPBL1		(0x87006644UL)
#define ICU_GRPAL0		(0x87006740UL)
#define ICU_GRPAL1		(0x87006744UL)
#define ICU_GRPAL2		(0x87006748UL)
#define ICU_GRPAL3		(0x8700674CUL)
#define ICU_GRPAL4		(0x87006750UL)
#define ICU_GRPAL5		(0x87006754UL)
#define ICU_GRPAL6		(0x87006758UL)

#define ICU_GENIL0		(0x87006570UL)
#define ICU_GENIL1		(0x87006574UL)
#define ICU_GENBL0		(0x870066C0UL)
#define ICU_GENBL1		(0x870066C4UL)
#define ICU_GENAL0		(0x870067C0UL)
#define ICU_GENAL1		(0x870067C4UL)
#define ICU_GENAL2		(0x870067C8UL)
#define ICU_GENAL3		(0x870067CCUL)
#define ICU_GENAL4		(0x870067D0UL)
#define ICU_GENAL5		(0x870067D4UL)
#define ICU_GENAL6		(0x870067D8UL)

#define INTNO_GROUPIL0		17
#define INTNO_GROUPIL1		19
#define INTNO_GROUPBL0		102
#define INTNO_GROUPBL1		103
#define INTNO_GROUPAL0		104
#define INTNO_GROUPAL1		105
#define INTNO_GROUPAL2		106
#define INTNO_GROUPAL3		107
#define INTNO_GROUPAL4		108
#define INTNO_GROUPAL5		109
#define INTNO_GROUPAL6		110

/*
 * Number of Interrupt vectors
 */
#define	N_INTVEC0	256	/* INTVEC0 is the number of interrupts other than group interrupts */

#if USE_GROUP_INT

	#define N_GROUP_INT		(32*11)	/* Number of factors for group interrupts */
	#define N_INTVEC		(N_INTVEC0 + N_GROUP_INT)

	#define INTNO_GROUP_TOP		(N_INTVEC0)
	#define INTNO_GROUP_IL0		(INTNO_GROUP_TOP)
	#define INTNO_GROUP_IL1		(INTNO_GROUP_TOP + 32)
	#define INTNO_GROUP_BL0		(INTNO_GROUP_TOP + 64)
	#define INTNO_GROUP_BL1		(INTNO_GROUP_TOP + 96)
	#define INTNO_GROUP_AL0		(INTNO_GROUP_TOP + 128)
	#define INTNO_GROUP_AL1		(INTNO_GROUP_TOP + 160)
	#define INTNO_GROUP_AL2		(INTNO_GROUP_TOP + 192)
	#define INTNO_GROUP_AL3		(INTNO_GROUP_TOP + 224)
	#define INTNO_GROUP_AL4		(INTNO_GROUP_TOP + 256)
	#define INTNO_GROUP_AL5		(INTNO_GROUP_TOP + 288)
	#define INTNO_GROUP_AL6		(INTNO_GROUP_TOP + 320)
#else
	#define	N_INTVEC		(N_INTVEC0)

#endif /* USE_GROUP_INT */

/*
 * Interrupt Priority Levels
 */
#define INTPRI_MIN_INT_PRI	1	/* Lowest interrupt level */
#define INTPRI_MAX_INT_PRI	15	/* Highest OS-managed interrupt level */

/*
 * Task stack pointer
 */
#define USE_USP			1	/* 1: Tasks use USP (PSW.U=1), 0: Tasks use ISP */

/*
 * Interrupt used by micro T-Kernel
 */
#define INTNO_SYS_DISPATCH	1	/* Dispatch (reserved)*/
#define INTNO_SYS_SVC		2	/* System call (reserved) */
#define INTNO_SYS_RET_INT	3	/* System call : tk_ret_int (reserved) */
#define INTNO_SYS_DGSPT		4	/* Debugger support (reserved) */
#define INTNO_USER_MIN		5	/* Minimum number of user-defined interrupt */

#define INTNO_SYS_TICK		30	/* System timer tick (CMWI0 of CMTW0) */

/*
 * System timer interrupt level
 */
#define INTLEVEL_SYS_TICK	INTPRI_MAX_INT_PRI

/*
 * Time-event handler interrupt level
 */
#define TIMER_INTLEVEL		0

/* ------------------------------------------------------------------------ */
/*
 * Pin function control
 */

/* ------------------------------------------------------------------------ */
/*
 * I/O Port
 */
 /* ベースアドレス */
#define PORT_PDR_BASE		(0x87C00000UL)
#define PORT_PODR_BASE		(0x87C00002UL)
#define PORT_PIDR_BASE		(0x87C00004UL)
#define PORT_EIDR_BASE		(0x87C00006UL)
#define PORT_POSR_BASE		(0x87C00008UL)
#define PORT_PORR_BASE		(0x87C0000AUL)
#define PORT_EOSR_BASE		(0x87C0000CUL)
#define PORT_EORR_BASE		(0x87C0000EUL)


#define PORT_PDR(n)		(PORT_PDR_BASE   + (n)*0x20)
#define PORT_PODR(n)		(PORT_PODR_BASE  + (n)*0x20)
#define PORT_PIDR(n)		(PORT_PIDR_BASE  + (n)*0x20)
#define PORT_EIDR(n)		(PORT_EIDR_BASE  + (n)*0x20)
#define PORT_POSR(n)		(PORT_POSR_BASE  + (n)*0x20)
#define PORT_PORR(n)		(PORT_PORR_BASE  + (n)*0x20)
#define PORT_EOSR(n)		(PORT_EOSR_BASE  + (n)*0x20)
#define PORT_EORR(n)		(PORT_EORR_BASE  + (n)*0x20)

/* ------------------------------------------------------------------------ */
/*
 * Physical timer
 */
#define	CPU_HAS_PTMR	(1)

/* TMR Register definition */
#define	TMR01_BASE		0x87825000
#define	TMR23_BASE		0x87825010

#define TCR			0x0000
#define TCSR			0x0002
#define	TCORA			0x0004
#define	TCORB			0x0006
#define	TCNT			0x0008
#define	TCCR			0x000A
#define TCSTR			0x000C

#define	TCR_CCLR_CMA		(1<<3)		/* Cleared by compare match A */
#define	TCR_OVIE		(1<<5)		/* Enable OVIn */
#define	TCR_CMIEA		(1<<6)		/* Enable CMIAn */
#define	TCR_CMIEB		(1<<7)		/* Enable CMIBn */

#define TCCR_CSS_16BIT		(0x18)

/* TMR interrupt factor number (software configurable interrupt source) */
#define INTFN_CMIA0		130
#define INTFN_CMIB0		131
#define INTFN_OVI0		132
#define INTFN_CMIA1		133
#define INTFN_CMIB1		134
#define INTFN_OVI1		135
#define INTFN_CMIA2		136
#define INTFN_CMIB2		137
#define INTFN_OVI2		138
#define INTFN_CMIA3		139
#define INTFN_CMIB3		140
#define INTFN_OVI3		141

/* Physical timer clock */
#define TMR01_CLOCK		(0x0CU)		/* Count PCLKB/64 */
#define TMR23_CLOCK		(0x0CU)		/* Count PCLKB/64 */

/* Physical timer interrupt number
 *	Use selectable interrupt vectors outside the IRQ16-31 slots
 */
#define INTNO_PTMR1		144		/* SLIR144 */
#define INTNO_PTMR2		145		/* SLIR145 */

/* Physical timer interrupt priority */
#define INTPRI_PTMR1		5
#define INTPRI_PTMR2		5

/* Phycail timer Maximum count */
#define PTMR_MAX_CNT    (0x0000FFFF)


/* ------------------------------------------------------------------------ */
/*
 * Coprocessor
 */
#define CPU_HAS_FPU			1
#define CPU_HAS_DSP			1
#define CPU_HAS_DPFPU			1	/* RX74 has Double-Precision FPU */

/*
 *  Number of coprocessors on this CPU (0 if none is used)
 */
#if USE_FPU || USE_DSP || USE_DPFPU
#define NUM_COPROCESSOR		3
#else
#define NUM_COPROCESSOR		0
#endif

#endif /* __TK_SYSDEF_DEPEND_CPU_H__ */
