/* Invalid IDs and attributes, object limits, remaining system calls */
#include "test.h"
#include <config.h>

static void invalid_ids( void )
{
	union { T_RSEM s; T_RFLG f; T_RMBX x; T_RMBF b; T_RMTX m;
		T_RMPF pf; T_RMPL pl; T_RCYC c; T_RALM a; T_RTSK t; }	r;
#define IDS(call, max) do { ID id; \
		id = 0;		EQ(call, E_ID); \
		id = -5;	EQ(call, E_ID); \
		id = (max) + 1;	EQ(call, E_ID); \
		id = (max);	EQ(call, E_NOEXS); } while (0)

	IDS(tk_ref_sem(id, &r.s), CNF_MAX_SEMID);
	IDS(tk_ref_flg(id, &r.f), CNF_MAX_FLGID);
	IDS(tk_ref_mbx(id, &r.x), CNF_MAX_MBXID);
	IDS(tk_ref_mbf(id, &r.b), CNF_MAX_MBFID);
	IDS(tk_ref_mtx(id, &r.m), CNF_MAX_MTXID);
	IDS(tk_ref_mpf(id, &r.pf), CNF_MAX_MPFID);
	IDS(tk_ref_mpl(id, &r.pl), CNF_MAX_MPLID);
	IDS(tk_ref_cyc(id, &r.c), CNF_MAX_CYCID);
	IDS(tk_ref_alm(id, &r.a), CNF_MAX_ALMID);
	EQ(tk_ref_tsk(CNF_MAX_TSKID + 1, &r.t), E_ID);
	EQ(tk_ref_tsk(CNF_MAX_TSKID, &r.t), E_NOEXS);
}

static void reserved_attributes( void )
{
	T_CSEM	s = { .sematr = 0x80000000, .maxsem = 1 };
	T_CFLG	f = { .flgatr = 0x80000000 };
	T_CMBX	x = { .mbxatr = 0x80000000 };
	T_CMTX	m = { .mtxatr = 0x80000000 };
	T_CMBF	b = { .mbfatr = 0x80000000, .maxmsz = 8 };

	EQ(tk_cre_sem(&s), E_RSATR);
	EQ(tk_cre_flg(&f), E_RSATR);
	EQ(tk_cre_mbx(&x), E_RSATR);
	EQ(tk_cre_mtx(&m), E_RSATR);
	EQ(tk_cre_mbf(&b), E_RSATR);
}

static void bad_parameters( void )
{
	T_CSEM	s = { .isemcnt = 2, .maxsem = 1 };
	T_CSEM	z = { .maxsem = 0 };
	T_CMPF	pf = { .mpfatr = TA_RNG0, .mpfcnt = 0, .blfsz = 16 };
	T_CCYC	c = { .cycatr = TA_HLNG, .cychdr = (FP)bad_parameters, .cyctim = 0 };
	ID	id;

	EQ(tk_cre_sem(&s), E_PAR);
	EQ(tk_cre_sem(&z), E_PAR);
	EQ(tk_cre_mpf(&pf), E_PAR);
	EQ(tk_cre_cyc(&c), E_PAR);
	s.isemcnt = 0;
	CREATED(id, tk_cre_sem(&s));
	EQ(tk_sig_sem(id, 0), E_PAR);
	EQ(tk_wai_sem(id, 0, TMO_POL), E_PAR);
	EQ(tk_wai_sem(id, 1, -2), E_PAR);
	tk_del_sem(id);
	EQ(tk_chg_pri(TSK_SELF, 33), E_PAR);
	EQ(tk_dly_tsk(0x80000000u), E_PAR);
	EQ(tk_rot_rdq(33), E_PAR);
}

static void nop_hdr( void *exinf )	{ }

/* Create until the kernel refuses; returns how many were created */
static int fill( ID (*make)(void), ER (*del)(ID) )
{
	ID	ids[40];
	ID	id;
	int	n = 0, i;

	while ( n < 40 && (id = make()) > 0 ) ids[n++] = id;
	EQ(id, E_LIMIT);
	for ( i = 0; i < n; i++ ) EQ(del(ids[i]), E_OK);
	return n;
}

static ID mk_sem(void)	{ T_CSEM c = { .maxsem = 1 };	return tk_cre_sem(&c); }
static ID mk_flg(void)	{ T_CFLG c = { .flgatr = 0 };	return tk_cre_flg(&c); }
static ID mk_mbx(void)	{ T_CMBX c = { .mbxatr = 0 };	return tk_cre_mbx(&c); }
static ID mk_mtx(void)	{ T_CMTX c = { .mtxatr = 0 };	return tk_cre_mtx(&c); }
static ID mk_mbf(void)	{ T_CMBF c = { .maxmsz = 4 };	return tk_cre_mbf(&c); }
static ID mk_cyc(void)	{ T_CCYC c = { .cycatr = TA_HLNG, .cychdr = (FP)nop_hdr, .cyctim = 10 }; return tk_cre_cyc(&c); }
static ID mk_alm(void)	{ T_CALM c = { .almatr = TA_HLNG, .almhdr = (FP)nop_hdr }; return tk_cre_alm(&c); }

static void object_limits( void )
{
	EQ(fill(mk_sem, tk_del_sem), CNF_MAX_SEMID);
	/* the device manager holds one event flag for its lock */
	EQ(fill(mk_flg, tk_del_flg), CNF_MAX_FLGID - 1);
	EQ(fill(mk_mbx, tk_del_mbx), CNF_MAX_MBXID);
	EQ(fill(mk_mtx, tk_del_mtx), CNF_MAX_MTXID);
	EQ(fill(mk_mbf, tk_del_mbf), CNF_MAX_MBFID);
	EQ(fill(mk_cyc, tk_del_cyc), CNF_MAX_CYCID);
	EQ(fill(mk_alm, tk_del_alm), CNF_MAX_ALMID);
}

static void out_of_memory( void )
{
	T_CMPL	pl = { .mplatr = TA_RNG0, .mplsz = 0x10000000 };
	T_CMPF	pf = { .mpfatr = TA_RNG0, .mpfcnt = 0x100000, .blfsz = 256 };

	EQ(tk_cre_mpl(&pl), E_NOMEM);
	EQ(tk_cre_mpf(&pf), E_NOMEM);
}

static ID	mtx;
static void exd_body( INT stacd, void *exinf )
{
	tk_loc_mtx(mtx, TMO_FEVR);
	trace('x');
	tk_exd_tsk();
}

static void exit_and_delete( void )
{
	T_CMTX	c = { .mtxatr = TA_TFIFO };
	T_RTSK	r;
	ID	t;
	int	i;

	CREATED(mtx, tk_cre_mtx(&c));
	for ( i = 0; i < 40; i++ ) {		/* more than CNF_MAX_TSKID */
		t = spawn(exd_body, HIGH_PRI, 0);
		EQ(tk_ref_tsk(t, &r), E_NOEXS);
	}
	EQ(tk_loc_mtx(mtx, TMO_POL), E_OK);	/* released on exit */
	tk_unl_mtx(mtx);
	tk_del_mtx(mtx);
}

static void utc_time( void )
{
	SYSTIM	set = { .hi = 2, .lo = 500 }, get = { 0 };

	EQ(tk_set_utc(&set), E_OK);
	EQ(tk_get_utc(&get), E_OK);
	EQ(get.hi, 2);
	CHECK(get.lo >= 500 && get.lo <= 500 + TICK_MS);
}

static void time_rollover( void )
{
	SYSTIM	set = { .hi = 0, .lo = 0xFFFFFFF0u }, get;

	EQ(tk_set_tim(&set), E_OK);
	EQ(tk_dly_tsk(5 * TICK_MS), E_OK);
	tk_get_tim(&get);
	EQ(get.hi, 1);			/* carried into the high word */
	CHECK(get.lo >= 0x22 && get.lo <= 0x22 + 2 * TICK_MS);
}

static volatile int	ticks;
static void tick_hdr( void *exinf )	{ ticks++; }

static void cyclic_attributes( void )
{
	T_CCYC	c = { .cycatr = TA_HLNG | TA_STA | TA_PHS, .cychdr = (FP)tick_hdr,
		      .cyctim = 10 * TICK_MS, .cycphs = 3 * TICK_MS };
	T_RCYC	r;
	ID	id;

	ticks = 0;
	CREATED(id, tk_cre_cyc(&c));
	EQ(tk_ref_cyc(id, &r), E_OK);	EQ(r.cycstat, TCYC_STA);
	CHECK(r.lfttim <= 4 * TICK_MS);
	tk_dly_tsk(5 * TICK_MS);	EQ(ticks, 1);	/* first at the phase */
	tk_dly_tsk(10 * TICK_MS);	EQ(ticks, 2);	/* then each period */
	tk_del_cyc(id);
}

static void alarm_restart( void )
{
	T_CALM	c = { .almatr = TA_HLNG, .almhdr = (FP)tick_hdr };
	T_RALM	r;
	ID	id;

	ticks = 0;
	CREATED(id, tk_cre_alm(&c));
	tk_sta_alm(id, 3 * TICK_MS);
	tk_sta_alm(id, 10 * TICK_MS);		/* replaces the first time */
	EQ(tk_ref_alm(id, &r), E_OK);	CHECK(r.lfttim >= 9 * TICK_MS);
	tk_dly_tsk(6 * TICK_MS);	EQ(ticks, 0);
	tk_dly_tsk(8 * TICK_MS);	EQ(ticks, 1);
	tk_del_alm(id);
}

static volatile int	asm_hits;
static void asm_hdr( void )
{
	arch_irq_clear(ARCH_IRQ_3);
	asm_hits++;
	tk_ret_int();
}

static void assembly_level_handler( void )
{
	T_DINT	d = { .intatr = TA_ASM, .inthdr = (FP)asm_hdr };

	EQ(tk_def_int(ARCH_IRQ_3, &d), E_OK);
	EnableInt(ARCH_IRQ_3, 5);
	arch_irq_trigger(ARCH_IRQ_3);
	EQ(asm_hits, 1);
	DisableInt(ARCH_IRQ_3);
	EQ(tk_def_int(ARCH_IRQ_3, NULL), E_OK);
}

static volatile UW	got_r0;
static void reg_body( INT stacd, void *exinf )	{ got_r0 = stacd; tk_ext_tsk(); }

static void task_registers( void )
{
	T_REGS	regs;
	T_EIT	eit;
	T_CREGS	cregs;
	ID	t = spawn(reg_body, LOW_PRI, 1234);

	EQ(tk_get_reg(t, &regs, &eit, &cregs), E_OK);
	EQ(regs.r[0], 1234);
	EQ((UW)eit.pc, (UW)reg_body & ~1u);
	regs.r[0] = 5678;
	EQ(tk_set_reg(t, &regs, NULL, NULL), E_OK);
	EQ(tk_get_reg(tk_get_tid(), &regs, &eit, &cregs), E_OBJ);
	tk_dly_tsk(TICK_MS);
	EQ(got_r0, 5678);
	reap(t);
}

const TEST error_tests[] = {
	{ "invalid and unused IDs", invalid_ids },
	{ "reserved attributes", reserved_attributes },
	{ "bad parameters", bad_parameters },
	{ "object count limits", object_limits },
	{ "out of memory", out_of_memory },
	{ "exit and delete", exit_and_delete },
	{ "UTC time", utc_time },
	{ "time carries past 32 bits", time_rollover },
	{ "cyclic start and phase", cyclic_attributes },
	{ "alarm restart", alarm_restart },
	{ "assembly level interrupt handler", assembly_level_handler },
	{ "task registers", task_registers },
	{ NULL, NULL }
};
