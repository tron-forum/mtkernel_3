/* Debugger support (td_) calls: object lists, references and wait queues */
#include "test.h"
#include <tk/dbgspt.h>
#include <config.h>

static ID	obj;

enum { Q_SEM, Q_FLG, Q_MBX, Q_MTX, Q_SMBF, Q_RMBF, Q_MPF, Q_MPL, Q_KINDS };
static void	*held;

static void waiter( INT kind, void *exinf )
{
	UINT	p;
	T_MSG	*m;
	void	*b;
	char	buf[8];

	switch ( kind ) {
	case Q_SEM:	tk_wai_sem(obj, 1, TMO_FEVR); break;
	case Q_FLG:	tk_wai_flg(obj, 1, TWF_ORW, &p, TMO_FEVR); break;
	case Q_MBX:	tk_rcv_mbx(obj, &m, TMO_FEVR); break;
	case Q_MTX:	tk_loc_mtx(obj, TMO_FEVR); break;
	case Q_SMBF:	tk_snd_mbf(obj, "x", 1, TMO_FEVR); break;
	case Q_RMBF:	tk_rcv_mbf(obj, buf, TMO_FEVR); break;
	case Q_MPF:	tk_get_mpf(obj, &b, TMO_FEVR); break;
	default:	tk_get_mpl(obj, 16, &b, TMO_FEVR); break;
	}
	tk_ext_tsk();
}

static void create( int kind )
{
	T_CSEM	s = { .maxsem = 1 };
	T_CFLG	f = { .flgatr = TA_WMUL };
	T_CMBX	x = { .mbxatr = 0 };
	T_CMTX	m = { .mtxatr = 0 };
	T_CMBF	b = { .maxmsz = 8 };
	T_CMPF	pf = { .mpfatr = TA_RNG0, .mpfcnt = 1, .blfsz = 16 };
	T_CMPL	pl = { .mplatr = TA_RNG0, .mplsz = 64 };

	switch ( kind ) {
	case Q_SEM:	CREATED(obj, tk_cre_sem(&s)); break;
	case Q_FLG:	CREATED(obj, tk_cre_flg(&f)); break;
	case Q_MBX:	CREATED(obj, tk_cre_mbx(&x)); break;
	case Q_MTX:	CREATED(obj, tk_cre_mtx(&m)); tk_loc_mtx(obj, TMO_POL); break;
	case Q_SMBF:
	case Q_RMBF:	CREATED(obj, tk_cre_mbf(&b)); break;
	case Q_MPF:	CREATED(obj, tk_cre_mpf(&pf)); tk_get_mpf(obj, &held, TMO_POL); break;
	default:	CREATED(obj, tk_cre_mpl(&pl)); tk_get_mpl(obj, 64, &held, TMO_POL); break;
	}
}

static INT queue( int kind, ID list[], INT n )
{
	switch ( kind ) {
	case Q_SEM:	return td_sem_que(obj, list, n);
	case Q_FLG:	return td_flg_que(obj, list, n);
	case Q_MBX:	return td_mbx_que(obj, list, n);
	case Q_MTX:	return td_mtx_que(obj, list, n);
	case Q_SMBF:	return td_smbf_que(obj, list, n);
	case Q_RMBF:	return td_rmbf_que(obj, list, n);
	case Q_MPF:	return td_mpf_que(obj, list, n);
	default:	return td_mpl_que(obj, list, n);
	}
}

/* The ID appears in the debugger's object list */
static int listed( int kind, ID id )
{
	ID	l[40];
	INT	n, i;

	switch ( kind ) {
	case Q_SEM:	n = td_lst_sem(l, 40); break;
	case Q_FLG:	n = td_lst_flg(l, 40); break;
	case Q_MBX:	n = td_lst_mbx(l, 40); break;
	case Q_MTX:	n = td_lst_mtx(l, 40); break;
	case Q_SMBF:
	case Q_RMBF:	n = td_lst_mbf(l, 40); break;
	case Q_MPF:	n = td_lst_mpf(l, 40); break;
	default:	n = td_lst_mpl(l, 40); break;
	}
	for ( i = 0; i < n && i < 40; i++ ) if ( l[i] == id ) return 1;
	return 0;
}

/* td_ref_* reports the first waiting task */
static ID first_waiter( int kind )
{
	union { TD_RSEM s; TD_RFLG f; TD_RMBX x; TD_RMTX m; TD_RMBF b; TD_RMPF pf; TD_RMPL pl; } r;
	ER	e;
	ID	w;

	switch ( kind ) {
	case Q_SEM:	e = td_ref_sem(obj, &r.s);	w = r.s.wtsk; break;
	case Q_FLG:	e = td_ref_flg(obj, &r.f);	w = r.f.wtsk; break;
	case Q_MBX:	e = td_ref_mbx(obj, &r.x);	w = r.x.wtsk; break;
	case Q_MTX:	e = td_ref_mtx(obj, &r.m);	w = r.m.wtsk; break;
	case Q_SMBF:	e = td_ref_mbf(obj, &r.b);	w = r.b.stsk; break;
	case Q_RMBF:	e = td_ref_mbf(obj, &r.b);	w = r.b.wtsk; break;
	case Q_MPF:	e = td_ref_mpf(obj, &r.pf);	w = r.pf.wtsk; break;
	default:	e = td_ref_mpl(obj, &r.pl);	w = r.pl.wtsk; break;
	}
	EQ(e, E_OK);
	return w;
}

static ER destroy( int kind )
{
	switch ( kind ) {
	case Q_SEM:	return tk_del_sem(obj);
	case Q_FLG:	return tk_del_flg(obj);
	case Q_MBX:	return tk_del_mbx(obj);
	case Q_MTX:	return tk_del_mtx(obj);
	case Q_SMBF:
	case Q_RMBF:	return tk_del_mbf(obj);
	case Q_MPF:	return tk_del_mpf(obj);
	default:	return tk_del_mpl(obj);
	}
}

static void lists_references_queues( void )
{
	ID	l[4], a, b;
	int	k;

	for ( k = 0; k < Q_KINDS; k++ ) {
		int	before = 0;

		create(k);
		CHECK(listed(k, obj));
		EQ(queue(k, l, 4), 0);
		a = spawn(waiter, HIGH_PRI, k);
		b = spawn(waiter, HIGH_PRI, k);
		l[0] = l[1] = 0;
		EQ(queue(k, l, 4), 2);		EQ(l[0], a);	EQ(l[1], b);
		l[1] = 0;
		EQ(queue(k, l, 1), 2);		EQ(l[1], 0);	/* truncated */
		EQ(first_waiter(k), a);
		EQ(destroy(k), E_OK);
		EQ(listed(k, obj), before);
		EQ(queue(k, l, 4), E_NOEXS);
		reap(a);	reap(b);
	}
}

static void nop( void *exinf )	{ }

static void handlers( void )
{
	T_CCYC	c = { .cycatr = TA_HLNG, .cychdr = (FP)nop, .cyctim = 100 };
	T_CALM	a = { .almatr = TA_HLNG, .almhdr = (FP)nop };
	TD_RCYC	rc;
	TD_RALM	ra;
	ID	cyc, alm, l[16];

	CREATED(cyc, tk_cre_cyc(&c));
	CREATED(alm, tk_cre_alm(&a));
	EQ(td_lst_cyc(l, 16), 1);	EQ(l[0], cyc);
	EQ(td_lst_alm(l, 16), 1);	EQ(l[0], alm);
	EQ(td_ref_cyc(cyc, &rc), E_OK);	EQ(rc.cycstat, TCYC_STP);
	tk_sta_alm(alm, 100);
	EQ(td_ref_alm(alm, &ra), E_OK);	EQ(ra.almstat, TALM_STA);	CHECK(ra.lfttim > 0);
	tk_del_cyc(cyc);	tk_del_alm(alm);
	EQ(td_ref_cyc(cyc, &rc), E_NOEXS);
	EQ(td_ref_alm(alm, &ra), E_NOEXS);
}

static void sleeper( INT stacd, void *exinf )	{ tk_slp_tsk(TMO_FEVR); tk_ext_tsk(); }

static void tasks( void )
{
	TD_RTSK	r;
	TD_ITSK	it;
	TD_RSYS	sys;
	T_REGS	regs;
	T_EIT	eit;
	T_CREGS	cregs;
	ID	l[40], t;
	INT	before = td_lst_tsk(l, 40);

	t = spawn(sleeper, LOW_PRI, 42);
	EQ(td_lst_tsk(l, 40), before + 1);
	EQ(td_rdy_que(LOW_PRI, l, 40), 1);	EQ(l[0], t);
	EQ(td_ref_tsk(t, &r), E_OK);		EQ(r.tskstat, TTS_RDY);	EQ(r.tskpri, LOW_PRI);
	EQ(td_ref_tsk(TSK_SELF, &r), E_OK);	EQ(r.tskstat, TTS_RUN);
	EQ(td_get_reg(t, &regs, &eit, &cregs), E_OK);	EQ(regs.r[0], 42);
	regs.r[2] = 99;
	EQ(td_set_reg(t, &regs, &eit, NULL), E_OK);
	regs.r[2] = 0;
	td_get_reg(t, &regs, &eit, &cregs);	EQ(regs.r[2], 99);
	EQ(td_inf_tsk(t, &it, TRUE), E_OK);
	EQ(td_ref_sys(&sys), E_OK);		EQ(sys.runtskid, tk_get_tid());
	reap(t);
	EQ(td_ref_tsk(t, &r), E_NOEXS);
}

static void times( void )
{
	SYSTIM	a, b;
	UW	ofs;

	EQ(td_get_tim(&a, &ofs), E_OK);		CHECK(ofs < 2u * TICK_MS * 1000000u);
	tk_get_tim(&b);				CHECK(b.lo - a.lo <= TICK_MS);
	EQ(td_get_utc(&a, &ofs), E_OK);
	tk_get_utc(&b);				CHECK(b.lo - a.lo <= TICK_MS);
	EQ(td_get_otm(&a, &ofs), E_OK);
	tk_get_otm(&b);				CHECK(b.lo - a.lo <= TICK_MS);
}

#if USE_LEGACY_API
static void rendezvous_objects( void )
{
	T_CPOR	c = { .maxcmsz = 8, .maxrmsz = 8 };
	TD_RPOR	r;
	ID	l[8], por;

	CREATED(por, tk_cre_por(&c));
	EQ(td_lst_por(l, 8), 1);		EQ(l[0], por);
	EQ(td_ref_por(por, &r), E_OK);		EQ(r.maxcmsz, 8);
	EQ(td_cal_que(por, l, 8), 0);
	EQ(td_acp_que(por, l, 8), 0);
	tk_del_por(por);
	EQ(td_ref_por(por, &r), E_NOEXS);
}
#endif

const TEST debug_tests[] = {
	{ "debugger object lists, references and queues", lists_references_queues },
	{ "debugger handler information", handlers },
	{ "debugger task information", tasks },
	{ "debugger time calls", times },
#if USE_LEGACY_API
	{ "debugger rendezvous information", rendezvous_objects },
#endif
	{ NULL, NULL }
};
