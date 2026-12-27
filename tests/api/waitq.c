/* Priority changes of waiting tasks, and direct hand-off between tasks */
#include "core.h"

static ID		obj;
static volatile ER	got;
static char		rbuf[16];
static void		*block;
static T_MSG		*rmsg;

static void w_flg( INT s, void *e ) { UINT p; got = tk_wai_flg(obj, 1, TWF_ANDW, &p, TMO_FEVR); tk_ext_tsk(); }
static void w_mbx( INT s, void *e ) { got = tk_rcv_mbx(obj, &rmsg, TMO_FEVR); tk_ext_tsk(); }
static void w_mpf( INT s, void *e ) { got = tk_get_mpf(obj, &block, TMO_FEVR); tk_ext_tsk(); }
static void w_mpl( INT s, void *e ) { got = tk_get_mpl(obj, 64, &block, TMO_FEVR); tk_ext_tsk(); }
static void w_smbf( INT s, void *e ) { got = tk_snd_mbf(obj, "hello", 5, TMO_FEVR); tk_ext_tsk(); }
static void w_sem( INT s, void *e ) { got = tk_wai_sem(obj, s, TMO_FEVR); trace('a' + s); tk_ext_tsk(); }

static ID start_waiter( void (*fn)(INT, void*), INT stacd )
{
	got = 1;
	return spawn(fn, HIGH_PRI, stacd);
}

static void flag_and_mailbox( void )
{
	T_CFLG	cf = { .flgatr = TA_TPRI | TA_WMUL };
	T_CMBX	cx = { .mbxatr = TA_TPRI | TA_MPRI };
	T_MSG_PRI m = { .msgpri = 0 };
	UINT	p;
	ID	t;

	CREATED(obj, tk_cre_flg(&cf));
	t = start_waiter(w_flg, 0);
	EQ(tk_chg_pri(t, HIGH_PRI + 1), E_OK);
	EQ(tk_set_flg(obj, 1), E_OK);		EQ(got, E_OK);
	/* condition already true: TWF_CLR clears the whole pattern */
	EQ(tk_set_flg(obj, 3), E_OK);
	EQ(tk_wai_flg(obj, 1, TWF_ANDW | TWF_CLR, &p, TMO_POL), E_OK);
	EQ(tk_wai_flg(obj, 2, TWF_ANDW, &p, TMO_POL), E_TMOUT);
	reap(t);	tk_del_flg(obj);

	CREATED(obj, tk_cre_mbx(&cx));
	EQ(tk_snd_mbx(obj, (T_MSG*)&m), E_PAR);	/* message priority must be > 0 */
	m.msgpri = 2;
	t = start_waiter(w_mbx, 0);
	EQ(tk_chg_pri(t, HIGH_PRI + 1), E_OK);
	EQ(tk_snd_mbx(obj, (T_MSG*)&m), E_OK);
	EQ(got, E_OK);		CHECK(rmsg == (T_MSG*)&m);
	reap(t);	tk_del_mbx(obj);
}

static void memory_pools( void )
{
	T_CMPF	cf = { .mpfatr = TA_TPRI | TA_RNG0, .mpfcnt = 1, .blfsz = 16 };
	T_CMPL	cl = { .mplatr = TA_TPRI | TA_RNG0, .mplsz = 128 };
	T_RMPF	rf;
	void	*held;
	ID	t;

	CREATED(obj, tk_cre_mpf(&cf));
	EQ(tk_get_mpf(obj, &held, TMO_POL), E_OK);
	t = start_waiter(w_mpf, 0);
	EQ(tk_chg_pri(t, HIGH_PRI + 1), E_OK);
	EQ(tk_rel_mpf(obj, held), E_OK);	EQ(got, E_OK);
	/* a released block is reused from the free list */
	EQ(tk_rel_mpf(obj, block), E_OK);
	EQ(tk_get_mpf(obj, &held, TMO_POL), E_OK);	CHECK(held == block);
	EQ(tk_rel_mpf(obj, held), E_OK);
	EQ(tk_ref_mpf(obj, &rf), E_OK);		EQ(rf.frbcnt, 1);
	reap(t);	tk_del_mpf(obj);

	CREATED(obj, tk_cre_mpl(&cl));
	EQ(tk_get_mpl(obj, 80, &held, TMO_POL), E_OK);
	t = start_waiter(w_mpl, 0);
	EQ(tk_chg_pri(t, HIGH_PRI + 1), E_OK);
	EQ(tk_rel_mpl(obj, held), E_OK);	EQ(got, E_OK);
	reap(t);	tk_del_mpl(obj);
}

static void message_buffer( void )
{
	T_CMBF	cb = { .mbfatr = TA_TPRI, .bufsz = 0, .maxmsz = 8 };
	T_RMBF	rb;
	TD_RMBF	tb;
	ID	t;

	CREATED(obj, tk_cre_mbf(&cb));		/* unbuffered */
	t = start_waiter(w_smbf, 0);
	EQ(tk_chg_pri(t, HIGH_PRI + 1), E_OK);
	EQ(tk_ref_mbf(obj, &rb), E_OK);		EQ(rb.msgsz, 5);	EQ(rb.stsk, t);
	EQ(td_ref_mbf(obj, &tb), E_OK);		EQ(tb.msgsz, 5);
	EQ(tk_rcv_mbf(obj, rbuf, TMO_POL), 5);	EQ(got, E_OK);	EQ(rbuf[0], 'h');
	reap(t);	tk_del_mbf(obj);
}

static void ring_buffer_wraps( void )
{
	T_CMBF	cb = { .bufsz = 32, .maxmsz = 16 };
	TD_RMBF	tb;
	char	out[16];
	int	i, j, n;

	CREATED(obj, tk_cre_mbf(&cb));
	for ( i = 0; i < 40; i++ ) {	/* every alignment of data and header */
		n = 5 + (i % 9);
		for ( j = 0; j < n; j++ ) rbuf[j] = (char)(i + j);
		EQ(tk_snd_mbf(obj, rbuf, n, TMO_POL), E_OK);
		EQ(td_ref_mbf(obj, &tb), E_OK);		EQ(tb.msgsz, n);
		EQ(tk_rcv_mbf(obj, out, TMO_POL), n);
		for ( j = 0; j < n; j++ ) EQ(out[j], (char)(i + j));
	}
	tk_del_mbf(obj);
}

/* Changing a waiter's priority can put a satisfiable request at the head */
static void semaphore_reorder( void )
{
	T_CSEM	cs = { .sematr = TA_TPRI | TA_FIRST, .maxsem = 8 };
	T_CSEM	cc = { .sematr = TA_TPRI | TA_CNT, .maxsem = 8 };
	ID	big, small;

	CREATED(obj, tk_cre_sem(&cs));
	big = spawn(w_sem, HIGH_PRI, 2);
	small = spawn(w_sem, HIGH_PRI + 1, 1);
	EQ(tk_sig_sem(obj, 1), E_OK);		/* not enough for the first */
	TRACE_IS("");
	EQ(tk_chg_pri(small, HIGH_PRI - 1), E_OK);
	TRACE_IS("b");
	EQ(tk_del_sem(obj), E_OK);
	reap(big);	reap(small);

	trace_reset();
	CREATED(obj, tk_cre_sem(&cc));
	big = spawn(w_sem, HIGH_PRI, 2);
	EQ(tk_chg_pri(big, HIGH_PRI + 1), E_OK);
	TRACE_IS("");
	EQ(tk_del_sem(obj), E_OK);
	reap(big);
}

const TEST waitq_tests[] = {
	{ "priority change while waiting on flag and mailbox", flag_and_mailbox },
	{ "priority change while waiting on memory pools", memory_pools },
	{ "priority change and hand-off on a message buffer", message_buffer },
	{ "message buffer contents survive wrapping", ring_buffer_wraps },
	{ "semaphore waiters reordered by priority", semaphore_reorder },
	{ NULL, NULL }
};
