/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.03
 *
 *    Copyright (C) 2006-2021 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2021/03/31.
 *
 *----------------------------------------------------------------------
 */

/*
 *	profile.h
 *
 *	Service Profile (STM32L4 IoT-Engine depended)
 */

#ifndef __SYS_DEPEND_PROFILE_H__
#define __SYS_DEPEND_PROFILE_H__

/*
 **** CPU-depeneded profile (STM32L4)
 */
#include "../cpu/stm32l4/profile.h"

/*
 **** Target-depeneded profile (STM32L4 IoT-Engine)
 */

/*
 * Power management
 */
#define TK_SUPPORT_LOWPOWER	USE_LOWPOWER	/* Support of power management */



#endif /* __SYS_DEPEND_PROFILE_H__ */
