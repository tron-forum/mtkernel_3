/*
 *	cpu_task.h
 *
 *	Task context (RISC-V); the frame is built by context.rs
 */

#ifndef _SYSDEPEND_CPU_CORE_CPUTASK_
#define _SYSDEPEND_CPU_CORE_CPUTASK_

/* A dormant task's stack holds one register frame */
#define DORMANT_STACK_SIZE	( sizeof(VW) * 32 )

/* The Rust code finds the saved stack pointer at this offset */
_Static_assert(__builtin_offsetof(TCB, tskctxb) == 24, "TCB layout: update context.rs");

IMPORT void *knl_rv_setup_context( void *isstack, FP task );
IMPORT void knl_rv_setup_stacd( void *ssp, INT stacd, void *exinf );

Inline void knl_setup_context( TCB *tcb )
{
	tcb->tskctxb.ssp = knl_rv_setup_context(tcb->isstack, tcb->task);
}

Inline void knl_setup_stacd( TCB *tcb, INT stacd )
{
	knl_rv_setup_stacd(tcb->tskctxb.ssp, stacd, tcb->exinf);
}

Inline void knl_cleanup_context( TCB *tcb )
{
}

#endif /* _SYSDEPEND_CPU_CORE_CPUTASK_ */
