/* Device manager: asynchronous requests, events, listing, suspend control */
#include "test.h"
#include <tk/device.h>

/* A driver whose requests finish only when the test calls complete() */
static ID		done_sem;
static T_DEVREQ		*pending[4];
static int		npending, aborts, last_event;

static ER d_open( ID devid, UINT omode, void *exinf )	{ return E_OK; }
static ER d_close( ID devid, UINT option, void *exinf )	{ return E_OK; }

static ER d_exec( T_DEVREQ *req, TMO tmout, void *exinf )
{
	req->exinf = NULL;		/* not finished */
	pending[npending++] = req;
	return E_OK;
}

static void complete( int i )
{
	pending[i]->asize = pending[i]->size;
	pending[i]->error = E_OK;
	pending[i]->exinf = (void*)1;
	tk_sig_sem(done_sem, 1);
}

static INT d_wait( T_DEVREQ *req, INT nreq, TMO tmout, void *exinf )
{
	T_DEVREQ	*r;
	INT		i;
	ER		e;

	for (;;) {
		for ( r = req, i = 0; i < nreq; r = r->next, i++ ) {
			if ( r->abort ) { r->error = E_ABORT; return i; }
			if ( r->exinf != NULL ) return i;
		}
		e = tk_wai_sem(done_sem, 1, tmout);
		if ( e < E_OK ) return e;
	}
}

static ER d_abort( ID tskid, T_DEVREQ *req, INT nreq, void *exinf )
{
	aborts++;
	tk_sig_sem(done_sem, 1);
	return E_OK;
}

static INT d_event( INT evttyp, void *evtinf, void *exinf )
{
	last_event = evttyp;
	return 7;
}

static ID setup( INT nsub )
{
	T_DDEV	d = { .devatr = TDK_UNDEF, .nsub = nsub, .blksz = 1,
		      .openfn = (FP)d_open, .closefn = (FP)d_close,
		      .execfn = (FP)d_exec, .waitfn = (FP)d_wait,
		      .abortfn = (FP)d_abort, .eventfn = (FP)d_event };
	T_CSEM	s = { .maxsem = 16 };
	ID	dev;

	npending = aborts = 0;
	CREATED(done_sem, tk_cre_sem(&s));
	CREATED(dev, tk_def_dev((UB*)"asyn", &d, NULL));
	return dev;
}

static void teardown( void )
{
	CHECK(tk_def_dev((UB*)"asyn", NULL, NULL) >= E_OK);
	tk_del_sem(done_sem);
}

static void async_requests( void )
{
	static char	buf[4];
	SZ	asize = 0;
	ER	ioer = -1;
	ID	dd, r1, r2;

	setup(0);
	CREATED(dd, tk_opn_dev((UB*)"asyn", TD_UPDATE));
	CREATED(r1, tk_rea_dev(dd, 0, buf, 3, TMO_FEVR));
	CREATED(r2, tk_wri_dev(dd, 0, buf, 4, TMO_FEVR));
	CHECK(r1 != r2);
	EQ(tk_wai_dev(dd, r1, &asize, &ioer, 2 * TICK_MS), E_TMOUT);
	complete(1);
	EQ(tk_wai_dev(dd, 0, &asize, &ioer, TMO_FEVR), r2);	/* any request */
	EQ(asize, 4);	EQ(ioer, E_OK);
	complete(0);
	EQ(tk_wai_dev(dd, r1, &asize, &ioer, TMO_FEVR), r1);
	EQ(asize, 3);
	CHECK(tk_wai_dev(dd, r1, &asize, &ioer, TMO_POL) < E_OK);	/* gone */
	EQ(tk_wai_dev(dd, 0, &asize, &ioer, TMO_POL), E_NOEXS);
	EQ(tk_cls_dev(dd, 0), E_OK);
	teardown();
}

static volatile ID	shared_dd, waited;
static void dev_waiter( INT reqid, void *exinf )
{
	SZ	asize;
	ER	ioer;

	waited = tk_wai_dev(shared_dd, reqid, &asize, &ioer, TMO_FEVR);
	trace('w');
	tk_ext_tsk();
}

static void close_aborts( void )
{
	static char	buf[4];
	ID	req, t;

	setup(0);
	CREATED(shared_dd, tk_opn_dev((UB*)"asyn", TD_READ));
	EQ(tk_wri_dev(shared_dd, 0, buf, 1, TMO_FEVR), E_OACV);	/* read only */
	CREATED(req, tk_rea_dev(shared_dd, 0, buf, 1, TMO_FEVR));
	waited = 0;
	t = spawn(dev_waiter, HIGH_PRI, req);
	TRACE_IS("");
	EQ(tk_cls_dev(shared_dd, 0), E_OK);
	CHECK(aborts > 0);
	tk_dly_tsk(TICK_MS);
	TRACE_IS("w");
	reap(t);
	teardown();
}

static void names_and_subunits( void )
{
	T_LDEV	l[8];
	T_RDEV	r;
	UB	name[L_DEVNM + 1];
	ID	dev, dd, sub;
	INT	n;

	dev = setup(2);
	CREATED(sub, tk_ref_dev((UB*)"asyn1", &r));
	EQ(r.nsub, 2);	EQ(r.subno, 2);
	EQ(tk_ref_dev((UB*)"asyn5", &r), E_NOEXS);
	CHECK(tk_get_dev(dev, name) >= E_OK);
	EQ(name[0], 'a');	EQ(name[4], 0);
	CREATED(dd, tk_opn_dev((UB*)"asyn0", TD_READ | TD_EXCL));
	EQ(tk_opn_dev((UB*)"asyn0", TD_READ), E_BUSY);
	CHECK(tk_oref_dev(dd, &r) > 0);	EQ(r.subno, 1);
	n = tk_lst_dev(l, 0, 8);
	CHECK(n >= 1);
	EQ(l[0].nsub, 2);
	EQ(tk_def_dev((UB*)"asyn", NULL, NULL), E_BUSY);	/* still open */
	tk_cls_dev(dd, 0);
	teardown();
}

static void events_and_suspend( void )
{
	T_IDEV	idev;
	ID	dev;

	dev = setup(0);
	EQ(tk_evt_dev(dev, TDV_CARDEVT, NULL), 7);
	EQ(last_event, TDV_CARDEVT);
	EQ(tk_evt_dev(dev, -1, NULL), E_PAR);
	EQ(tk_ref_idv(&idev), E_OK);
	EQ(tk_sus_dev(TD_CHECK), 0);
	EQ(tk_sus_dev(TD_DISSUS), 1);
	EQ(tk_sus_dev(TD_SUSPEND), E_BUSY);
	EQ(tk_sus_dev(TD_ENASUS), 0);
	teardown();
}

const TEST device_tests[] = {
	{ "device asynchronous requests", async_requests },
	{ "closing a device aborts requests", close_aborts },
	{ "device subunits, names and listing", names_and_subunits },
	{ "device events and suspend control", events_and_suspend },
	{ NULL, NULL }
};
