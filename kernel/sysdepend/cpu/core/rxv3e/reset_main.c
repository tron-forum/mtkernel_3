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
 *	reset_main.c (RXv3e)
 *	Reset handler Main routine (Called from reset_hdl.src)
 */

#include "kernel.h"
#include "../../../sysdepend.h"

#include <tm/tmonitor.h>

#if !DONT_USE_RESETHDR && defined(__CCRX__)

/*
 * Initialize information for data section.
 */
typedef struct {
	UB *rom_s;
	UB *ram_s;
	UB *ram_e;
} DATA_INFO;

static const DATA_INFO d_info[] = {
	{ __sectop("D"), __sectop("R"), __secend("R") },
	{ __sectop("D_2"), __sectop("R_2"), __secend("R_2") },
	{ __sectop("D_1"), __sectop("R_1"), __secend("R_1") },
};

/*
 * Initialize information for bss section.
 */
typedef struct {
	UB *b_s;
	UB *b_e;
} BSS_INFO;

static const BSS_INFO b_info[] = {
	{__sectop("B"), __secend("B")},
	{__sectop("B_2"), __secend("B_2")},
	{__sectop("B_1"), __secend("B_1")},
#if !USE_NOINIT
	{__sectop("NOINIT"), __secend("NOINIT")},
	{__sectop("NOINIT_2"), __secend("NOINIT_2")},
	{__sectop("NOINIT_1"), __secend("NOINIT_1")},
#endif 
};

/*
** CTBL prevents excessive output of L1100 messages when linking.
** Even if CTBL is deleted, the operation of the program does not change.
*/
B * const _CTBL[] = {
    __sectop("C_1"), __sectop("C_2"), __sectop("C"),
    __sectop("W_1"), __sectop("W_2"), __sectop("W"),
    __sectop("L"), __sectop("SU"), __sectop("SI"),
    __sectop("C$DSEC"), __sectop("C$BSEC"), __sectop("PIntPRG"),
    __sectop("C$INIT"), __sectop("C$VTBL"), __sectop("C$VECT"),
    __sectop("NOINIT_1"), __sectop("NOINIT_2"), __sectop("NOINIT"),
    __sectop("MTK_SYSTEM"),
};

/* ------------------------------------------------------------------------ */
/*
 * Reset Handler Main routine (Called from reset_hdl.src)
 */

EXPORT void reset_main(void)
{
	UW	*src, *top, *end;
	INT	i;

	/* Startup Hardware */
	knl_startup_hw();

	/* Load .data to ram */
	for(i = 0; i < (sizeof(d_info) / sizeof(DATA_INFO)); i++) {
		src = (UW*)d_info[i].rom_s;
		top = (UW*)d_info[i].ram_s;
		end = (UW*)d_info[i].ram_e;
		while((top + 1) <= end) {
			*top++ = *src++;
		}
		
		if(top < end) {
			if(((UW) top) < ((UW) end)) 
				*((UB *) top) = *((UB *) src);
			if((((UW) top) + 1) < ((UW) end)) 
				*((UB *) (((UW) top) + 1)) = *((UB *) (((UW) src) + 1));
			if((((UW) top) + 2) < ((UW) end)) 
				*((UB *) (((UW) top) + 2)) = *((UB *) (((UW) src) + 2));
		}
	}

	/* Initialize .bss */
	for(i = 0; i < (sizeof(b_info) / sizeof(BSS_INFO)); i++) {
		top = (UW*)b_info[i].b_s;
		end = (UW*)b_info[i].b_e;
		while((top + 1) <= end) {
			*top++ = 0;
		}
		
		if(top < end) {
			if(((UW) top) < ((UW) end)) 
				*((UB *) top) = 0;
			if((((UW) top) + 1) < ((UW) end)) 
				*((UB *) (((UW) top) + 1)) = 0;
			if((((UW) top) + 2) < ((UW) end)) 
				*((UB *) (((UW) top) + 2)) = 0;
		}
	}

	knl_start_mtkernel();	/**** No return ****/
	while(1);	/* guard - infinite loops */
}

#endif 	/* !DONT_USE_RESETHDR */
#endif	/* CPU_CORE_RXV3E */