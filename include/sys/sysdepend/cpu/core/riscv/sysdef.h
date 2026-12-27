/*
 *	sysdef.h
 *
 *	System dependencies (RISC-V core depended)
 */

#ifndef __SYS_SYSDEF_DEPEND_CORE_H__
#define __SYS_SYSDEF_DEPEND_CORE_H__

/* A task stack also holds a 128-byte register frame and interrupt handlers */
#define MIN_SYS_STACK_SIZE	512
#define DEFAULT_SYS_STKSZ	512

#endif /* __SYS_SYSDEF_DEPEND_CORE_H__ */
