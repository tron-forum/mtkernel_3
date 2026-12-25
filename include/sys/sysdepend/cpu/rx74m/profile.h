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

/*
 *	profile.h
 *
 *	Service Profile (RX74M depended)
 */

#ifndef __SYS_DEPEND_PROFILE_CPU_H__
#define __SYS_DEPEND_PROFILE_CPU_H__

/*
 **** CPU core-depeneded profile (RXv3e)
 */
#include "../core/rxv3e/profile.h"

/*
 **** CPU-depeneded profile (RX74M)
 */

/*
 * Cache control
 */
#if USE_CACHE
#undef	TK_SUPPORT_CACHECTRL
#undef	TK_SUPPORT_SETCACHEMODE
#undef	TK_SUPPORT_WBCACHE
#undef	TK_SUPPORT_WTCACHE

#define TK_SUPPORT_CACHECTRL	TRUE			/* Support of cache control */
#define TK_SUPPORT_SETCACHEMODE	TRUE			/* Support of set cache mode */
#define TK_SUPPORT_WBCACHE	TRUE			/* Support of write-back cache */
#define TK_SUPPORT_WTCACHE	TRUE			/* Support of write-through cache */
#endif

/*
 * Device Support
 */
#define TK_SUPPORT_IOPORT	TRUE		/* Support of I/O port access */

/*
 * physical timer
 */
#if USE_PTMR
#define TK_SUPPORT_PTIMER	TRUE		/* Support of physical timer */
#define TK_MAX_PTIMER		2		/* Maximum number of physical timers. */
#else
#define TK_SUPPORT_PTIMER	FALSE		/* Support of physical timer */
#define TK_MAX_PTIMER		0		/* Maximum number of physical timers. */
#endif

#endif /* __SYS_DEPEND_PROFILE_CPU_H__ */
