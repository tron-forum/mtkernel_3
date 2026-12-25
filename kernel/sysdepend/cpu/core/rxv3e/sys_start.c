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

#include <sys/machine.h>
#ifdef CPU_CORE_RXV3E

/*
 *	sys_start.c (RXv3e)
 *	Kernel start routine
 */

#include "kernel.h"
#include "../../../sysdepend.h"

#include <tm/tmonitor.h>


/* Low level memory manager information */
EXPORT	void	*knl_lowmem_top;		/* Head of area (Low address) */
EXPORT	void	*knl_lowmem_limit;		/* End of area (High address) */

#if USE_STATIC_SYS_MEM
#if defined(__CCRX__)
#pragma section B .bss.mtk_system
EXPORT UW knl_system_mem[SYSTEM_MEM_SIZE/sizeof(UW)];
#pragma section
#else
Section(EXPORT UW knl_system_mem[SYSTEM_MEM_SIZE/sizeof(UW)], .bss.mtk_system);
#endif
#endif

#if USE_DEBUG_SYSMEMINFO
EXPORT void		*knl_sysmem_top	= 0;
EXPORT void		*knl_sysmem_end	= 0;
#endif

/* ------------------------------------------------------------------------ */
/*
 * Reset Handler Main routine (Called from reset_hdl.src)
 */

EXPORT void knl_start_mtkernel(void)
{
	UW	*src, *top;
	INT	i;

#if DONT_USE_RESETHDR
	disint();		/* Disable Interrupt */
	knl_startup_hw();
#endif

#if !USE_STATIC_IVT
	/* Load Interrupt Vector Table from ROM to RAM */
#if USE_KNL_VECTBL
	src = (UW*)knl_int_vect_rom;
#else
	knl_fsp_int_vect = (const FP*)knl_get_intb();	/* Save FSP vector table */
	src = (UW*)knl_fsp_int_vect;
#endif
	top = (UW*)knl_int_vect_ram;
	for(i=0; i < (N_INTVEC0); i++) {
		*top++ = *src++;
	}
	/* Set Vector Table offset to SRAM */
	knl_set_intb((UW)knl_int_vect_ram);

	/* Load HLL-Interrupt Handler Table from ROM to RAM */
	src = (UW*)knl_hll_inthdr_rom;
	top = (UW*)knl_hll_inthdr_ram;
	for(i=0; i < (N_INTVEC0); i++) {
		*top++ = *src++;
	}
#endif

#if USE_IMALLOC
#if USE_STATIC_SYS_MEM
	knl_lowmem_top = knl_system_mem;
	knl_lowmem_limit = &knl_system_mem[SYSTEM_MEM_SIZE/sizeof(UW)];
#else
	/* Set System memory area */
	if(INTERNAL_RAM_START > SYSTEMAREA_TOP) {
		knl_lowmem_top = (UW*)INTERNAL_RAM_START;
	} else {
		knl_lowmem_top = (UW*)SYSTEMAREA_TOP;
	}
	if((UW)knl_lowmem_top < (UW)UNUSED_RAM_TOP) {
		knl_lowmem_top = (UW*)UNUSED_RAM_TOP;
	}

	if((SYSTEMAREA_END != 0) && (INTERNAL_RAM_END > CNF_SYSTEMAREA_END)) {
		knl_lowmem_limit = (UW*)(SYSTEMAREA_END - EXC_STACK_SIZE);
	} else {
		knl_lowmem_limit = (UW*)(INTERNAL_RAM_END - EXC_STACK_SIZE);
	}
#endif
	
#if USE_DEBUG_SYSMEMINFO
	knl_sysmem_top	= knl_lowmem_top;
	knl_sysmem_end	= knl_lowmem_limit;
#endif	/* USE_DEBUG_MEMINFO */
#endif

	/* Startup Kernel */
#if ADD_PREFIX_MAIN_FUNC
	knl_main();		/**** No return ****/
#else
	main();			/**** No return ****/
#endif
	while(1);	/* guard - infinite loops */
}

#endif	/* CPU_CORE_RXV3E */