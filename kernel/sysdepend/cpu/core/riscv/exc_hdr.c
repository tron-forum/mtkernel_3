/*
 *	exc_hdr.c
 *
 *	Default handler for traps the kernel does not handle (RISC-V)
 */
#include <sys/machine.h>
#ifdef CPU_CORE_RISCV

#include "kernel.h"
#include <tm/tmonitor.h>

WEAK_FUNC EXPORT void knl_unhandled_trap( UW mcause )
{
#if (USE_EXCEPTION_DBG_MSG && USE_TMONITOR)
	tm_printf((UB*)"*** Unhandled trap *** mcause:%x\n", mcause);
#endif
	for(;;);
}
#endif /* CPU_CORE_RISCV */
