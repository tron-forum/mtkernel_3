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
 *	interrupt.c (RXv3e)
 *	Interrupt control
 */

#include "kernel.h"
#include "../../../sysdepend.h"

/* ------------------------------------------------------------------------ */
/*
 * Interrupt nest counter
 */
EXPORT	W	knl_int_nest = 0;	/* Interrupt nest counter */


#if !USE_STATIC_IVT
#if !USE_KNL_VECTBL
EXPORT const FP *knl_fsp_int_vect;
#endif

/* ------------------------------------------------------------------------ */
/*
 * Interrupt Vector table (RAM)
 */
#if defined(__CCRX__)
#pragma section B .data.ivector
EXPORT FP knl_int_vect_ram[N_INTVEC0];
#pragma section
#else
Section(EXPORT FP knl_int_vect_ram[N_INTVEC0], .data.ivector);
#endif

/* ------------------------------------------------------------------------ */
/*
 * HLL(High level programming language) Interrupt Handler Table (RAM)
 */
#if defined(__CCRX__)
#pragma section B .data.hvector
EXPORT FP knl_hll_inthdr_ram[N_INTVEC0];
#pragma section
#else
Section(EXPORT FP knl_hll_inthdr_ram[N_INTVEC0], .data.hvector);
#endif
#endif	/* !USE_STATIC_IVT */

/* ----------------------------------------------------------------------- */
/*
 * Set interrupt handler (Used in tk_def_int())
 */
#if !USE_STATIC_IVT
EXPORT ER knl_define_inthdr( INT intno, ATR intatr, FP inthdr )
{
#if USE_GROUP_INT	/* Group Interrupt */
	if(intno >= INTNO_GROUP_TOP) {
		if( inthdr == NULL || (intatr & TA_HLNG) != 0 ) {
			return knl_define_gint( intno, inthdr);
		} else {
			return E_PAR;
		}
	}
#endif /* USE_GROUP_INT */

	/* check system interrupt number */
	if((intno < INTNO_USER_MIN) || (intno == INTNO_SYS_TICK)) {
		return E_PAR;
	}

	if(inthdr != NULL) {	/* define interrupt handler */
		if ( (intatr & TA_HLNG) != 0 ) {
			knl_hll_inthdr_ram[intno] = inthdr;
			inthdr = knl_int_vect_rom[intno];	/* set HLL-Int handler entry */
		}
	} else 	{		/* Clear interrupt handler */
		knl_hll_inthdr_ram[intno] = knl_hll_inthdr_rom[intno];
#if USE_KNL_VECTBL
		inthdr = knl_int_vect_rom[intno];	/* set HLL-Int handler entry */
#else
		inthdr = knl_fsp_int_vect[intno];	/* Restore FSP handler entry */
#endif
	}

	knl_int_vect_ram[intno] = inthdr;

#if USE_CACHE && CPU_HAS_CACHE
	knl_clean_dcache();
#endif	/* USE_CACHE && CPU_HAS_CACHE */

	return E_OK;
}
#endif

/* ------------------------------------------------------------------------ */
/*
 * Interrupt initialize
 */
EXPORT ER knl_init_interrupt( void )
{
#if !USE_KNL_VECTBL && !USE_STATIC_IVT && USE_GROUP_INT
	UINT	intno;
#endif

	/* Register exception handler used on OS			*/
	/* There is no exception handler used in this implementation.	*/
	
#if !USE_KNL_VECTBL
	/* Register high language entry for OS tick timer interrupt. */
	knl_int_vect_ram[INTNO_SYS_TICK] = knl_int_vect_rom[INTNO_SYS_TICK];

#if USE_GROUP_INT && !USE_STATIC_IVT
	/* Install group interrupt entries */
	for(intno = 16; intno < N_INTVEC0; intno++) {
		if(knl_hll_inthdr_rom[intno] == knl_group_inthdr) {
			knl_int_vect_ram[intno] = knl_int_vect_rom[intno];
		}
	}
#endif
#endif

#if !USE_STATIC_IVT && USE_CACHE && CPU_HAS_CACHE
	knl_clean_dcache();
#endif	/* !USE_STATIC_IVT && USE_CACHE && CPU_HAS_CACHE */

	return E_OK;
}

#endif	/* CPU_CORE_RXV3E */