/* Rendezvous: errors, forwarding rules and wait queues (legacy API) */
#include "core.h"

#if USE_LEGACY_API

static ID		por, por2;
static volatile ER	got;

static ID make( ATR atr, INT cmax, INT rmax )
{
	T_CPOR	c = { .poratr = atr, .maxcmsz = cmax, .maxrmsz = rmax };
	ID	id;

	CREATED(id, tk_cre_por(&c));
	return id;
}

static void call( INT ptn, void *exinf )
{
	char	msg[8] = "ask";

	got = tk_cal_por(por, (UINT)ptn, msg, 4, TMO_FEVR);
	tk_ext_tsk();
}

static void accept( INT ptn, void *exinf )
{
	char	msg[8];
	RNO	no;

	if ( tk_acp_por(por2, (UINT)ptn, &no, msg, TMO_FEVR) >= 0 ) tk_rpl_rdv(no, "ok", 3);
	tk_ext_tsk();
}

static void stale_and_limit( void )
{
	ID	ids[CNF_MAX_PORID];
	char	msg[8];
	TD_RPOR	td;
	RNO	no = 0;
	ID	l[2];
	int	i;

	for ( i = 0; i < CNF_MAX_PORID; i++ ) ids[i] = make(TA_TFIFO, 8, 8);
	{ T_CPOR c = { .maxcmsz = 8, .maxrmsz = 8 }; EQ(tk_cre_por(&c), E_LIMIT); }
	for ( i = 0; i < CNF_MAX_PORID; i++ ) EQ(tk_del_por(ids[i]), E_OK);
	EQ(tk_del_por(ids[0]), E_NOEXS);
	{ T_RPOR r; EQ(tk_ref_por(ids[0], &r), E_NOEXS); }
	EQ(tk_cal_por(ids[0], 1, msg, 1, TMO_POL), E_NOEXS);
	EQ(tk_acp_por(ids[0], 1, &no, msg, TMO_POL), E_NOEXS);
	EQ(tk_fwd_por(ids[0], 1, 0x10001, msg, 1), E_NOEXS);
	EQ(td_ref_por(ids[0], &td), E_NOEXS);
	EQ(td_cal_que(ids[0], l, 2), E_NOEXS);
	EQ(td_acp_que(ids[0], l, 2), E_NOEXS);
}

static void queues( void )
{
	T_RPOR	r;
	char	msg[8];
	RNO	no;
	ID	a, b, l[2];

	por = make(TA_TPRI, 8, 8);
	a = spawn(call, HIGH_PRI + 1, 2);
	b = spawn(call, HIGH_PRI + 2, 2);
	EQ(td_cal_que(por, l, 1), 2);	EQ(l[0], a);
	EQ(tk_chg_pri(b, HIGH_PRI), E_OK);
	EQ(td_cal_que(por, l, 2), 2);	EQ(l[0], b);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), E_TMOUT);	/* callers want bit 2 */
	EQ(tk_del_por(por), E_OK);
	reap(a);	reap(b);

	por2 = make(TA_TFIFO, 8, 8);
	a = spawn(accept, HIGH_PRI, 1);
	b = spawn(accept, HIGH_PRI + 1, 1);
	EQ(td_acp_que(por2, l, 1), 2);	EQ(l[0], a);
	EQ(tk_ref_por(por2, &r), E_OK);	EQ(r.atsk, a);
	EQ(tk_del_por(por2), E_OK);
	reap(a);	reap(b);
}

/* A call passes over an acceptor whose pattern does not match, and a queued
   forward may carry no message */
static void patterns_and_empty_forward( void )
{
	char	msg[8] = "hi";
	RNO	no;
	ID	a, c;

	por = por2 = make(TA_TFIFO, 8, 8);
	a = spawn(accept, HIGH_PRI, 2);
	EQ(tk_cal_por(por, 1, msg, 2, TMO_POL), E_TMOUT);
	EQ(tk_del_por(por), E_OK);
	reap(a);

	por = make(TA_TFIFO, 8, 4);
	por2 = make(TA_TFIFO, 8, 4);
	got = 1;
	c = spawn(call, HIGH_PRI, 1);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	EQ(tk_fwd_por(por2, 1, no, msg, 0), E_OK);
	EQ(tk_acp_por(por2, 1, &no, msg, TMO_POL), 0);
	EQ(tk_rpl_rdv(no, "ok", 3), E_OK);
	EQ(got, 3);
	reap(c);
	tk_del_por(por);	tk_del_por(por2);
}

static void forward_rules( void )
{
	char	msg[8];
	RNO	no;
	ID	c, t, d;

	por = make(TA_TFIFO, 8, 4);
	por2 = make(TA_TPRI, 8, 4);
	d = make(TA_TFIFO, 2, 4);		/* too small for the message */

	got = 1;
	c = spawn(call, HIGH_PRI, 1);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	EQ(tk_fwd_por(d, 1, no, "abc", 4), E_PAR);
	EQ(tk_fwd_por(por2, 1, no, "abcdefg", 6), E_PAR);	/* over the reply size */
	EQ(tk_fwd_por(por2, 1, no + 0x10000, "a", 1), E_OBJ);	/* not that rendezvous */
	{
		ID big = make(TA_TFIFO, 8, 8);	/* could reply more than allowed */
		EQ(tk_fwd_por(big, 1, no, "a", 1), E_OBJ);
		tk_del_por(big);
	}

	/* an acceptor whose pattern does not match is skipped */
	t = spawn(accept, HIGH_PRI, 2);
	EQ(tk_fwd_por(por2, 1, no, "abc", 4), E_OK);		/* queued as a call */
	EQ(got, 1);
	reap(t);
	EQ(tk_acp_por(por2, 1, &no, msg, TMO_POL), 4);
	EQ(tk_rpl_rdv(no, "ok", 3), E_OK);
	EQ(got, 3);
	reap(c);

	/* forwarding straight to a waiting acceptor */
	got = 1;
	c = spawn(call, HIGH_PRI + 1, 1);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	t = spawn(accept, HIGH_PRI, 1);
	EQ(tk_fwd_por(por2, 1, no, "abc", 4), E_OK);
	EQ(got, 3);
	reap(t);	reap(c);
	tk_del_por(por);	tk_del_por(por2);	tk_del_por(d);
}

const TEST rdv2_tests[] = {
	{ "rendezvous on missing ports and port limit", stale_and_limit },
	{ "rendezvous wait queues", queues },
	{ "rendezvous forwarding rules", forward_rules },
	{ "rendezvous patterns and empty forward", patterns_and_empty_forward },
	{ NULL, NULL }
};

#else
const TEST rdv2_tests[] = { { NULL, NULL } };
#endif
