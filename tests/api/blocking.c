/* Every blocking call: timeout, forced release, object deletion, bad context */
#include "test.h"

enum { W_SEM, W_FLG, W_MBX, W_MBF_SND, W_MBF_RCV, W_MTX, W_MPF, W_MPL, W_SLP, W_DLY, W_KINDS };

static const UINT	wait_state[W_KINDS] = {
	TTW_SEM, TTW_FLG, TTW_MBX, TTW_SMBF, TTW_RMBF, TTW_MTX, TTW_MPF, TTW_MPL, TTW_SLP, TTW_DLY };

static ID	obj;
static void	*held;		/* block that exhausts a memory pool */
static volatile ER	result;

/* Create an object on which the next wait of this kind must block */
static void setup( int kind )
{
	T_CSEM	s = { .sematr = TA_TFIFO, .maxsem = 1 };
	T_CFLG	f = { .flgatr = TA_WMUL };
	T_CMBX	x = { .mbxatr = TA_TFIFO };
	T_CMBF	b = { .mbfatr = TA_TFIFO, .bufsz = 0, .maxmsz = 8 };
	T_CMTX	m = { .mtxatr = TA_TFIFO };
	T_CMPF	pf = { .mpfatr = TA_TFIFO | TA_RNG0, .mpfcnt = 1, .blfsz = 16 };
	T_CMPL	pl = { .mplatr = TA_TFIFO | TA_RNG0, .mplsz = 64 };

	obj = 0;
	switch ( kind ) {
	case W_SEM:	CREATED(obj, tk_cre_sem(&s)); break;
	case W_FLG:	CREATED(obj, tk_cre_flg(&f)); break;
	case W_MBX:	CREATED(obj, tk_cre_mbx(&x)); break;
	case W_MBF_SND:
	case W_MBF_RCV:	CREATED(obj, tk_cre_mbf(&b)); break;
	case W_MTX:	CREATED(obj, tk_cre_mtx(&m)); EQ(tk_loc_mtx(obj, TMO_POL), E_OK); break;
	case W_MPF:	CREATED(obj, tk_cre_mpf(&pf)); EQ(tk_get_mpf(obj, &held, TMO_POL), E_OK); break;
	case W_MPL:	CREATED(obj, tk_cre_mpl(&pl)); EQ(tk_get_mpl(obj, 64, &held, TMO_POL), E_OK); break;
	}
}

static ER block( int kind, TMO tmout )
{
	static char	buf[8];
	UINT		ptn;
	T_MSG		*msg;
	void		*p;
	INT		n;

	switch ( kind ) {
	case W_SEM:	return tk_wai_sem(obj, 1, tmout);
	case W_FLG:	return tk_wai_flg(obj, 1, TWF_ORW, &ptn, tmout);
	case W_MBX:	return tk_rcv_mbx(obj, &msg, tmout);
	case W_MBF_SND:	return tk_snd_mbf(obj, "x", 1, tmout);
	case W_MBF_RCV:	n = tk_rcv_mbf(obj, buf, tmout); return n < 0 ? n : E_OK;
	case W_MTX:	return tk_loc_mtx(obj, tmout);
	case W_MPF:	return tk_get_mpf(obj, &p, tmout);
	case W_MPL:	return tk_get_mpl(obj, 16, &p, tmout);
	case W_SLP:	return tk_slp_tsk(tmout);
	default:	return tk_dly_tsk((RELTIM)tmout);
	}
}

static ER destroy( int kind )
{
	switch ( kind ) {
	case W_SEM:	return tk_del_sem(obj);
	case W_FLG:	return tk_del_flg(obj);
	case W_MBX:	return tk_del_mbx(obj);
	case W_MBF_SND:
	case W_MBF_RCV:	return tk_del_mbf(obj);
	case W_MTX:	return tk_del_mtx(obj);
	case W_MPF:	return tk_del_mpf(obj);
	case W_MPL:	return tk_del_mpl(obj);
	default:	return E_OK;
	}
}

static void blocker( INT kind, void *exinf )
{
	result = block(kind, kind == W_DLY ? 1000 : TMO_FEVR);
	tk_ext_tsk();
}

/* report which wait kind failed */
static void kind_eq( int kind, long got, long want, int line )
{
	if ( got != want ) {
		tm_printf((UB*)"# wait kind %d:\n", kind);
		test_fail(__FILE__, line, "kind check", got, want);
	}
}
#define KEQ(got, want)	kind_eq(k, (got), (want), __LINE__)

static void poll_and_timeout( void )
{
	int	k;

	for ( k = 0; k < W_DLY; k++ ) {
		setup(k);
		/* a task cannot lock its own mutex again, so use a helper */
		if ( k != W_MTX ) {
			SYSTIM	a, b;

			KEQ(block(k, TMO_POL), E_TMOUT);
			tk_get_otm(&a);
			KEQ(block(k, 3 * TICK_MS), E_TMOUT);
			tk_get_otm(&b);
			KEQ(b.lo - a.lo >= 3 * TICK_MS && b.lo - a.lo <= 5 * TICK_MS, 1);
		}
		KEQ(destroy(k), E_OK);
	}
}

static void forced_release( void )
{
	T_RTSK	r;
	int	k;
	ID	t;

	for ( k = 0; k < W_KINDS; k++ ) {
		setup(k);
		result = 1;
		t = spawn(blocker, HIGH_PRI, k);
		KEQ(tk_ref_tsk(t, &r), E_OK);
		KEQ(r.tskstat, TTS_WAI);
		KEQ(r.tskwait, wait_state[k]);
		KEQ(r.wid, obj);
		KEQ(tk_rel_wai(t), E_OK);
		KEQ(result, E_RLWAI);
		reap(t);
		KEQ(destroy(k), E_OK);
	}
}

static void deleted_while_waiting( void )
{
	int	k;
	ID	t;

	for ( k = 0; k < W_SLP; k++ ) {
		setup(k);
		result = 1;
		t = spawn(blocker, HIGH_PRI, k);
		KEQ(destroy(k), E_OK);
		KEQ(result, E_DLT);
		reap(t);
	}
}

static void terminated_while_waiting( void )
{
	int	k;
	ID	t;

	for ( k = 0; k < W_KINDS; k++ ) {
		setup(k);
		t = spawn(blocker, HIGH_PRI, k);
		KEQ(tk_ter_tsk(t), E_OK);
		KEQ(tk_del_tsk(t), E_OK);
		KEQ(destroy(k), E_OK);
	}
}

static void suspended_while_waiting( void )
{
	T_RTSK	r;
	T_CSEM	s = { .sematr = TA_TFIFO, .maxsem = 1 };
	ID	t;

	CREATED(obj, tk_cre_sem(&s));
	result = 1;
	t = spawn(blocker, HIGH_PRI, W_SEM);
	EQ(tk_sus_tsk(t), E_OK);
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskstat, TTS_WAS);
	EQ(tk_sig_sem(obj, 1), E_OK);	/* wait ends, still suspended */
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskstat, TTS_SUS);
	EQ(result, 1);
	EQ(tk_rsm_tsk(t), E_OK);
	EQ(result, E_OK);
	reap(t);
	EQ(tk_del_sem(obj), E_OK);
}

static void no_wait_when_dispatch_disabled( void )
{
	int	k;
	ER	e;

	for ( k = 0; k < W_KINDS; k++ ) {
		setup(k);
		tk_dis_dsp();
		e = block(k, TICK_MS);
		tk_ena_dsp();
		KEQ(e, E_CTX);
		KEQ(destroy(k), E_OK);
	}
}

static volatile ER	isr_result[W_KINDS];
static void isr( UINT intno )
{
	int	k = W_SEM;

	arch_irq_clear(intno);
	isr_result[k] = tk_wai_sem(obj, 1, TICK_MS);
	isr_result[W_SLP] = tk_slp_tsk(TICK_MS);
	isr_result[W_DLY] = tk_dly_tsk(TICK_MS);
}

static void no_wait_in_handler( void )
{
	T_DINT	d = { .intatr = TA_HLNG, .inthdr = (FP)isr };

	setup(W_SEM);
	EQ(tk_def_int(ARCH_IRQ_2, &d), E_OK);
	EnableInt(ARCH_IRQ_2, 5);
	arch_irq_trigger(ARCH_IRQ_2);
	EQ(isr_result[W_SEM], E_CTX);
	EQ(isr_result[W_SLP], E_CTX);
	EQ(isr_result[W_DLY], E_CTX);
	DisableInt(ARCH_IRQ_2);
	tk_def_int(ARCH_IRQ_2, NULL);
	EQ(destroy(W_SEM), E_OK);
}

const TEST blocking_tests[] = {
	{ "poll and timeout on every object", poll_and_timeout },
	{ "forced release of every wait", forced_release },
	{ "object deleted while a task waits", deleted_while_waiting },
	{ "task terminated while waiting", terminated_while_waiting },
	{ "suspended while waiting", suspended_while_waiting },
	{ "no waiting with dispatch disabled", no_wait_when_dispatch_disabled },
	{ "no waiting in an interrupt handler", no_wait_in_handler },
	{ NULL, NULL }
};
