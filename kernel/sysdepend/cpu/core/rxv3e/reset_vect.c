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
 *	reset_vect.c (RXv3e)
 *	Exception Vector Table
 */

#include "kernel.h"
#include "../../../sysdepend.h"

#if USE_KNL_VECTBL
/* ------------------------------------------------------------------------ */
/*
 * Reset Vector
 * 
 */
#if defined(__CCRX__)
#pragma section C RESETVECT
#endif
void (* const reset_vect[])()= {
	Reset_Handler,				/* Power On Reset */
};

#endif /* USE_KNL_VECTBL */
#endif /* CPU_CORE_RXV3E */
