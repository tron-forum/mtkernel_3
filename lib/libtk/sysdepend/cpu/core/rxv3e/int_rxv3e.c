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
 *	int_rxv3e.c
 *
 *	Interrupt control (RXv3e Core)
 */

#include <tk/tkernel.h>

/*----------------------------------------------------------------------*/
/*
 * CPU Interrupt Control for RXv3e core.
 *
 */
#if defined(__CCRX__)
#define PSW_IPL_MASK		1F000000h
#define PSW_IPL_KEEP_MASK	0E0FFFFFFh
#else
#define PSW_IPL_MASK		0x1F000000U
#endif

/* 
 * Disable interrupt (Set PSW.IPL to INTPRI_MAX_INT_PRI and return the original PSW.IPL value.)
 */
#if defined(__CCRX__)
#pragma inline_asm disint
EXPORT UW disint(void)
{
	mvfc	psw, r2;
	mov.l	#PSW_IPL_MASK, r1;
	and	r2, r1;
	shlr	#24, r1;
	and	#PSW_IPL_KEEP_MASK, r2;
	or	#(INTPRI_MAX_INT_PRI * 1000000h), r2
	mvtc	r2, psw
}
#else
EXPORT UW disint(void)
{
	UW	psw, ipl;

	/* Save and raise IPL */
	Asm("mvfc psw, %0" : "=r"(psw));
	ipl = (psw & PSW_IPL_MASK) >> 24;
	psw = (psw & ~PSW_IPL_MASK) | ((UW)INTPRI_MAX_INT_PRI << 24);
	Asm("mvtc %0, psw" :: "r"(psw) : "cc", "memory");

	return ipl;
}
#endif

/* 
 * Set interrupt level (Set PSW.IPL value to ipl.)
 */
#if defined(__CCRX__)
#pragma inline_asm setint
EXPORT void setint(UW ipl)
{
	mvfc	psw, r2;
	and	#PSW_IPL_KEEP_MASK, r2;
	shll	#24, r1;
	or	r1, r2;
	mvtc 	r2, psw;
}
#else
EXPORT void setint(UW ipl)
{
	UW	psw;

	Asm("mvfc psw, %0" : "=r"(psw));
	psw = (psw & ~PSW_IPL_MASK) | (ipl << 24);
	Asm("mvtc %0, psw" :: "r"(psw) : "cc", "memory");
}
#endif

/*
 * Set Interrupt Mask Level in CPU
 */
EXPORT void SetCpuIntLevel( INT level )
{
	level--;
	if(level >= INTLEVEL_EI && level <= INTLEVEL_DI) {
		setint((UW)level);
	}
}

/*
 * Get Interrupt Mask Level in CPU
 */
#if defined(__CCRX__)
#pragma inline_asm GetCpuIntLevel
EXPORT INT GetCpuIntLevel( void )
{
	mvfc	psw, r1;
	and	#PSW_IPL_MASK, r1;
	shlr	#24, r1;
	add	#1, r1;
}
#else
EXPORT INT GetCpuIntLevel(void)
{
	UW	psw;

	Asm("mvfc psw, %0" : "=r"(psw));

	return (INT)((psw & PSW_IPL_MASK) >> 24) + 1;
}
#endif


/*----------------------------------------------------------------------*/
/*
 * Interrupt controller (ICUb) Control
 *
 */

IMPORT const H	IPR_index[];

/*
 * Enable interrupt 
 *	Enables the interrupt specified in intno.
 *	External Interrupt can be specified. 
 */
EXPORT void EnableInt( UINT intno, INT level )
{
	UINT	imask;

#if USE_GROUP_INT	/* Group Interrupt */
	if(intno >= INTNO_GROUP_TOP) {
		knl_enable_gint( intno);
		return;
	}
#endif /* USE_GROUP_INT */

	if((intno < 16) || (intno >= N_INTVEC0)) {
		return;
	}

	DI(imask);

	if( IPR_index[intno-16] >= 0 ){
	/* Disable the interrupt before set priority level. */
		*(_UB*)(ICU_IER(intno)) &= (UB)~ICU_IER_IEN(intno);
	/* Set interrupt priority level. */
		*(_UB*)(ICU_IPR((UW)IPR_index[intno-16])) = (UB)level;
	/* Enables the specified interrupt. */
		*(_UB*)(ICU_IER(intno)) |= ICU_IER_IEN(intno);
	}

	EI(imask);
}

/*
 * Disable interrupt 
 *	Disables the interrupt specified in intno.
 *	External Interrupt can be specified. 
 */
EXPORT void DisableInt( UINT intno )
{
	UINT	imask;

#if USE_GROUP_INT	/* Group INterrupt */
	if(intno >= INTNO_GROUP_TOP) {
		knl_disable_gint( intno);
		return;
	}
#endif /* USE_GROUP_INT */

	if((intno < 16) || (intno >= N_INTVEC0)) {
		return;
	}

	if( IPR_index[intno-16] >= 0){
		DI(imask);
		*(_UB*)(ICU_IER(intno)) &= (UB)~ICU_IER_IEN(intno);	/* Disable interrupt */
		EI(imask);
	}
}

/*
 * Clear interrupt
 *	Clear the interrupt specified in intno.
 *	External Interrupt can be specified. 
 */
EXPORT void ClearInt( UINT intno )
{
#if USE_GROUP_INT	/* Group INterrupt */
	if(intno >= INTNO_GROUP_TOP) {
		knl_clear_gint( intno);
		return;
	}
#endif /* USE_GROUP_INT */

	if(intno < 16 || intno >= N_INTVEC0) {
		return;
	}
	if(IPR_index[intno - 16] < 0) {
		return;
	}

	*(_UB*)(ICU_IR(intno)) = 0;
}

/*
 * Issue EOI to interrupt controller
 */
EXPORT void EndOfInt(UINT intno)
{
	/* No opetarion. */
	(void)intno;
}

/*
 * Check active state
 *	Current active state for the associated interrupt
 *	External Interrupt can be specified. 
 */
EXPORT BOOL CheckInt( UINT intno )
{
#if USE_GROUP_INT	/* Group INterrupt */
	if(intno >= INTNO_GROUP_TOP) {
		return knl_check_gint( intno);
	}
#endif /* USE_GROUP_INT */

	return (*(_UB*)(ICU_IR(intno)));
}


#endif /* CPU_CORE_RXV3E */
