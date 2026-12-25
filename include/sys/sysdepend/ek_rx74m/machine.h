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
 *	machine.h
 *
 *	Machine type definition (EK-RX74M)
 */

#ifndef __SYS_SYSDEPEND_MACHINE_H__
#define __SYS_SYSDEPEND_MACHINE_H__

/*
 * [TYPE]_[CPU]		TARGET SYSTEM
 * CPU_xxxx		CPU type
 * CPU_CORE_xxx		CPU core type
 */

/* ----- EK-RX74M (CPU: RX74) definition ----- */
#define EK_RX74M		1	/*  Target Board : EK-RX74M */

#define CPU_RX74		1	/* Target CPU Type : RX74 */
#define CPU_RX74M		1	/* Target CPU       : RX74M */

#define CPU_CORE_RXV3E		1	/* Target CPU-Core Type : RXv3e */

#define TARGET_DIR		ek_rx74m	/* Sysdepend-Directory name */

#define KNL_SYSDEP_PATH		ek_rx74m	/* Kernel sysdepend path */

/*
 **** CPU-depeneded profile (RX74M)
 */
#include "../cpu/rx74m/machine.h"


#endif /* __SYS_SYSDEPEND_MACHINE_H__ */
