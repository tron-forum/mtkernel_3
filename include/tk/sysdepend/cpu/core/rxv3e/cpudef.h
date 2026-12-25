/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.09.B0
 *
 *    Copyright (C) 2006-2026 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2026/12.
 *
 *----------------------------------------------------------------------
 */

/*
 *	cpudef.h
 *
 *	CPU dependent definition  (RXv3e core depended)
 */

#ifndef __TK_CPUDEF_CORE_H__
#define __TK_CPUDEF_CORE_H__

/*
 * Using Coprocessor
 *   TA_COP0		FPU ( = TA_FPU)
 *   TA_COP1		DSP
 *   TA_COP2		DPFPU (Double-Precision FPU. RXv3e with DPFPU only)
 *   TA_COP3		unused
 */
#if USE_FPU
#define	TA_COP0S	TA_COP0		/* FPU (COP0) */
#else
#define	TA_COP0S	0	
#endif

#if USE_DSP
#define	TA_COP1S	TA_COP1		/* DSP (COP1) */
#else
#define	TA_COP1S	0
#endif

#if USE_DPFPU
#define	TA_COP2S	TA_COP2		/* DPFPU (COP2) */
#else
#define	TA_COP2S	0
#endif

#define	TA_COPS		(TA_COP0S | TA_COP1S | TA_COP2S)

#define TA_FPU		TA_COP0

/*
 * Coprocessor number (depend on CPU)
 */
#define COPNO_0		0		/* FPU */
#define COPNO_1		1		/* DSP */
#define COPNO_2		2		/* DPFPU */


/*---------------------------------------------------------------------- */
/*
 * General purpose register		tk_get_reg tk_set_reg
 */
typedef struct t_regs {
	VW	r[15];	/* General purpose register R1-R15 */
} T_REGS;

/*
 * Exception-related register		tk_get_reg tk_set_reg
 */
typedef struct t_eit {
	void	*pc;	/* Program counter */
	VW	psw;	/* Status register */
} T_EIT;

/*
 * Control register			tk_get_reg tk_set_reg
 */
typedef struct t_cregs {
	void	*ssp;	/* System stack pointer R0 */
} T_CREGS;

/*
 * Coprocessor registers
 */

typedef struct t_cop0reg {
	VW	fpsw;		/* Floating Point Status register */
} T_COP0REG;

typedef struct t_cop1reg {
	UW	acc0lo;
	UW	acc0hi;
	VW	acc0gu;		/* Accumulator 0 */
	UW	acc1lo;
	UW	acc1hi;
	VW	acc1gu;		/* Accumulator 1 */
} T_COP1REG;

typedef struct t_cop2reg {
	UD	dr[16];		/* Double-precision FP registers DR0-DR15 */
	UW	dpsw;		/* DPFPU Status register */
	UW	dcmr;		/* DPFPU Comparison Result register */
	UW	decnt;		/* DPFPU Exception Handling Setting register */
	UW	depc;		/* DPFPU Exception Program Counter */
} T_COP2REG;

typedef struct t_copregs {
	T_COP0REG	cop0;	/* COP0: FPU */
	T_COP1REG	cop1;	/* COP1: DSP */
	T_COP2REG	cop2;	/* COP2: DPFPU */
} T_COPREGS;


#endif /* __TK_CPUDEF_CORE_H__ */
