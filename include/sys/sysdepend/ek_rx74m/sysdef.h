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
 *	sysdef.h
 *
 *	System dependencies definition (EK-RX74M depended)
 *	Included also from assembler program.
 */

#ifndef __SYS_SYSDEF_DEPEND_H__
#define __SYS_SYSDEF_DEPEND_H__


/* CPU-dependent definition */
#include "../cpu/rx74m/sysdef.h"

/* ------------------------------------------------------------------------ */
/*
 * Maximum value of Power-saving mode switching prohibition request.
 * Use in tk_set_pow API.
 */
#define LOWPOW_LIMIT	0x7fff		/* Maximum number for disabling */

/* ------------------------------------------------------------------------ */
/* System Memory Area information
 *     UNUSED_RAM_TOP: Start address of unused area in RAM
 *     (This information is obtained from the linker information.)
 */
#if !defined(_in_asm_source_)
extern unsigned char knl_unused_ram_top[];
#define UNUSED_RAM_TOP		(knl_unused_ram_top)
#endif

#endif /* __SYS_SYSDEF_DEPEND_H__ */
