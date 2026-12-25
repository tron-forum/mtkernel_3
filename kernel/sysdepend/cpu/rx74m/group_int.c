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
 *	group_int.c (RX74M)
 *	Group Interrupt Handler Table
 */

#include "kernel.h"
#include "../../sysdepend.h"

#if USE_GROUP_INT
/*
 * Group Interrupt Handler Table
 */
LOCAL FP gint_tbl[N_GROUP_INT];

/*
 * Set Group int. handler table (Used knl_define_inthdr())
 */
EXPORT ER knl_define_gint( INT intno, FP inthdr)
{
	if(intno >= INTNO_GROUP_TOP && intno < N_INTVEC) {
		gint_tbl[intno - INTNO_GROUP_TOP] = inthdr;
	} else {
		return E_PAR;
	}
	return E_OK;
}

/*
 * Common Group interrupt handler
 */
EXPORT void knl_group_inthdr(UW intno)
{
	FP	gint_hdr;
	UW	grp;
	UW	hdrno, i;

	switch(intno) {
	case INTNO_GROUPIL0:
		grp = in_w(ICU_GRPIL0);		/* Read group requests */
		hdrno = INTNO_GROUP_IL0 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPIL1:
		grp = in_w(ICU_GRPIL1);		/* Read group requests */
		hdrno = INTNO_GROUP_IL1 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPBL0:
		grp = in_w(ICU_GRPBL0);		/* Read group requests */
		hdrno = INTNO_GROUP_BL0 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPBL1:
		grp = in_w(ICU_GRPBL1);		/* Read group requests */
		hdrno = INTNO_GROUP_BL1 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL0:
		grp = in_w(ICU_GRPAL0);		/* Read group requests */
		hdrno = INTNO_GROUP_AL0 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL1:
		grp = in_w(ICU_GRPAL1);		/* Read group requests */
		hdrno = INTNO_GROUP_AL1 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL2:
		grp = in_w(ICU_GRPAL2);		/* Read group requests */
		hdrno = INTNO_GROUP_AL2 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL3:
		grp = in_w(ICU_GRPAL3);		/* Read group requests */
		hdrno = INTNO_GROUP_AL3 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL4:
		grp = in_w(ICU_GRPAL4);		/* Read group requests */
		hdrno = INTNO_GROUP_AL4 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL5:
		grp = in_w(ICU_GRPAL5);		/* Read group requests */
		hdrno = INTNO_GROUP_AL5 - INTNO_GROUP_TOP;
		break;
	case INTNO_GROUPAL6:
		grp = in_w(ICU_GRPAL6);		/* Read group requests */
		hdrno = INTNO_GROUP_AL6 - INTNO_GROUP_TOP;
		break;
	default:
		return;
	}

	for(i = 0; i < 32; i++) {
		if(grp & (1U << i)) {
			gint_hdr = gint_tbl[hdrno + i];
			if(gint_hdr != NULL) {
				(*gint_hdr)(INTNO_GROUP_TOP + hdrno + i);
			} else {
				Default_Handler(intno);
			}
		}
	}
}

#endif /* USE_GROUP_INT */
#endif /* CPU_RX74M */
