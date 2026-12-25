/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.09.B0
 *
 *    Copyright (C) 2006-2026 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2026/12.
 *
 *----------------------------------------------------------------------
 */

/*
 *	syslib.h
 *
 *	micro T-Kernel System Library  (RXv3e core depended)
 */

#ifndef __TK_SYSLIB_DEPEND_CORE_H__
#define __TK_SYSLIB_DEPEND_CORE_H__

#include <tk/errno.h>
#include <sys/sysdef.h>

/*----------------------------------------------------------------------*/
/*
 * CPU interrupt control for RXv3e
 *	'intsts' is the value of PSW register in CPU
 *	disint()  Set PSW.IPL value to INTPRI_MAX_INT_PRI. And return the original PSW.IPL value.
 *	setint()  Set PSW.IPL value to ipl.
 */
IMPORT UW disint( void );
IMPORT void setint( UW intsts );

#define INTLEVEL_DI		(15)
#define INTLEVEL_EI		(0)

#if defined(__GNUC__)
#define DI(intsts)		( (intsts) = (__typeof__(intsts))disint() )
#else
#define DI(intsts)		( (intsts) = disint() )
#endif
#define EI(intsts)		( setint((UW)(intsts)) )
#define isDI(intsts)		( (intsts) >= INTPRI_MAX_INT_PRI )

/*
 * Convert to interrupt definition number
 *
 * For backward compatibility.
 * 	INTVEC has been obsoleted since micro T-Kernel 2.0.
 */
#define DINTNO(intvec)	(intvec)

#endif /* __TK_SYSLIB_DEPEND_CORE_H__ */
