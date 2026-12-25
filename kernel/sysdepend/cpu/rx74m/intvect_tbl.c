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
 *	intvect_tbl.c (RX74M)
 *	Interrupt Vector Table (ROM)
 */

#include "kernel.h"
#include "../../sysdepend.h"

#include "hllint_ent.h"

/* ------------------------------------------------------------------------ */
/*
 * Interrupt Vector Table (ROM)
 *
 */
Section(EXPORT void (* const knl_int_vect_rom[])(), .rodata.rvectors) = {
	hll_inthdr_entry_0,			/* Unconditional trap */
	hll_inthdr_entry_1,			/* Dispatch (reserved) */
	hll_inthdr_entry_2,			/* System call (reserved) */
	hll_inthdr_entry_3,			/* System call : tk_ret_int */
	hll_inthdr_entry_4,			/* Debugger support (reserved) */
	hll_inthdr_entry_5,			/* INT 5 */
	hll_inthdr_entry_6,			/* INT 6 */
	hll_inthdr_entry_7,			/* INT 7 */
	hll_inthdr_entry_8,			/* INT 8 */
	hll_inthdr_entry_9,			/* INT 9 */
	hll_inthdr_entry_10,			/* INT 10 */
	hll_inthdr_entry_11,			/* INT 11 */
	hll_inthdr_entry_12,			/* INT 12 */
	hll_inthdr_entry_13,			/* INT 13 */
	hll_inthdr_entry_14,			/* INT 14 */
	hll_inthdr_entry_15,			/* INT 15 */
	hll_inthdr_entry_16,			/* BUS_BUSERR */
	hll_inthdr_entry_17,			/* ICU_GROUPIL0_S *** group interrupt *** */
	hll_inthdr_entry_18,			/* ICU_GROUPIL0_NS */
	hll_inthdr_entry_19,			/* ICU_GROUPIL1_S *** group interrupt *** */
	hll_inthdr_entry_20,			/* ICU_GROUPIL1_NS */
	hll_inthdr_entry_21,			/* Reserved */
	hll_inthdr_entry_22,			/* Reserved */
	hll_inthdr_entry_23,			/* Reserved */
	hll_inthdr_entry_24,			/* Reserved */
	hll_inthdr_entry_25,			/* Reserved */
	hll_inthdr_entry_26,			/* ICU_SWINT2 */
	hll_inthdr_entry_27,			/* ICU_SWINT */
	hll_inthdr_entry_28,			/* CMT0_CMI0 */
	hll_inthdr_entry_29,			/* CMT1_CMI1 */
	hll_inthdr_entry_30,			/* CMTW0_CMWI0  **** System timer **** */
	hll_inthdr_entry_31,			/* CMTW1_CMWI1 */
	hll_inthdr_entry_32,			/* MRAM_MRDYI */
	hll_inthdr_entry_33,			/* MRAM_MRPRRI */
	hll_inthdr_entry_34,			/* Reserved */
	hll_inthdr_entry_35,			/* Reserved */
	hll_inthdr_entry_36,			/* Reserved */
	hll_inthdr_entry_37,			/* Reserved */
	hll_inthdr_entry_38,			/* Reserved */
	hll_inthdr_entry_39,			/* Reserved */
	hll_inthdr_entry_40,			/* Reserved */
	hll_inthdr_entry_41,			/* Reserved */
	hll_inthdr_entry_42,			/* Reserved */
	hll_inthdr_entry_43,			/* Reserved */
	hll_inthdr_entry_44,			/* Reserved */
	hll_inthdr_entry_45,			/* Reserved */
	hll_inthdr_entry_46,			/* Reserved */
	hll_inthdr_entry_47,			/* Reserved */
	hll_inthdr_entry_48,			/* Reserved */
	hll_inthdr_entry_49,			/* Reserved */
	hll_inthdr_entry_50,			/* Reserved */
	hll_inthdr_entry_51,			/* Reserved */
	hll_inthdr_entry_52,			/* Reserved */
	hll_inthdr_entry_53,			/* Reserved */
	hll_inthdr_entry_54,			/* Reserved */
	hll_inthdr_entry_55,			/* Reserved */
	hll_inthdr_entry_56,			/* Reserved */
	hll_inthdr_entry_57,			/* Reserved */
	hll_inthdr_entry_58,			/* Reserved */
	hll_inthdr_entry_59,			/* Reserved */
	hll_inthdr_entry_60,			/* Reserved */
	hll_inthdr_entry_61,			/* Reserved */
	hll_inthdr_entry_62,			/* Reserved */
	hll_inthdr_entry_63,			/* Reserved */
	hll_inthdr_entry_64,			/* ICU_IRQ0 */
	hll_inthdr_entry_65,			/* ICU_IRQ1 */
	hll_inthdr_entry_66,			/* ICU_IRQ2 */
	hll_inthdr_entry_67,			/* ICU_IRQ3 */
	hll_inthdr_entry_68,			/* ICU_IRQ4 */
	hll_inthdr_entry_69,			/* ICU_IRQ5 */
	hll_inthdr_entry_70,			/* ICU_IRQ6 */
	hll_inthdr_entry_71,			/* ICU_IRQ7 */
	hll_inthdr_entry_72,			/* ICU_IRQ8 */
	hll_inthdr_entry_73,			/* ICU_IRQ9 */
	hll_inthdr_entry_74,			/* ICU_IRQ10 */
	hll_inthdr_entry_75,			/* ICU_IRQ11 */
	hll_inthdr_entry_76,			/* ICU_IRQ12 */
	hll_inthdr_entry_77,			/* ICU_IRQ13 */
	hll_inthdr_entry_78,			/* ICU_IRQ14 */
	hll_inthdr_entry_79,			/* ICU_IRQ15 */
	hll_inthdr_entry_80,			/* RI3C0_WUI */
	hll_inthdr_entry_81,			/* RIICHS1_WUI */
	hll_inthdr_entry_82,			/* RIICHS2_WUI */
	hll_inthdr_entry_83,			/* VBATT_TAMPDI */
	hll_inthdr_entry_84,			/* PDMIF_SDET */
	hll_inthdr_entry_85,			/* SOST_SOSTDI */
	hll_inthdr_entry_86,			/* Reserved */
	hll_inthdr_entry_87,			/* Reserved */
	hll_inthdr_entry_88,			/* PVD1_PVD1 */
	hll_inthdr_entry_89,			/* PVD2_PVD2 */
	hll_inthdr_entry_90,			/* USB0_USBR */
	hll_inthdr_entry_91,			/* Reserved */
	hll_inthdr_entry_92,			/* RTC_ALM */
	hll_inthdr_entry_93,			/* RTC_PRD */
	hll_inthdr_entry_94,			/* USBHS_USBHSR */
	hll_inthdr_entry_95,			/* IWDT_IWUNI */
	hll_inthdr_entry_96,			/* WDT_WUNI */
	hll_inthdr_entry_97,			/* Reserved */
	hll_inthdr_entry_98,			/* Reserved */
	hll_inthdr_entry_99,			/* Reserved */
	hll_inthdr_entry_100,			/* Reserved */
	hll_inthdr_entry_101,			/* Reserved */
	hll_inthdr_entry_102,			/* ICU_GROUPBL0_S *** group interrupt *** */
	hll_inthdr_entry_103,			/* ICU_GROUPBL1_S *** group interrupt *** */
	hll_inthdr_entry_104,			/* ICU_GROUPAL0_S *** group interrupt *** */
	hll_inthdr_entry_105,			/* ICU_GROUPAL1_S *** group interrupt *** */
	hll_inthdr_entry_106,			/* ICU_GROUPAL2_S *** group interrupt *** */
	hll_inthdr_entry_107,			/* ICU_GROUPAL3_S *** group interrupt *** */
	hll_inthdr_entry_108,			/* ICU_GROUPAL4_S *** group interrupt *** */
	hll_inthdr_entry_109,			/* ICU_GROUPAL5_S *** group interrupt *** */
	hll_inthdr_entry_110,			/* ICU_GROUPAL6_S *** group interrupt *** */
	hll_inthdr_entry_111,			/* ICU_GROUPBL0_NS */
	hll_inthdr_entry_112,			/* ICU_GROUPBL1_NS */
	hll_inthdr_entry_113,			/* ICU_GROUPAL0_NS */
	hll_inthdr_entry_114,			/* ICU_GROUPAL1_NS */
	hll_inthdr_entry_115,			/* ICU_GROUPAL2_NS */
	hll_inthdr_entry_116,			/* ICU_GROUPAL3_NS */
	hll_inthdr_entry_117,			/* ICU_GROUPAL4_NS */
	hll_inthdr_entry_118,			/* ICU_GROUPAL5_NS */
	hll_inthdr_entry_119,			/* ICU_GROUPAL6_NS */
	hll_inthdr_entry_120,			/* DMAC_DMAC0I */
	hll_inthdr_entry_121,			/* DMAC_DMAC1I */
	hll_inthdr_entry_122,			/* DMAC_DMAC2I */
	hll_inthdr_entry_123,			/* DMAC_DMAC3I */
	hll_inthdr_entry_124,			/* DMAC_DMAC74I */
	hll_inthdr_entry_125,			/* OST_OSTDI */
	hll_inthdr_entry_126,			/* EXDMAC_EXDMAC0I */
	hll_inthdr_entry_127,			/* EXDMAC_EXDMAC1I */
	hll_inthdr_entry_128,			/* PERIX SLIX128 (SLI128/IRQ16) */
	hll_inthdr_entry_129,			/* PERIX SLIX129 (SLI129/IRQ17) */
	hll_inthdr_entry_130,			/* PERIX SLIX130 (SLI130/IRQ18) */
	hll_inthdr_entry_131,			/* PERIX SLIX131 (SLI131/IRQ19) */
	hll_inthdr_entry_132,			/* PERIX SLIX132 (SLI132/IRQ20) */
	hll_inthdr_entry_133,			/* PERIX SLIX133 (SLI133/IRQ21) */
	hll_inthdr_entry_134,			/* PERIX SLIX134 (SLI134/IRQ22) */
	hll_inthdr_entry_135,			/* PERIX SLIX135 (SLI135/IRQ23) */
	hll_inthdr_entry_136,			/* PERIX SLIX136 (SLI136/IRQ24) */
	hll_inthdr_entry_137,			/* PERIX SLIX137 (SLI137/IRQ25) */
	hll_inthdr_entry_138,			/* PERIX SLIX138 (SLI138/IRQ26) */
	hll_inthdr_entry_139,			/* PERIX SLIX139 (SLI139/IRQ27) */
	hll_inthdr_entry_140,			/* PERIX SLIX140 (SLI140/IRQ28) */
	hll_inthdr_entry_141,			/* PERIX SLIX141 (SLI141/IRQ29) */
	hll_inthdr_entry_142,			/* PERIX SLIX142 (SLI142/IRQ30) */
	hll_inthdr_entry_143,			/* PERIX SLIX143 (SLI143/IRQ31) */
	hll_inthdr_entry_144,			/* PERI SLI144 */
	hll_inthdr_entry_145,			/* PERI SLI145 */
	hll_inthdr_entry_146,			/* PERI SLI146 */
	hll_inthdr_entry_147,			/* PERI SLI147 */
	hll_inthdr_entry_148,			/* PERI SLI148 */
	hll_inthdr_entry_149,			/* PERI SLI149 */
	hll_inthdr_entry_150,			/* PERI SLI150 */
	hll_inthdr_entry_151,			/* PERI SLI151 */
	hll_inthdr_entry_152,			/* PERI SLI152 */
	hll_inthdr_entry_153,			/* PERI SLI153 */
	hll_inthdr_entry_154,			/* PERI SLI154 */
	hll_inthdr_entry_155,			/* PERI SLI155 */
	hll_inthdr_entry_156,			/* PERI SLI156 */
	hll_inthdr_entry_157,			/* PERI SLI157 */
	hll_inthdr_entry_158,			/* PERI SLI158 */
	hll_inthdr_entry_159,			/* PERI SLI159 */
	hll_inthdr_entry_160,			/* PERI SLI160 */
	hll_inthdr_entry_161,			/* PERI SLI161 */
	hll_inthdr_entry_162,			/* PERI SLI162 */
	hll_inthdr_entry_163,			/* PERI SLI163 */
	hll_inthdr_entry_164,			/* PERI SLI164 */
	hll_inthdr_entry_165,			/* PERI SLI165 */
	hll_inthdr_entry_166,			/* PERI SLI166 */
	hll_inthdr_entry_167,			/* PERI SLI167 */
	hll_inthdr_entry_168,			/* PERI SLI168 */
	hll_inthdr_entry_169,			/* PERI SLI169 */
	hll_inthdr_entry_170,			/* PERI SLI170 */
	hll_inthdr_entry_171,			/* PERI SLI171 */
	hll_inthdr_entry_172,			/* PERI SLI172 */
	hll_inthdr_entry_173,			/* PERI SLI173 */
	hll_inthdr_entry_174,			/* PERI SLI174 */
	hll_inthdr_entry_175,			/* PERI SLI175 */
	hll_inthdr_entry_176,			/* PERI SLI176 */
	hll_inthdr_entry_177,			/* PERI SLI177 */
	hll_inthdr_entry_178,			/* PERI SLI178 */
	hll_inthdr_entry_179,			/* PERI SLI179 */
	hll_inthdr_entry_180,			/* PERI SLI180 */
	hll_inthdr_entry_181,			/* PERI SLI181 */
	hll_inthdr_entry_182,			/* PERI SLI182 */
	hll_inthdr_entry_183,			/* PERI SLI183 */
	hll_inthdr_entry_184,			/* PERI SLI184 */
	hll_inthdr_entry_185,			/* PERI SLI185 */
	hll_inthdr_entry_186,			/* PERI SLI186 */
	hll_inthdr_entry_187,			/* PERI SLI187 */
	hll_inthdr_entry_188,			/* PERI SLI188 */
	hll_inthdr_entry_189,			/* PERI SLI189 */
	hll_inthdr_entry_190,			/* PERI SLI190 */
	hll_inthdr_entry_191,			/* PERI SLI191 */
	hll_inthdr_entry_192,			/* PERI SLI192 */
	hll_inthdr_entry_193,			/* PERI SLI193 */
	hll_inthdr_entry_194,			/* PERI SLI194 */
	hll_inthdr_entry_195,			/* PERI SLI195 */
	hll_inthdr_entry_196,			/* PERI SLI196 */
	hll_inthdr_entry_197,			/* PERI SLI197 */
	hll_inthdr_entry_198,			/* PERI SLI198 */
	hll_inthdr_entry_199,			/* PERI SLI199 */
	hll_inthdr_entry_200,			/* PERI SLI200 */
	hll_inthdr_entry_201,			/* PERI SLI201 */
	hll_inthdr_entry_202,			/* PERI SLI202 */
	hll_inthdr_entry_203,			/* PERI SLI203 */
	hll_inthdr_entry_204,			/* PERI SLI204 */
	hll_inthdr_entry_205,			/* PERI SLI205 */
	hll_inthdr_entry_206,			/* PERI SLI206 */
	hll_inthdr_entry_207,			/* PERI SLI207 */
	hll_inthdr_entry_208,			/* PERI SLI208 */
	hll_inthdr_entry_209,			/* PERI SLI209 */
	hll_inthdr_entry_210,			/* PERI SLI210 */
	hll_inthdr_entry_211,			/* PERI SLI211 */
	hll_inthdr_entry_212,			/* PERI SLI212 */
	hll_inthdr_entry_213,			/* PERI SLI213 */
	hll_inthdr_entry_214,			/* PERI SLI214 */
	hll_inthdr_entry_215,			/* PERI SLI215 */
	hll_inthdr_entry_216,			/* PERI SLI216 */
	hll_inthdr_entry_217,			/* PERI SLI217 */
	hll_inthdr_entry_218,			/* PERI SLI218 */
	hll_inthdr_entry_219,			/* PERI SLI219 */
	hll_inthdr_entry_220,			/* PERI SLI220 */
	hll_inthdr_entry_221,			/* PERI SLI221 */
	hll_inthdr_entry_222,			/* PERI SLI222 */
	hll_inthdr_entry_223,			/* PERI SLI223 */
	hll_inthdr_entry_224,			/* PERI SLI224 */
	hll_inthdr_entry_225,			/* PERI SLI225 */
	hll_inthdr_entry_226,			/* PERI SLI226 */
	hll_inthdr_entry_227,			/* PERI SLI227 */
	hll_inthdr_entry_228,			/* PERI SLI228 */
	hll_inthdr_entry_229,			/* PERI SLI229 */
	hll_inthdr_entry_230,			/* PERI SLI230 */
	hll_inthdr_entry_231,			/* PERI SLI231 */
	hll_inthdr_entry_232,			/* PERI SLI232 */
	hll_inthdr_entry_233,			/* PERI SLI233 */
	hll_inthdr_entry_234,			/* PERI SLI234 */
	hll_inthdr_entry_235,			/* PERI SLI235 */
	hll_inthdr_entry_236,			/* PERI SLI236 */
	hll_inthdr_entry_237,			/* PERI SLI237 */
	hll_inthdr_entry_238,			/* PERI SLI238 */
	hll_inthdr_entry_239,			/* PERI SLI239 */
	hll_inthdr_entry_240,			/* PERI SLI240 */
	hll_inthdr_entry_241,			/* PERI SLI241 */
	hll_inthdr_entry_242,			/* PERI SLI242 */
	hll_inthdr_entry_243,			/* PERI SLI243 */
	hll_inthdr_entry_244,			/* PERI SLI244 */
	hll_inthdr_entry_245,			/* PERI SLI245 */
	hll_inthdr_entry_246,			/* PERI SLI246 */
	hll_inthdr_entry_247,			/* PERI SLI247 */
	hll_inthdr_entry_248,			/* PERI SLI248 */
	hll_inthdr_entry_249,			/* PERI SLI249 */
	hll_inthdr_entry_250,			/* PERI SLI250 */
	hll_inthdr_entry_251,			/* PERI SLI251 */
	hll_inthdr_entry_252,			/* PERI SLI252 */
	hll_inthdr_entry_253,			/* PERI SLI253 */
	hll_inthdr_entry_254,			/* PERI SLI254 */
	hll_inthdr_entry_255,			/* PERI SLI255 */
};

#endif /* CPU_RX74 */
