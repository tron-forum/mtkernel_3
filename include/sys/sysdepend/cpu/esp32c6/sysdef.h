/*
 *	sysdef.h
 *
 *	System dependencies (ESP32-C6)
 */

#ifndef __TK_SYSDEF_DEPEND_CPU_H__
#define __TK_SYSDEF_DEPEND_CPU_H__

#include "../../../machine.h"
#include "../core/riscv/sysdef.h"

#define N_INTVEC		77	/* Peripheral interrupt sources */

#define MIN_TIMER_PERIOD	1
#define MAX_TIMER_PERIOD	50

#define CPU_HAS_PTMR		(0)
#define CPU_HAS_FPU		0
#define CPU_HAS_DSP		0

#endif /* __TK_SYSDEF_DEPEND_CPU_H__ */
