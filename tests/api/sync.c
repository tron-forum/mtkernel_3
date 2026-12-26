/* Semaphore, event flag, mailbox, mutex, message buffer */
#include "test.h"

static ID	obj;		/* object shared with helper tasks */
static volatile ER	result;

/* ---- semaphore ---- */
static void sem_taker( INT stacd, void *exinf )
{
	result = tk_wai_sem(obj, 1, TMO_FEVR);
	if ( result == E_OK ) trace((char)stacd);
	tk_ext_tsk();
}

static void sem_counts( void )
{
	T_CSEM	c = { .sematr = TA_TFIFO, .isemcnt = 2, .maxsem = 3 };
	T_RSEM	r;

	CREATED(obj, tk_cre_sem(&c));
	EQ(tk_wai_sem(obj, 2, TMO_POL), E_OK);
	EQ(tk_wai_sem(obj, 1, TMO_POL), E_TMOUT);
	EQ(tk_wai_sem(obj, 1, 2 * TICK_MS), E_TMOUT);
	EQ(tk_sig_sem(obj, 3), E_OK);
	EQ(tk_sig_sem(obj, 1), E_QOVR);
	EQ(tk_wai_sem(obj, 4, TMO_POL), E_PAR);
	EQ(tk_ref_sem(obj, &r), E_OK);	EQ(r.semcnt, 3);	EQ(r.wtsk, 0);
	EQ(tk_del_sem(obj), E_OK);
	EQ(tk_sig_sem(obj, 1), E_NOEXS);
}

static void sem_wait_order( void )
{
	ATR	atr[2] = { TA_TFIFO, TA_TPRI };
	const char *want[2] = { "12", "21" };
	int	i;

	for ( i = 0; i < 2; i++ ) {
		T_CSEM	c = { .sematr = atr[i], .isemcnt = 0, .maxsem = 3 };
		ID	a, b;

		trace_reset();
		CREATED(obj, tk_cre_sem(&c));
		a = spawn(sem_taker, HIGH_PRI + 1, '1');	/* queues first */
		b = spawn(sem_taker, HIGH_PRI, '2');		/* higher priority */
		tk_sig_sem(obj, 1);
		tk_sig_sem(obj, 1);
		TRACE_IS(want[i]);
		reap(a);	reap(b);
		EQ(tk_del_sem(obj), E_OK);
	}
}

static void sem_delete_wakes( void )
{
	T_CSEM	c = { .sematr = TA_TFIFO, .isemcnt = 0, .maxsem = 1 };
	ID	a;

	CREATED(obj, tk_cre_sem(&c));
	a = spawn(sem_taker, HIGH_PRI, '1');
	EQ(tk_del_sem(obj), E_OK);
	EQ(result, E_DLT);
	reap(a);
}

/* ---- event flag ---- */
static volatile UINT	seen;
static void flg_waiter( INT mode, void *exinf )
{
	UINT	p = 0;

	result = tk_wai_flg(obj, 0x3, (UINT)mode, &p, TMO_FEVR);
	seen = p;
	trace('f');
	tk_ext_tsk();
}

static void flag_and_or( void )
{
	T_CFLG	c = { .flgatr = TA_TFIFO | TA_WMUL, .iflgptn = 0 };
	T_RFLG	r;
	ID	a;

	CREATED(obj, tk_cre_flg(&c));
	a = spawn(flg_waiter, HIGH_PRI, TWF_ANDW);
	tk_set_flg(obj, 0x1);	TRACE_IS("");
	tk_set_flg(obj, 0x2);	TRACE_IS("f");
	EQ(seen, 0x3);
	reap(a);

	EQ(tk_clr_flg(obj, 0), E_OK);		/* clear mask 0: all bits off */
	a = spawn(flg_waiter, HIGH_PRI, TWF_ORW | TWF_CLR);
	tk_set_flg(obj, 0x6);	TRACE_IS("ff");
	EQ(seen, 0x6);				/* pattern before clearing */
	EQ(tk_ref_flg(obj, &r), E_OK);	EQ(r.flgptn, 0);
	reap(a);

	tk_set_flg(obj, 0x7);
	a = spawn(flg_waiter, HIGH_PRI, TWF_ORW | TWF_BITCLR);
	EQ(tk_ref_flg(obj, &r), E_OK);	EQ(r.flgptn, 0x4);	/* only waited bits cleared */
	reap(a);
	EQ(tk_del_flg(obj), E_OK);
}

static void flag_single_waiter( void )
{
	T_CFLG	c = { .flgatr = TA_TFIFO | TA_WSGL, .iflgptn = 0 };
	UINT	p;
	ID	a;

	CREATED(obj, tk_cre_flg(&c));
	a = spawn(flg_waiter, HIGH_PRI, TWF_ANDW);
	EQ(tk_wai_flg(obj, 1, TWF_ORW, &p, TMO_POL), E_OBJ);
	EQ(tk_wai_flg(obj, 0, TWF_ORW, &p, TMO_POL), E_PAR);
	EQ(tk_del_flg(obj), E_OK);
	EQ(result, E_DLT);
	reap(a);
}

/* ---- mailbox ---- */
typedef struct { T_MSG_PRI head; char c; } MSG;

static void mbx_order( void )
{
	static MSG	m[3];
	const PRI	pri[3] = { 3, 1, 2 };
	const ATR	atr[2] = { TA_MFIFO, TA_MPRI };
	const char	*want[2] = { "012", "120" };
	T_MSG		*p;
	int		i, k;

	for ( k = 0; k < 2; k++ ) {
		T_CMBX	c = { .mbxatr = TA_TFIFO | atr[k] };

		trace_reset();
		CREATED(obj, tk_cre_mbx(&c));
		for ( i = 0; i < 3; i++ ) {
			m[i].head.msgpri = pri[i];
			m[i].c = '0' + i;
			EQ(tk_snd_mbx(obj, (T_MSG*)&m[i]), E_OK);
		}
		for ( i = 0; i < 3; i++ ) {
			EQ(tk_rcv_mbx(obj, &p, TMO_POL), E_OK);
			trace(((MSG*)p)->c);
		}
		EQ(tk_rcv_mbx(obj, &p, TMO_POL), E_TMOUT);
		TRACE_IS(want[k]);
		EQ(tk_del_mbx(obj), E_OK);
	}
}

/* ---- mutex ---- */
static void mtx_taker( INT stacd, void *exinf )
{
	result = tk_loc_mtx(obj, TMO_FEVR);
	trace('t');
	if ( result == E_OK ) tk_unl_mtx(obj);
	tk_ext_tsk();
}

static void mtx_owner_exits( INT stacd, void *exinf )
{
	tk_loc_mtx(obj, TMO_FEVR);
	tk_ext_tsk();
}

static PRI my_pri( void )
{
	T_RTSK	r = { 0 };

	tk_ref_tsk(TSK_SELF, &r);
	return r.tskpri;
}

static void mutex_ownership( void )
{
	T_CMTX	c = { .mtxatr = TA_TFIFO };
	T_RMTX	r;
	ID	a;

	CREATED(obj, tk_cre_mtx(&c));
	EQ(tk_loc_mtx(obj, TMO_FEVR), E_OK);
	EQ(tk_loc_mtx(obj, TMO_FEVR), E_ILUSE);		/* not recursive */
	EQ(tk_ref_mtx(obj, &r), E_OK);	EQ(r.htsk, tk_get_tid());
	EQ(tk_unl_mtx(obj), E_OK);
	EQ(tk_unl_mtx(obj), E_ILUSE);

	a = spawn(mtx_owner_exits, HIGH_PRI, 0);	/* released on task exit */
	EQ(tk_loc_mtx(obj, TMO_POL), E_OK);
	EQ(tk_unl_mtx(obj), E_OK);
	reap(a);
	EQ(tk_del_mtx(obj), E_OK);
}

static void mutex_inheritance( void )
{
	T_CMTX	c = { .mtxatr = TA_INHERIT };
	ID	a;

	CREATED(obj, tk_cre_mtx(&c));
	EQ(tk_loc_mtx(obj, TMO_FEVR), E_OK);
	a = spawn(mtx_taker, HIGH_PRI, 0);
	EQ(my_pri(), HIGH_PRI);			/* raised while it waits */
	EQ(tk_unl_mtx(obj), E_OK);
	EQ(my_pri(), TEST_PRI);
	TRACE_IS("t");
	reap(a);
	EQ(tk_del_mtx(obj), E_OK);
}

static void mutex_ceiling( void )
{
	T_CMTX	c = { .mtxatr = TA_CEILING, .ceilpri = HIGH_PRI };

	CREATED(obj, tk_cre_mtx(&c));
	EQ(tk_loc_mtx(obj, TMO_FEVR), E_OK);
	EQ(my_pri(), HIGH_PRI);
	EQ(tk_unl_mtx(obj), E_OK);
	EQ(my_pri(), TEST_PRI);
	EQ(tk_del_mtx(obj), E_OK);
}

/* ---- message buffer ---- */
static void mbf_receiver( INT stacd, void *exinf )
{
	char	buf[8];

	if ( tk_rcv_mbf(obj, buf, TMO_FEVR) == 1 ) trace(buf[0]);
	tk_ext_tsk();
}

static void msgbuf_copy( void )
{
	T_CMBF	c = { .mbfatr = TA_TFIFO, .bufsz = 64, .maxmsz = 8 };
	char	buf[8] = "hello";
	char	got[8] = { 0 };

	CREATED(obj, tk_cre_mbf(&c));
	EQ(tk_snd_mbf(obj, buf, 6, TMO_POL), E_OK);
	buf[0] = 'j';				/* message was copied */
	EQ(tk_rcv_mbf(obj, got, TMO_POL), 6);
	EQ(got[0], 'h');	EQ(got[4], 'o');	EQ(got[5], 0);
	EQ(tk_snd_mbf(obj, buf, 9, TMO_POL), E_PAR);
	EQ(tk_snd_mbf(obj, buf, 0, TMO_POL), E_PAR);
	while ( tk_snd_mbf(obj, buf, 8, TMO_POL) == E_OK );
	EQ(tk_snd_mbf(obj, buf, 8, TMO_POL), E_TMOUT);	/* full */
	EQ(tk_del_mbf(obj), E_OK);
}

static void msgbuf_zero_size( void )
{
	T_CMBF	c = { .mbfatr = TA_TFIFO, .bufsz = 0, .maxmsz = 8 };
	ID	a;

	CREATED(obj, tk_cre_mbf(&c));
	EQ(tk_snd_mbf(obj, "x", 1, TMO_POL), E_TMOUT);	/* no receiver */
	a = spawn(mbf_receiver, HIGH_PRI, 0);
	EQ(tk_snd_mbf(obj, "y", 1, TMO_POL), E_OK);	/* direct hand-off */
	TRACE_IS("y");
	reap(a);
	EQ(tk_del_mbf(obj), E_OK);
}

const TEST sync_tests[] = {
	{ "semaphore counts and limits", sem_counts },
	{ "semaphore wait order", sem_wait_order },
	{ "semaphore delete wakes waiter", sem_delete_wakes },
	{ "event flag AND, OR, clear modes", flag_and_or },
	{ "event flag single waiter", flag_single_waiter },
	{ "mailbox message order", mbx_order },
	{ "mutex ownership", mutex_ownership },
	{ "mutex priority inheritance", mutex_inheritance },
	{ "mutex priority ceiling", mutex_ceiling },
	{ "message buffer copy and limits", msgbuf_copy },
	{ "message buffer of size zero", msgbuf_zero_size },
	{ NULL, NULL }
};
