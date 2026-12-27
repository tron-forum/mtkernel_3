/*
 *	sysdepend.h
 *
 *	CPU-dependent definitions (RISC-V)
 */

#ifndef _SYSDEPEND_CPU_CORE_SYSDEPEND_
#define _SYSDEPEND_CPU_CORE_SYSDEPEND_

IMPORT void knl_systim_inthdr(void);		/* System timer interrupt */

/* An exception, or an interrupt nothing is defined for */
IMPORT void knl_unhandled_trap(UW mcause);

typedef struct {
	void	*ssp;		/* System stack pointer */
} CTXB;

#endif /* _SYSDEPEND_CPU_CORE_SYSDEPEND_ */
