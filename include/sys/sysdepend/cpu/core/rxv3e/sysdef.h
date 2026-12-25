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
 *	sysdef_depend.h
 *
 *	System dependencies definition (RXv3e core depended)
 *	Included also from assembler program.
 */

#ifndef __SYS_SYSDEF_DEPEND_CORE_H__
#define __SYS_SYSDEF_DEPEND_CORE_H__

/* ------------------------------------------------------------------------ */
/*
 * PSW : Processor Status Word
 */
#define PSW_I		(0x000010000)	/* bit-16: Interrupt enable bit */
#define PSW_IPL		(0x01F000000)	/* bit 24~28: IPL(Interrupt priority level) */

/* ------------------------------------------------------------------------ */
/*
 * FPSW : Floating point Status Word
 */
#define FPSW_VAL	(0x00000100)	/* FPSW initial value */

/* ------------------------------------------------------------------------ */
/*
 * DPFPU Registers initialize value
 */
#define DPSW_VAL	(0x00000100)	/* DPSW initial value */
#define DCMR_VAL	(0x00000000)	/* DCMR initial value */
#define DECNT_VAL	(0x00000001)	/* DECNT initial value */

/* ------------------------------------------------------------------------ */
/*
 * Definition of minimum system stack size
 *	Minimum system stack size when setting the system stack size
 *	per task by 'tk_cre_tsk().'
 *  this size must be larger than the size of SStackFrame
 */
#define MIN_SYS_STACK_SIZE	128

/*
 * Default task system stack 
 */
#define DEFAULT_SYS_STKSZ	MIN_SYS_STACK_SIZE


#endif /* __SYS_SYSDEF_DEPEND_CORE_H__ */
