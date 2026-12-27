/*
 *	syslib.h
 *
 *	micro T-Kernel system library (RISC-V core depended)
 */

#ifndef __TK_SYSLIB_DEPEND_CORE_H__
#define __TK_SYSLIB_DEPEND_CORE_H__

#include <tk/errno.h>
#include <sys/sysdef.h>

/* The interrupt state is 0 if interrupts were enabled, 1 if not */
IMPORT UW disint(void);				/* Disable interrupts */
IMPORT UW knl_rv_getint(void);
IMPORT void knl_rv_restore(UW intsts);

#define DI(intsts)		( (intsts) = disint() )
#define EI(intsts)		( knl_rv_restore(intsts) )
#define isDI(intsts)		( (intsts) != 0 )

#define INTLEVEL_DI		(0)
#define INTLEVEL_EI		(255)

#define DINTNO(intvec)		(intvec)

#endif /* __TK_SYSLIB_DEPEND_CORE_H__ */
