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
#ifdef CPU_RX74M

/*
 *	hllint_tbl.c (RX74M)
 *	HLL Interrupt Handler Table (ROM)
 */

#include "kernel.h"
#include "../../sysdepend.h"

#if USE_GROUP_INT
#define GROUP_INT_HANDLER	knl_group_inthdr
#else
#define GROUP_INT_HANDLER	Default_Handler
#endif /* USE_GROUP_INT */

/* ------------------------------------------------------------------------ */
/*
 * HLL Interrupt Handler Table (ROM)
 *
 */
Section(EXPORT void (* const knl_hll_inthdr_rom[])(), .rodata.hvectors) = {
	Default_Handler,			/* Unconditional trap */
	Default_Handler,			/* Dispatch (reserved) */
	Default_Handler,			/* System call (reserved) */
	Default_Handler,			/* System call : tk_ret_int */
	Default_Handler,			/* Debugger support (reserved) */
	Default_Handler,			/* INT 5 */
	Default_Handler,			/* INT 6 */
	Default_Handler,			/* INT 7 */
	Default_Handler,			/* INT 8 */
	Default_Handler,			/* INT 9 */
	Default_Handler,			/* INT 10 */
	Default_Handler,			/* INT 11 */
	Default_Handler,			/* INT 12 */
	Default_Handler,			/* INT 13 */
	Default_Handler,			/* INT 14 */
	Default_Handler,			/* INT 15 */
	Default_Handler,			/* BUS_BUSERR */
	GROUP_INT_HANDLER,			/* ICU_GROUPIL0_S *** group interrupt *** */
	Default_Handler,			/* ICU_GROUPIL0_NS */
	GROUP_INT_HANDLER,			/* ICU_GROUPIL1_S *** group interrupt *** */
	Default_Handler,			/* ICU_GROUPIL1_NS */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* ICU_SWINT2 */
	Default_Handler,			/* ICU_SWINT */
	Default_Handler,			/* CMT0_CMI0 */
	Default_Handler,			/* CMT1_CMI1 */
	knl_timer_handler,			/* CMTW0_CMWI0  **** System timer **** */
	Default_Handler,			/* CMTW1_CMWI1 */
	Default_Handler,			/* MRAM_MRDYI */
	Default_Handler,			/* MRAM_MRPRRI */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* ICU_IRQ0 */
	Default_Handler,			/* ICU_IRQ1 */
	Default_Handler,			/* ICU_IRQ2 */
	Default_Handler,			/* ICU_IRQ3 */
	Default_Handler,			/* ICU_IRQ4 */
	Default_Handler,			/* ICU_IRQ5 */
	Default_Handler,			/* ICU_IRQ6 */
	Default_Handler,			/* ICU_IRQ7 */
	Default_Handler,			/* ICU_IRQ8 */
	Default_Handler,			/* ICU_IRQ9 */
	Default_Handler,			/* ICU_IRQ10 */
	Default_Handler,			/* ICU_IRQ11 */
	Default_Handler,			/* ICU_IRQ12 */
	Default_Handler,			/* ICU_IRQ13 */
	Default_Handler,			/* ICU_IRQ14 */
	Default_Handler,			/* ICU_IRQ15 */
	Default_Handler,			/* RI3C0_WUI */
	Default_Handler,			/* RIICHS1_WUI */
	Default_Handler,			/* RIICHS2_WUI */
	Default_Handler,			/* VBATT_TAMPDI */
	Default_Handler,			/* PDMIF_SDET */
	Default_Handler,			/* SOST_SOSTDI */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* PVD1_PVD1 */
	Default_Handler,			/* PVD2_PVD2 */
	Default_Handler,			/* USB0_USBR */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* RTC_ALM */
	Default_Handler,			/* RTC_PRD */
	Default_Handler,			/* USBHS_USBHSR */
	Default_Handler,			/* IWDT_IWUNI */
	Default_Handler,			/* WDT_WUNI */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	Default_Handler,			/* Reserved */
	GROUP_INT_HANDLER,			/* ICU_GROUPBL0_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPBL1_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL0_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL1_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL2_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL3_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL4_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL5_S *** group interrupt *** */
	GROUP_INT_HANDLER,			/* ICU_GROUPAL6_S *** group interrupt *** */
	Default_Handler,			/* ICU_GROUPBL0_NS */
	Default_Handler,			/* ICU_GROUPBL1_NS */
	Default_Handler,			/* ICU_GROUPAL0_NS */
	Default_Handler,			/* ICU_GROUPAL1_NS */
	Default_Handler,			/* ICU_GROUPAL2_NS */
	Default_Handler,			/* ICU_GROUPAL3_NS */
	Default_Handler,			/* ICU_GROUPAL4_NS */
	Default_Handler,			/* ICU_GROUPAL5_NS */
	Default_Handler,			/* ICU_GROUPAL6_NS */
	Default_Handler,			/* DMAC_DMAC0I */
	Default_Handler,			/* DMAC_DMAC1I */
	Default_Handler,			/* DMAC_DMAC2I */
	Default_Handler,			/* DMAC_DMAC3I */
	Default_Handler,			/* DMAC_DMAC74I */
	Default_Handler,			/* OST_OSTDI */
	Default_Handler,			/* EXDMAC_EXDMAC0I */
	Default_Handler,			/* EXDMAC_EXDMAC1I */
	Default_Handler,			/* PERIX SLIX128 (SLI128/IRQ16) */
	Default_Handler,			/* PERIX SLIX129 (SLI129/IRQ17) */
	Default_Handler,			/* PERIX SLIX130 (SLI130/IRQ18) */
	Default_Handler,			/* PERIX SLIX131 (SLI131/IRQ19) */
	Default_Handler,			/* PERIX SLIX132 (SLI132/IRQ20) */
	Default_Handler,			/* PERIX SLIX133 (SLI133/IRQ21) */
	Default_Handler,			/* PERIX SLIX134 (SLI134/IRQ22) */
	Default_Handler,			/* PERIX SLIX135 (SLI135/IRQ23) */
	Default_Handler,			/* PERIX SLIX136 (SLI136/IRQ24) */
	Default_Handler,			/* PERIX SLIX137 (SLI137/IRQ25) */
	Default_Handler,			/* PERIX SLIX138 (SLI138/IRQ26) */
	Default_Handler,			/* PERIX SLIX139 (SLI139/IRQ27) */
	Default_Handler,			/* PERIX SLIX140 (SLI140/IRQ28) */
	Default_Handler,			/* PERIX SLIX141 (SLI141/IRQ29) */
	Default_Handler,			/* PERIX SLIX142 (SLI142/IRQ30) */
	Default_Handler,			/* PERIX SLIX143 (SLI143/IRQ31) */
	Default_Handler,			/* PERI SLI144 */
	Default_Handler,			/* PERI SLI145 */
	Default_Handler,			/* PERI SLI146 */
	Default_Handler,			/* PERI SLI147 */
	Default_Handler,			/* PERI SLI148 */
	Default_Handler,			/* PERI SLI149 */
	Default_Handler,			/* PERI SLI150 */
	Default_Handler,			/* PERI SLI151 */
	Default_Handler,			/* PERI SLI152 */
	Default_Handler,			/* PERI SLI153 */
	Default_Handler,			/* PERI SLI154 */
	Default_Handler,			/* PERI SLI155 */
	Default_Handler,			/* PERI SLI156 */
	Default_Handler,			/* PERI SLI157 */
	Default_Handler,			/* PERI SLI158 */
	Default_Handler,			/* PERI SLI159 */
	Default_Handler,			/* PERI SLI160 */
	Default_Handler,			/* PERI SLI161 */
	Default_Handler,			/* PERI SLI162 */
	Default_Handler,			/* PERI SLI163 */
	Default_Handler,			/* PERI SLI164 */
	Default_Handler,			/* PERI SLI165 */
	Default_Handler,			/* PERI SLI166 */
	Default_Handler,			/* PERI SLI167 */
	Default_Handler,			/* PERI SLI168 */
	Default_Handler,			/* PERI SLI169 */
	Default_Handler,			/* PERI SLI170 */
	Default_Handler,			/* PERI SLI171 */
	Default_Handler,			/* PERI SLI172 */
	Default_Handler,			/* PERI SLI173 */
	Default_Handler,			/* PERI SLI174 */
	Default_Handler,			/* PERI SLI175 */
	Default_Handler,			/* PERI SLI176 */
	Default_Handler,			/* PERI SLI177 */
	Default_Handler,			/* PERI SLI178 */
	Default_Handler,			/* PERI SLI179 */
	Default_Handler,			/* PERI SLI180 */
	Default_Handler,			/* PERI SLI181 */
	Default_Handler,			/* PERI SLI182 */
	Default_Handler,			/* PERI SLI183 */
	Default_Handler,			/* PERI SLI184 */
	Default_Handler,			/* PERI SLI185 */
	Default_Handler,			/* PERI SLI186 */
	Default_Handler,			/* PERI SLI187 */
	Default_Handler,			/* PERI SLI188 */
	Default_Handler,			/* PERI SLI189 */
	Default_Handler,			/* PERI SLI190 */
	Default_Handler,			/* PERI SLI191 */
	Default_Handler,			/* PERI SLI192 */
	Default_Handler,			/* PERI SLI193 */
	Default_Handler,			/* PERI SLI194 */
	Default_Handler,			/* PERI SLI195 */
	Default_Handler,			/* PERI SLI196 */
	Default_Handler,			/* PERI SLI197 */
	Default_Handler,			/* PERI SLI198 */
	Default_Handler,			/* PERI SLI199 */
	Default_Handler,			/* PERI SLI200 */
	Default_Handler,			/* PERI SLI201 */
	Default_Handler,			/* PERI SLI202 */
	Default_Handler,			/* PERI SLI203 */
	Default_Handler,			/* PERI SLI204 */
	Default_Handler,			/* PERI SLI205 */
	Default_Handler,			/* PERI SLI206 */
	Default_Handler,			/* PERI SLI207 */
	Default_Handler,			/* PERI SLI208 */
	Default_Handler,			/* PERI SLI209 */
	Default_Handler,			/* PERI SLI210 */
	Default_Handler,			/* PERI SLI211 */
	Default_Handler,			/* PERI SLI212 */
	Default_Handler,			/* PERI SLI213 */
	Default_Handler,			/* PERI SLI214 */
	Default_Handler,			/* PERI SLI215 */
	Default_Handler,			/* PERI SLI216 */
	Default_Handler,			/* PERI SLI217 */
	Default_Handler,			/* PERI SLI218 */
	Default_Handler,			/* PERI SLI219 */
	Default_Handler,			/* PERI SLI220 */
	Default_Handler,			/* PERI SLI221 */
	Default_Handler,			/* PERI SLI222 */
	Default_Handler,			/* PERI SLI223 */
	Default_Handler,			/* PERI SLI224 */
	Default_Handler,			/* PERI SLI225 */
	Default_Handler,			/* PERI SLI226 */
	Default_Handler,			/* PERI SLI227 */
	Default_Handler,			/* PERI SLI228 */
	Default_Handler,			/* PERI SLI229 */
	Default_Handler,			/* PERI SLI230 */
	Default_Handler,			/* PERI SLI231 */
	Default_Handler,			/* PERI SLI232 */
	Default_Handler,			/* PERI SLI233 */
	Default_Handler,			/* PERI SLI234 */
	Default_Handler,			/* PERI SLI235 */
	Default_Handler,			/* PERI SLI236 */
	Default_Handler,			/* PERI SLI237 */
	Default_Handler,			/* PERI SLI238 */
	Default_Handler,			/* PERI SLI239 */
	Default_Handler,			/* PERI SLI240 */
	Default_Handler,			/* PERI SLI241 */
	Default_Handler,			/* PERI SLI242 */
	Default_Handler,			/* PERI SLI243 */
	Default_Handler,			/* PERI SLI244 */
	Default_Handler,			/* PERI SLI245 */
	Default_Handler,			/* PERI SLI246 */
	Default_Handler,			/* PERI SLI247 */
	Default_Handler,			/* PERI SLI248 */
	Default_Handler,			/* PERI SLI249 */
	Default_Handler,			/* PERI SLI250 */
	Default_Handler,			/* PERI SLI251 */
	Default_Handler,			/* PERI SLI252 */
	Default_Handler,			/* PERI SLI253 */
	Default_Handler,			/* PERI SLI254 */
	Default_Handler,			/* PERI SLI255 */
};

#endif /* CPU_RX74M */
