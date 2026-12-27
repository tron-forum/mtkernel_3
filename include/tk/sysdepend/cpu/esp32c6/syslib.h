/*
 *	syslib.h
 *
 *	micro T-Kernel system library (ESP32-C6)
 */

#ifndef __TK_SYSLIB_CPU_DEPEND_H__
#define __TK_SYSLIB_CPU_DEPEND_H__

#include "../core/riscv/syslib.h"

/*
 * Interrupt numbers are the chip's peripheral source numbers. Levels run
 * from 1 (most urgent) to 14, as on the Arm targets.
 */
#define IM_LEVEL	0x0000		/* Level triggered */
#define IM_EDGE		0x0001		/* Edge triggered */

/*
 * I/O port access
 */
Inline void out_w( UW port, UW data )
{
	*(_UW*)port = data;
}
Inline void out_h( UW port, UH data )
{
	*(_UH*)port = data;
}
Inline void out_b( UW port, UB data )
{
	*(_UB*)port = data;
}

Inline UW in_w( UW port )
{
	return *(_UW*)port;
}
Inline UH in_h( UW port )
{
	return *(_UH*)port;
}
Inline UB in_b( UW port )
{
	return *(_UB*)port;
}

#endif /* __TK_SYSLIB_CPU_DEPEND_H__ */
