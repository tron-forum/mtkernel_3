/*
 *	cpu_status.h
 *
 *	CPU status (RISC-V)
 */

#ifndef _SYSDEPEND_CPU_CORE_STATUS_
#define _SYSDEPEND_CPU_CORE_STATUS_

#include <tk/syslib.h>
#include <sys/sysdef.h>
#include "sysdepend.h"

IMPORT void knl_dispatch(void);

/*
 * Critical section: dispatch at the end if a different task should run
 */
#define BEGIN_CRITICAL_SECTION	{ UINT _intsts_ = disint();
#define END_CRITICAL_SECTION	if ( !isDI(_intsts_)			\
				  && knl_ctxtsk != knl_schedtsk		\
				  && !knl_dispatch_disabled ) {		\
					knl_dispatch();			\
				}					\
				knl_rv_restore(_intsts_); }

#define BEGIN_DISABLE_INTERRUPT	{ UINT _intsts_ = disint();
#define END_DISABLE_INTERRUPT	knl_rv_restore(_intsts_); }

#define ENABLE_INTERRUPT	{ knl_rv_restore(0); }
#define DISABLE_INTERRUPT	{ disint(); }
#define ENABLE_INTERRUPT_UPTO(level)	{ knl_rv_restore(0); }

/*
 * Task-independent part
 */
IMPORT	W	knl_taskindp;

Inline BOOL knl_isTaskIndependent( void )
{
	return ( knl_taskindp > 0 )? TRUE: FALSE;
}
Inline void knl_EnterTaskIndependent( void )
{
	knl_taskindp++;
}
Inline void knl_LeaveTaskIndependent( void )
{
	knl_taskindp--;
}
#define ENTER_TASK_INDEPENDENT	{ knl_EnterTaskIndependent(); }
#define LEAVE_TASK_INDEPENDENT	{ knl_LeaveTaskIndependent(); }

/*
 * Context checks
 */
#define in_indp()	( knl_isTaskIndependent() || knl_ctxtsk == NULL )
#define in_ddsp()	( knl_dispatch_disabled	\
			|| in_indp()		\
			|| isDI(knl_rv_getint()) )
#define in_loc()	( isDI(knl_rv_getint())	\
			|| in_indp() )
#define in_qtsk()	( knl_ctxtsk->sysmode > knl_ctxtsk->isysmode )

#endif /* _SYSDEPEND_CPU_CORE_STATUS_ */
