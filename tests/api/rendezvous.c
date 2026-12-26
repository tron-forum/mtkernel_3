/* Rendezvous (legacy API; built only when USE_LEGACY_API is on) */
#include "test.h"
#include <config.h>

#if USE_LEGACY_API

static ID	por, por2;
static volatile INT	reply;
static char	answer[8];

static void caller( INT ptn, void *exinf )
{
	char	msg[8] = "ask";

	reply = tk_cal_por(por, (UINT)ptn, msg, 4, TMO_FEVR);
	answer[0] = msg[0];
	trace('c');
	tk_ext_tsk();
}

static void create( void )
{
	T_CPOR	c = { .poratr = TA_TFIFO, .maxcmsz = 8, .maxrmsz = 8 };

	CREATED(por, tk_cre_por(&c));
}

static void call_accept_reply( void )
{
	T_RPOR	r;
	RNO	no;
	char	msg[8];
	ID	t;

	create();
	reply = -999;
	t = spawn(caller, HIGH_PRI, 1);
	EQ(tk_ref_por(por, &r), E_OK);	EQ(r.wtsk, t);	EQ(r.atsk, 0);
	EQ(tk_acp_por(por, 2, &no, msg, TMO_POL), E_TMOUT);	/* no pattern match */
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	EQ(msg[0], 'a');
	TRACE_IS("");			/* caller waits for the reply */
	EQ(tk_rpl_rdv(no, "yes", 9), E_PAR);
	EQ(tk_rpl_rdv(no, "yes", 4), E_OK);
	EQ(reply, 4);	EQ(answer[0], 'y');
	CHECK(tk_rpl_rdv(no, "yes", 4) < E_OK);		/* already replied */
	reap(t);
	EQ(tk_del_por(por), E_OK);
}

static void acceptor( INT stacd, void *exinf )
{
	char	msg[8];
	RNO	no;

	if ( tk_acp_por(por, 1, &no, msg, TMO_FEVR) == 4 ) tk_rpl_rdv(no, "ok", 3);
	trace('a');
	tk_ext_tsk();
}

static void accept_first( void )
{
	char	msg[8] = "ask";
	ID	t;

	create();
	t = spawn(acceptor, HIGH_PRI, 0);
	EQ(tk_cal_por(por, 1, msg, 4, TMO_FEVR), 3);
	EQ(msg[0], 'o');
	reap(t);
	EQ(tk_del_por(por), E_OK);
}

static void forward( void )
{
	T_CPOR	c = { .poratr = TA_TFIFO, .maxcmsz = 8, .maxrmsz = 8 };
	RNO	no, no2;
	char	msg[8];
	ID	t;

	create();
	CREATED(por2, tk_cre_por(&c));
	reply = -999;
	t = spawn(caller, HIGH_PRI, 1);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	EQ(tk_fwd_por(por2, 1, no, "fwd", 4), E_OK);
	EQ(tk_acp_por(por2, 1, &no2, msg, TMO_POL), 4);
	EQ(msg[0], 'f');
	EQ(tk_rpl_rdv(no2, "end", 4), E_OK);
	EQ(reply, 4);	EQ(answer[0], 'e');
	reap(t);
	tk_del_por(por);	tk_del_por(por2);
}

static void failures_wake_caller( void )
{
	char	msg[8] = "ask";
	RNO	no;
	ID	t;

	create();
	EQ(tk_cal_por(por, 1, msg, 4, TMO_POL), E_TMOUT);
	EQ(tk_cal_por(por, 0, msg, 4, TMO_POL), E_PAR);
	EQ(tk_cal_por(por, 1, msg, 9, TMO_POL), E_PAR);
	reply = 0;
	t = spawn(caller, HIGH_PRI, 1);
	EQ(tk_del_por(por), E_OK);
	EQ(reply, E_DLT);
	reap(t);

	create();
	t = spawn(caller, HIGH_PRI, 1);
	EQ(tk_acp_por(por, 1, &no, msg, TMO_POL), 4);
	tk_ter_tsk(t);
	EQ(tk_rpl_rdv(no, "x", 1), E_OBJ);	/* caller is gone */
	reap(t);
	EQ(tk_del_por(por), E_OK);
}

const TEST rendezvous_tests[] = {
	{ "rendezvous call, accept, reply", call_accept_reply },
	{ "rendezvous accept before call", accept_first },
	{ "rendezvous forwarding", forward },
	{ "rendezvous timeout, delete and terminate", failures_wake_caller },
	{ NULL, NULL }
};

#else
const TEST rendezvous_tests[] = { { NULL, NULL } };
#endif
