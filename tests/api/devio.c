/* Device manager: errors, limits, aborts and suspend */
#include <limits.h>
#include "core.h"
#include "kernel.h"
#include "sysmgr.h"
#include "device.h"

/* Behaviour of the test driver, set by each test */
static struct {
	ER	open_err, exec_err, event_err;
	INT	wait_ret;	/* >= 0 or error: return it from waitfn */
	BOOL	forced_wait, defer, slow_exec, ref_sys;
	INT	opens, closes;
	UINT	seen, seen_td;	/* system state inside the driver */
} drv;
static ID	done_sem;

static ER d_open( ID devid, UINT omode, void *exinf )	{
	T_RSYS	s;
	TD_RSYS	d;

	if ( drv.ref_sys ) {
		tk_ref_sys(&s);		drv.seen = s.sysstat;
		td_ref_sys(&d);		drv.seen_td = d.sysstat;
	}
	drv.opens++;
	return drv.open_err;
}
static ER d_close( ID devid, UINT option, void *exinf )	{ drv.closes++; return E_OK; }

static ER d_exec( T_DEVREQ *req, TMO tmout, void *exinf )
{
	req->exinf = drv.defer ? NULL : (void*)1;
	req->asize = req->size;
	if ( drv.slow_exec ) {			/* until aborted */
		tk_wai_sem(done_sem, 1, TMO_FEVR);
		req->exinf = (void*)1;
	}
	return drv.exec_err;
}

static INT d_wait( T_DEVREQ *req, INT nreq, TMO tmout, void *exinf )
{
	T_DEVREQ	*r;
	INT		i;
	ER		e;

	if ( drv.forced_wait ) return ( drv.wait_ret == 100 )? nreq: drv.wait_ret;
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
	T_DEVREQ	*r;
	INT		i;

	for ( r = req, i = 0; i < nreq; r = r->next, i++ ) r->abort = TRUE;
	tk_sig_sem(done_sem, 1);
	return E_OK;
}

static INT d_event( INT evttyp, void *evtinf, void *exinf )	{ return drv.event_err; }

static const T_DDEV	proto = { .devatr = TDK_UNDEF, .blksz = 1,
	.openfn = (FP)d_open, .closefn = (FP)d_close, .execfn = (FP)d_exec,
	.waitfn = (FP)d_wait, .abortfn = (FP)d_abort, .eventfn = (FP)d_event };

static ID define( const char *name, INT nsub, ATR drvatr, ATR devatr )
{
	T_DDEV	d = proto;
	ID	dev;

	d.nsub = nsub;	d.drvatr = drvatr;	d.devatr = devatr;
	CREATED(dev, tk_def_dev((UB*)name, &d, NULL));
	return dev;
}

static ID begin( ATR drvatr )
{
	T_CSEM	s = { .maxsem = 64 };

	drv.open_err = drv.exec_err = drv.event_err = E_OK;
	drv.forced_wait = drv.defer = drv.slow_exec = drv.ref_sys = FALSE;
	drv.opens = drv.closes = 0;
	CREATED(done_sem, tk_cre_sem(&s));
	return define("dv", 0, drvatr, TDK_UNDEF);
}

static void end( void )
{
	CHECK(tk_def_dev((UB*)"dv", NULL, NULL) >= E_OK);
	tk_del_sem(done_sem);
}

static ID open_dv( UINT mode )
{
	ID	dd;

	CREATED(dd, tk_opn_dev((UB*)"dv", mode));
	return dd;
}

/* A name that no device can have, however long, is simply not found */
static void names_too_long( void )
{
	const UB	*name = (const UB*)"abcdefghijklmnopqrstuvwxyz";
	const UB	*unit = (const UB*)"dv99999999999999999999";

	begin(0);
	EQ(tk_ref_dev(name, NULL), E_NOEXS);
	EQ(tk_opn_dev(name, TD_READ), E_NOEXS);
	EQ(tk_ref_dev(unit, NULL), E_NOEXS);
	EQ(tk_opn_dev(unit, TD_READ), E_NOEXS);
	end();
}

static void registration_errors( void )
{
	T_DDEV	d = proto;
	T_IDEV	idev;
	T_RDEV	r;
	T_LDEV	l[4];
	UB	name[L_DEVNM + 1];
	ID	dev, extra[CNF_MAX_REGDEV];
	int	i, n;

	EQ(tk_def_dev((UB*)"", &d, NULL), E_PAR);
	EQ(tk_def_dev((UB*)"toolongname", &d, NULL), E_PAR);
	d.nsub = -1;	EQ(tk_def_dev((UB*)"x", &d, NULL), E_PAR);
	d.nsub = 256;	EQ(tk_def_dev((UB*)"x", &d, NULL), E_PAR);
	d.nsub = 12;	EQ(tk_def_dev((UB*)"seven77", &d, NULL), E_PAR);
	EQ(tk_def_dev((UB*)"none", NULL, NULL), E_NOEXS);

	d.nsub = 120;
	CREATED(dev, tk_def_dev((UB*)"big", &d, &idev));
	EQ(tk_get_dev(dev + 13, name), dev);		/* unit 13 is "big12" */
	EQ(name[3], '1');	EQ(name[4], '2');	EQ(name[5], 0);
	EQ(tk_get_dev(dev + 121, name), E_NOEXS);
	EQ(tk_get_dev(0, name), E_ID);
	EQ(tk_evt_dev(0, TDV_CARDEVT, NULL), E_ID);
	EQ(tk_evt_dev(dev + 121, TDV_CARDEVT, NULL), E_NOEXS);
	EQ(tk_oref_dev(0, &r), E_ID);
	EQ(tk_cls_dev(0, 0), E_ID);
	EQ(tk_cls_dev(1, 0), E_ID);			/* not open */
	n = tk_lst_dev(l, 0, 4);			CHECK(n >= 1);
	EQ(tk_lst_dev(l, -1, 4), E_PAR);
	EQ(tk_lst_dev(l, n, 4), E_NOEXS);
	CHECK(tk_def_dev((UB*)"big", NULL, NULL) >= E_OK);

	d.nsub = 0;
	for ( i = 0; i < CNF_MAX_REGDEV; i++ ) {
		UB	nm[3] = { 'r', (UB)('a' + i), 0 };
		extra[i] = tk_def_dev(nm, &d, NULL);
		if ( extra[i] <= 0 ) break;
	}
	EQ(tk_def_dev((UB*)"full", &d, NULL), E_LIMIT);
	while ( --i >= 0 ) {
		UB	nm[3] = { 'r', (UB)('a' + i), 0 };
		tk_def_dev(nm, NULL, NULL);
	}
}

static void open_modes_and_limits( void )
{
	T_CSEM	s = { .maxsem = 1 };
	ID	dd[CNF_MAX_OPNDEV], sem[CNF_MAX_SEMID];
	int	i, n;

	begin(0);
	EQ(tk_opn_dev((UB*)"dv", 0), E_PAR);
	dd[0] = open_dv(TD_WRITE);
	EQ(tk_opn_dev((UB*)"dv", TD_WRITE | TD_WEXCL), E_BUSY);
	EQ(tk_cls_dev(dd[0], 0), E_OK);
	dd[0] = open_dv(TD_READ);
	EQ(tk_opn_dev((UB*)"dv", TD_READ | TD_REXCL), E_BUSY);
	EQ(tk_cls_dev(dd[0], 0), E_OK);
	dd[0] = open_dv(TD_READ | TD_WEXCL);
	EQ(tk_opn_dev((UB*)"dv", TD_WRITE), E_BUSY);
	EQ(tk_cls_dev(dd[0], 0), E_OK);

	drv.opens = drv.closes = 0;
	dd[0] = open_dv(TD_READ);
	dd[1] = open_dv(TD_READ);		/* driver is not called again */
	EQ(drv.opens, 1);
	EQ(tk_cls_dev(dd[1], TD_EJECT), E_OK);	EQ(drv.closes, 0);
	EQ(tk_cls_dev(dd[0], 0), E_OK);		EQ(drv.closes, 1);

	drv.open_err = E_IO;
	EQ(tk_opn_dev((UB*)"dv", TD_READ), E_IO);
	drv.open_err = E_OK;

	tk_del_sem(done_sem);		/* each open needs its own semaphore */
	for ( i = 0; i < CNF_MAX_OPNDEV; i++ ) dd[i] = open_dv(TD_READ);
	EQ(tk_opn_dev((UB*)"dv", TD_READ), E_LIMIT);
	for ( i = 0; i < CNF_MAX_OPNDEV; i++ ) EQ(tk_cls_dev(dd[i], 0), E_OK);
	CREATED(done_sem, tk_cre_sem(&s));

	for ( n = 0; n < CNF_MAX_SEMID; n++ )
		if ( (sem[n] = tk_cre_sem(&s)) <= 0 ) break;
	EQ(tk_opn_dev((UB*)"dv", TD_READ), E_SYS);	/* no semaphore left */
	while ( --n >= 0 ) tk_del_sem(sem[n]);
	end();

	begin(TDA_OPENREQ);			/* driver sees every open */
	dd[0] = open_dv(TD_READ);	dd[1] = open_dv(TD_READ);
	EQ(drv.opens, 2);
	tk_cls_dev(dd[1], 0);	tk_cls_dev(dd[0], 0);
	EQ(drv.closes, 2);
	end();
}

static void request_errors( void )
{
	static char	buf[4];
	SZ	asize;
	ER	ioer;
	ID	dd, req[CNF_MAX_REQDEV];
	int	i;

	begin(0);
	dd = open_dv(TD_UPDATE);
	EQ(tk_srea_dev(dd, 0, buf, 4, &asize), E_OK);	EQ(asize, 4);
	EQ(tk_swri_dev(dd, 0, buf, 2, &asize), E_OK);	EQ(asize, 2);

	drv.exec_err = E_IO;
	EQ(tk_srea_dev(dd, 0, buf, 4, &asize), E_IO);
	EQ(tk_swri_dev(dd, 0, buf, 4, &asize), E_IO);
	drv.exec_err = E_OK;
	drv.forced_wait = TRUE;		drv.wait_ret = E_IO;
	EQ(tk_srea_dev(dd, 0, buf, 4, &asize), E_IO);
	drv.forced_wait = FALSE;
	EQ(tk_cls_dev(dd, 0), E_OK);

	dd = open_dv(TD_UPDATE);
	drv.forced_wait = TRUE;		drv.wait_ret = E_IO;
	EQ(tk_swri_dev(dd, 0, buf, 4, &asize), E_IO);
	drv.wait_ret = 100;		/* driver claims a request that is not there */
	CREATED(req[0], tk_rea_dev(dd, 0, buf, 1, TMO_FEVR));
	EQ(tk_wai_dev(dd, req[0], &asize, &ioer, TMO_POL), E_SYS);
	drv.forced_wait = FALSE;
	EQ(tk_wai_dev(0, 0, &asize, &ioer, TMO_POL), E_ID);
	EQ(tk_wai_dev(dd, 99, &asize, &ioer, TMO_POL), E_ID);
	EQ(tk_cls_dev(dd, 0), E_OK);

	dd = open_dv(TD_READ);
	/* attribute data may be written even through a read-only descriptor */
	CREATED(req[0], tk_wri_dev(dd, -0x10000, buf, 1, TMO_FEVR));
	EQ(tk_wai_dev(dd, req[0], &asize, &ioer, TMO_POL), req[0]);
	for ( i = 0; i < CNF_MAX_REQDEV; i++ ) CREATED(req[i], tk_rea_dev(dd, 0, buf, 1, TMO_FEVR));
	EQ(tk_rea_dev(dd, 0, buf, 1, TMO_FEVR), E_LIMIT);
	EQ(tk_cls_dev(dd, 0), E_OK);	/* aborts requests nobody waits for */
	end();
}

static ID		shared_dd;
static volatile ID	waited;
static void waiter( INT reqid, void *exinf )
{
	SZ	asize;
	ER	ioer;

	waited = tk_wai_dev(shared_dd, reqid, &asize, &ioer, TMO_FEVR);
	trace('w');
	tk_ext_tsk();
}

static void busy_and_abort( void )
{
	static char	buf[4];
	SZ	asize;
	ER	ioer;
	ID	r1, r2, t;
	int	any;

	begin(0);
	for ( any = 0; any < 2; any++ ) {
		trace_reset();
		shared_dd = open_dv(TD_READ);
		drv.defer = TRUE;
		CREATED(r1, tk_rea_dev(shared_dd, 0, buf, 1, TMO_FEVR));
		CREATED(r2, tk_rea_dev(shared_dd, 0, buf, 1, TMO_FEVR));
		t = spawn(waiter, LOW_PRI, any ? 0 : r1);
		tk_dly_tsk(TICK_MS);		/* now blocked in the driver */
		EQ(tk_wai_dev(shared_dd, r1, &asize, &ioer, TMO_POL), E_OBJ);
		if ( any ) {
			EQ(tk_wai_dev(shared_dd, 0, &asize, &ioer, TMO_POL), E_OBJ);
		}
		/* close while the waiter cannot run until the closer blocks */
		EQ(tk_cls_dev(shared_dd, 0), E_OK);
		tk_dly_tsk(TICK_MS);
		TRACE_IS("w");
		reap(t);
	}
	end();
}

static void starter( INT stacd, void *exinf )
{
	static char	buf[4];

	waited = tk_rea_dev(shared_dd, 0, buf, 1, TMO_FEVR);
	trace('s');
	tk_ext_tsk();
}

/* Closing must wait for a request that the driver is still starting */
static void close_during_start( void )
{
	ID	t;

	begin(0);
	trace_reset();
	drv.ref_sys = TRUE;
	shared_dd = open_dv(TD_READ);
	CHECK(drv.seen & TSS_QTSK);	CHECK(drv.seen_td & TSS_QTSK);
	drv.slow_exec = TRUE;
	t = spawn(starter, LOW_PRI, 0);
	tk_dly_tsk(TICK_MS);			/* now inside the driver */
	EQ(tk_cls_dev(shared_dd, 0), E_OK);
	tk_dly_tsk(TICK_MS);
	TRACE_IS("s");
	reap(t);
	end();
}

static void suspend( void )
{
	ID	res;

	begin(0);
	define("disk", 0, 0, TDK_DISK);
	EQ(tk_sus_dev(TD_SUSPEND), 0);
	EQ(tk_sus_dev(TD_SUSPEND | TD_FORCE), 0);
	EQ(tk_sus_dev(0xf), E_PAR);
	EQ(tk_sus_dev(TD_ENASUS), 0);		/* nothing to release */
	drv.event_err = E_IO;
	EQ(tk_sus_dev(TD_SUSPEND), E_IO);
	drv.event_err = E_OK;
	knl_DisSusCnt = INT_MAX;		/* cannot count that far up */
	EQ(tk_sus_dev(TD_DISSUS), E_QOVR);
	knl_DisSusCnt = 0;
	res = tk_def_dev((UB*)"disk", NULL, NULL);	CHECK(res >= E_OK);
	end();
}

/* Internal start-up and clean-up paths */
static void manager_lifecycle( void )
{
	T_CFLG	f = { 0 };
	ID	flg[CNF_MAX_FLGID];
	ID	dd;
	int	n;

	/* resource block used before start-up, and clean-up when never used */
	knl_resource_control_block.openq.next = NULL;
	knl_devmgr_cleanup();
	CHECK(knl_GetResCB() == &knl_resource_control_block);

	/* clean-up closes what is still open and drops suspend locks */
	begin(0);
	dd = open_dv(TD_READ);
	EQ(tk_sus_dev(TD_DISSUS), 1);
	knl_devmgr_cleanup();
	EQ(tk_sus_dev(TD_CHECK), 0);
	EQ(tk_cls_dev(dd, 0), E_ID);
	end();

	/* shut the manager down, fail to start it, then start it again */
	EQ(knl_finish_devmgr(), E_OK);
	for ( n = 0; n < CNF_MAX_FLGID; n++ )
		if ( (flg[n] = tk_cre_flg(&f)) <= 0 ) break;
	CHECK(knl_initialize_devmgr() < E_OK);
	while ( --n >= 0 ) tk_del_flg(flg[n]);
	EQ(knl_initialize_devmgr(), E_OK);
}

const TEST devio_tests[] = {
	{ "device names that are too long", names_too_long },
	{ "device registration errors and limits", registration_errors },
	{ "device open modes and limits", open_modes_and_limits },
	{ "device request errors", request_errors },
	{ "device waits, conflicts and aborts", busy_and_abort },
	{ "closing while a request is starting", close_during_start },
	{ "device suspend", suspend },
	{ "device manager start-up and clean-up", manager_lifecycle },
	{ NULL, NULL }
};
