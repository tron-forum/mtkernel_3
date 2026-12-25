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
 *	vector_tbl.c (RX74M)
 *	Exception Vector Table
 */

#include "kernel.h"
#include "../../sysdepend.h"

#if USE_KNL_VECTBL

/* ------------------------------------------------------------------------ */
/*
 * Exception Vector Table
 */
#if defined(__CCRX__)
#pragma section C EXCEPTVECT
#endif

#if defined(__CCRX__)
void (* const exvect_tbl[])() = {
#else
Section(void (* const exvect_tbl[])(), .exvectors) = {
#endif
	(void(*)())(0xffffffff),		/* MDE  Endian Select Register (little-endian) */
	0,
	(void(*)())(0xffffffff),		/* OFS1 Option function (HOCO disabled: crystal+PLL used) */
	(void(*)())(0xffffffff),		/* OFS0 Option function (IWDT/WDT stopped) */
	0,
	0,
	0,
	0,
	(void(*)())(0xffffffff),		/* ID Code */
	(void(*)())(0xffffffff),		/* ID Code */
	(void(*)())(0xffffffff),		/* ID Code */
	(void(*)())(0xffffffff),		/* ID Code */
	0,
	0,
	0,
	0,
	0,
	0,
	0,
	0,
	SuperVisorInst_Handler,			/* Supervisor Instruction Exception */
	AccessInst_Handler,			/* Access Instruction Exception */
	0,
	UndefinedInst_Handler,			/*  Undefined Instruction Exception */
	0,
	FloatingPoint_Handler,			/* Floating Point Exception */
	0,
	0,
	0,
	0,
	NMI_Handler,				/* Non Maskable Interrupt */
};

#endif /* USE_KNL_VECTBL */
#endif /* CPU_RX74M */
