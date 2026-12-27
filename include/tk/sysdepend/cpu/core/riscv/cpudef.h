/*
 *	cpudef.h
 *
 *	CPU dependencies (RISC-V core depended)
 */

#ifndef __TK_CPUDEF_CORE_H__
#define __TK_CPUDEF_CORE_H__

#define	TA_COPS		0
#define TA_FPU		TA_COP0		/* no FPU; only for the API checks */

/* The layout is shared with the Rust code (context.rs) */
typedef struct t_regs {
	VW	r[27];		/* a0-a7, s0-s11, t0-t6 */
	void	*ra;		/* Return address x1 */
} T_REGS;

typedef struct t_eit {
	void	*pc;		/* mepc */
	UW	mstatus;
	UW	taskmode;	/* Task mode flag */
} T_EIT;

typedef struct t_cregs {
	void	*ssp;		/* System stack pointer */
} T_CREGS;

#endif /* __TK_CPUDEF_CORE_H__ */
