/* Wait queue ordering, several waiters, priority changes while queued */
#include "test.h"

static ID	obj;

static void take_sem( INT arg, void *exinf )	/* high byte: count, low: tag */
{
	if ( tk_wai_sem(obj, arg >> 8, TMO_FEVR) == E_OK ) trace((char)arg);
	tk_ext_tsk();
}
#define SEMARG(cnt, tag)	(((cnt) << 8) | (tag))

static void big_request_first( void )
{
	T_CSEM	c = { .sematr = TA_TFIFO | TA_FIRST, .maxsem = 8 };
	ID	a, b;

	CREATED(obj, tk_cre_sem(&c));
	a = spawn(take_sem, HIGH_PRI, SEMARG(3, 'a'));
	b = spawn(take_sem, HIGH_PRI, SEMARG(1, 'b'));
	tk_sig_sem(obj, 2);
	TRACE_IS("");		/* TA_FIRST: b cannot overtake a */
	tk_sig_sem(obj, 2);
	TRACE_IS("ab");
	reap(a);	reap(b);

	trace_reset();
	a = spawn(take_sem, HIGH_PRI, SEMARG(3, 'a'));
	b = spawn(take_sem, HIGH_PRI, SEMARG(1, 'b'));
	tk_rel_wai(a);		/* removing the head lets b be served */
	tk_sig_sem(obj, 1);
	TRACE_IS("b");
	reap(a);	reap(b);
	EQ(tk_del_sem(obj), E_OK);
}

static void count_order( void )
{
	T_CSEM	c = { .sematr = TA_TFIFO | TA_CNT, .maxsem = 8 };
	ID	a, b;

	CREATED(obj, tk_cre_sem(&c));
	a = spawn(take_sem, HIGH_PRI, SEMARG(3, 'a'));
	b = spawn(take_sem, HIGH_PRI, SEMARG(1, 'b'));
	tk_sig_sem(obj, 2);
	TRACE_IS("b");		/* TA_CNT: whoever can be satisfied */
	tk_sig_sem(obj, 2);
	TRACE_IS("ba");
	reap(a);	reap(b);
	EQ(tk_del_sem(obj), E_OK);
}

static void priority_change_reorders( void )
{
	T_CSEM	c = { .sematr = TA_TPRI, .maxsem = 8 };
	ID	a, b;

	CREATED(obj, tk_cre_sem(&c));
	a = spawn(take_sem, HIGH_PRI, SEMARG(1, 'a'));
	b = spawn(take_sem, HIGH_PRI + 1, SEMARG(1, 'b'));
	EQ(tk_chg_pri(b, HIGH_PRI - 1), E_OK);
	tk_sig_sem(obj, 1);
	TRACE_IS("b");
	tk_sig_sem(obj, 1);
	TRACE_IS("ba");
	reap(a);	reap(b);
	EQ(tk_del_sem(obj), E_OK);
}

static void send_mbf( INT tag, void *exinf )
{
	char	m = (char)tag;

	if ( tk_snd_mbf(obj, &m, 1, TMO_FEVR) == E_OK ) trace(m);
	tk_ext_tsk();
}

static void full_message_buffer( void )
{
	T_CMBF	c = { .mbfatr = TA_TFIFO, .bufsz = 16, .maxmsz = 8 };
	T_RMBF	r;
	char	buf[8];
	ID	a, b;
	int	i;

	CREATED(obj, tk_cre_mbf(&c));
	while ( tk_snd_mbf(obj, "f", 1, TMO_POL) == E_OK );
	a = spawn(send_mbf, HIGH_PRI, 'a');
	b = spawn(send_mbf, HIGH_PRI, 'b');
	TRACE_IS("");
	EQ(tk_ref_mbf(obj, &r), E_OK);	EQ(r.stsk, a);	EQ(r.msgsz, 1);
	EQ(tk_rcv_mbf(obj, buf, TMO_POL), 1);
	TRACE_IS("a");			/* one slot frees one sender */
	for ( i = 0; tk_rcv_mbf(obj, buf, TMO_POL) == 1; i++ ) {
		if ( buf[0] != 'f' ) trace(buf[0] - 'a' + 'A');
	}
	TRACE_IS("abAB");		/* delivered in send order */
	reap(a);	reap(b);
	EQ(tk_del_mbf(obj), E_OK);
}

static void take_mpf( INT tag, void *exinf )
{
	void	*p;

	if ( tk_get_mpf(obj, &p, TMO_FEVR) == E_OK ) trace((char)tag);
	tk_ext_tsk();
}

static void fixed_pool_waiters( void )
{
	T_CMPF	c = { .mpfatr = TA_TFIFO | TA_RNG0, .mpfcnt = 1, .blfsz = 16 };
	T_RMPF	r;
	void	*p;
	ID	a, b;

	CREATED(obj, tk_cre_mpf(&c));
	tk_get_mpf(obj, &p, TMO_POL);
	a = spawn(take_mpf, HIGH_PRI + 1, 'a');
	b = spawn(take_mpf, HIGH_PRI, 'b');
	EQ(tk_ref_mpf(obj, &r), E_OK);	EQ(r.wtsk, a);
	EQ(tk_rel_mpf(obj, p), E_OK);
	TRACE_IS("a");			/* FIFO ignores priority */
	EQ(tk_del_mpf(obj), E_OK);
	reap(a);	reap(b);
}

static void take_mpl( INT arg, void *exinf )	/* high bytes: size, low: tag */
{
	void	*p;

	if ( tk_get_mpl(obj, arg >> 8, &p, TMO_FEVR) == E_OK ) trace((char)arg);
	tk_ext_tsk();
}

static void variable_pool_waiters( void )
{
	T_CMPL	c = { .mplatr = TA_TFIFO | TA_RNG0, .mplsz = 512 };
	T_RMPL	r;
	void	*big, *small;
	ID	a, b;

	CREATED(obj, tk_cre_mpl(&c));
	EQ(tk_get_mpl(obj, 300, &big, TMO_POL), E_OK);
	EQ(tk_get_mpl(obj, 100, &small, TMO_POL), E_OK);
	a = spawn(take_mpl, HIGH_PRI, (400 << 8) | 'a');
	b = spawn(take_mpl, HIGH_PRI, (50 << 8) | 'b');
	EQ(tk_ref_mpl(obj, &r), E_OK);	EQ(r.wtsk, a);
	TRACE_IS("");			/* b fits, but queues behind a */
	EQ(tk_rel_mpl(obj, big), E_OK);
	EQ(tk_rel_mpl(obj, small), E_OK);
	TRACE_IS("ab");
	reap(a);	reap(b);
	EQ(tk_del_mpl(obj), E_OK);
}

static void flag_several_waiters( void )
{
	T_CFLG	c = { .flgatr = TA_WMUL };
	T_RFLG	r;
	UINT	p;

	CREATED(obj, tk_cre_flg(&c));
	EQ(tk_set_flg(obj, 0xF0), E_OK);
	EQ(tk_wai_flg(obj, 0x30, TWF_ANDW, &p, TMO_POL), E_OK);	EQ(p, 0xF0);
	EQ(tk_wai_flg(obj, 0x01, TWF_ORW, &p, TMO_POL), E_TMOUT);
	EQ(tk_clr_flg(obj, ~0x10u), E_OK);	/* clear keeps the mask bits */
	EQ(tk_ref_flg(obj, &r), E_OK);	EQ(r.flgptn, 0xE0);	EQ(r.wtsk, 0);
	EQ(tk_del_flg(obj), E_OK);
}

static void mailbox_and_buffer_status( void )
{
	static T_MSG	m;
	T_CMBX	c = { .mbxatr = TA_TFIFO };
	T_CMBF	b = { .mbfatr = TA_TFIFO, .bufsz = 64, .maxmsz = 8 };
	T_RMBX	rx;
	T_RMBF	rb;
	SZ	empty;

	CREATED(obj, tk_cre_mbx(&c));
	EQ(tk_ref_mbx(obj, &rx), E_OK);	CHECK(rx.pk_msg == NULL);	EQ(rx.wtsk, 0);
	tk_snd_mbx(obj, &m);
	EQ(tk_ref_mbx(obj, &rx), E_OK);	CHECK(rx.pk_msg == &m);
	EQ(tk_del_mbx(obj), E_OK);

	CREATED(obj, tk_cre_mbf(&b));
	EQ(tk_ref_mbf(obj, &rb), E_OK);	EQ(rb.msgsz, 0);	EQ(rb.maxmsz, 8);
	empty = rb.frbufsz;
	tk_snd_mbf(obj, "abc", 3, TMO_POL);
	EQ(tk_ref_mbf(obj, &rb), E_OK);	EQ(rb.msgsz, 3);	CHECK(rb.frbufsz < empty);
	EQ(tk_del_mbf(obj), E_OK);
}

const TEST queue_tests[] = {
	{ "large semaphore request at the head", big_request_first },
	{ "semaphore TA_CNT ordering", count_order },
	{ "priority change reorders a wait queue", priority_change_reorders },
	{ "senders blocked on a full message buffer", full_message_buffer },
	{ "fixed pool with several waiters", fixed_pool_waiters },
	{ "variable pool with waiters of different sizes", variable_pool_waiters },
	{ "event flag status and clear", flag_several_waiters },
	{ "mailbox and message buffer status", mailbox_and_buffer_status },
	{ NULL, NULL }
};
