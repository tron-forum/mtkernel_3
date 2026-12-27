/* Mutex priority rules, task states, task-independent calls, time handlers */
#include "core.h"

static ID		mtx, mtx2;
static volatile ER	got;

static void locker( INT s, void *e )
{
	got = tk_loc_mtx(mtx, TMO_FEVR);
	trace('l');
	tk_slp_tsk(TMO_FEVR);
	tk_ext_tsk();
}

static PRI pri_of( ID id )
{
	T_RTSK	r = {0};

	EQ(tk_ref_tsk(id, &r), E_OK);
	return r.tskpri;
}

static ID make_mtx( ATR atr, PRI ceil )
{
	T_CMTX	c = { .mtxatr = atr, .ceilpri = ceil };
	ID	id;

	CREATED(id, tk_cre_mtx(&c));
	return id;
}

static void mutex_recompute( void )
{
	ID	ceil = make_mtx(TA_CEILING, 7);
	ID	fifo = make_mtx(TA_TFIFO, 0);
	ID	other = make_mtx(TA_TPRI, 0);

	EQ(tk_loc_mtx(ceil, TMO_POL), E_OK);	/* raised to the ceiling */
	EQ(pri_of(TSK_SELF), 7);
	EQ(tk_loc_mtx(fifo, TMO_POL), E_OK);
	EQ(tk_loc_mtx(other, TMO_POL), E_OK);
	EQ(tk_unl_mtx(other), E_OK);		/* ceiling still applies */
	EQ(pri_of(TSK_SELF), 7);
	EQ(tk_unl_mtx(ceil), E_OK);
	EQ(tk_chg_pri(TSK_SELF, TEST_PRI), E_OK);	/* holding a FIFO mutex */
	EQ(pri_of(TSK_SELF), TEST_PRI);
	EQ(tk_unl_mtx(fifo), E_OK);
	tk_del_mtx(ceil);	tk_del_mtx(fifo);	tk_del_mtx(other);
}

static void mutex_waiter_priority( void )
{
	ID	t;

	mtx = make_mtx(TA_CEILING, 3);
	EQ(tk_loc_mtx(mtx, TMO_POL), E_OK);
	t = spawn(locker, 2, 0);		/* above the ceiling */
	tk_ter_tsk(t);	tk_del_tsk(t);
	t = spawn(locker, 5, 0);		/* not scheduled: we run at 3 */
	tk_dly_tsk(TICK_MS);
	EQ(tk_chg_pri(t, 4), E_OK);		/* waiting on a ceiling mutex */
	EQ(tk_unl_mtx(mtx), E_OK);
	tk_dly_tsk(TICK_MS);
	EQ(got, E_OK);		EQ(pri_of(t), 3);
	reap(t);	tk_del_mtx(mtx);
}

/* A task that exits still holding a mutex hands it to the next waiter */
static void owner( INT s, void *e )
{
	EQ(tk_loc_mtx(mtx, TMO_POL), E_OK);
	EQ(tk_loc_mtx(mtx2, TMO_POL), E_OK);
	tk_slp_tsk(TMO_FEVR);
	tk_ext_tsk();
}

static void mutex_handover_on_exit( void )
{
	ID	o, w;
	T_RMTX	r;

	mtx = make_mtx(TA_CEILING, 3);
	mtx2 = make_mtx(TA_INHERIT, 0);		/* held, nobody waiting */
	trace_reset();
	o = spawn(owner, HIGH_PRI, 0);
	w = spawn(locker, HIGH_PRI + 1, 0);
	TRACE_IS("");
	EQ(tk_wup_tsk(o), E_OK);
	TRACE_IS("l");		EQ(got, E_OK);
	EQ(tk_ref_mtx(mtx, &r), E_OK);		EQ(r.htsk, w);
	EQ(pri_of(w), 3);
	reap(o);	reap(w);
	tk_del_mtx(mtx);	tk_del_mtx(mtx2);
}

static void mutex_poll( void )
{
	ID	t;

	mtx = make_mtx(TA_TFIFO, 0);
	trace_reset();
	t = spawn(locker, HIGH_PRI, 0);
	EQ(tk_loc_mtx(mtx, TMO_POL), E_TMOUT);
	reap(t);	tk_del_mtx(mtx);
}

static void sleeper( INT s, void *e )	{ got = tk_slp_tsk(TMO_FEVR); trace('s'); tk_ext_tsk(); }

static void wait_suspend( void )
{
	T_RTSK	r;
	TD_RTSK	d;
	ID	t;

	trace_reset();
	t = spawn(sleeper, HIGH_PRI, 0);
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskwait, TTW_SLP);
	EQ(td_ref_tsk(t, &d), E_OK);	EQ(d.tskwait, TTW_SLP);
	EQ(tk_sus_tsk(t), E_OK);	EQ(tk_sus_tsk(t), E_OK);
	EQ(tk_rsm_tsk(t), E_OK);
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskstat, TTS_WAS);
	EQ(tk_rsm_tsk(t), E_OK);
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskstat, TTS_WAI);
	EQ(tk_sus_tsk(t), E_OK);
	EQ(tk_frsm_tsk(t), E_OK);
	EQ(tk_ref_tsk(t, &r), E_OK);	EQ(r.tskstat, TTS_WAI);
	EQ(tk_wup_tsk(t), E_OK);	TRACE_IS("s");
	reap(t);
}

static void exit_disabled( INT use_exd, void *e )
{
	tk_dis_dsp();
	trace('x');
	if ( use_exd ) tk_exd_tsk();
	tk_ext_tsk();
}

static void exit_with_dispatch_disabled( void )
{
	T_RSYS	s;
	ID	t;

	trace_reset();
	t = spawn(exit_disabled, HIGH_PRI, 0);
	reap(t);
	spawn(exit_disabled, HIGH_PRI, 1);
	TRACE_IS("xx");
	EQ(tk_ref_sys(&s), E_OK);	EQ(s.sysstat, TSS_TSK);
}

static void handler_body( void )
{
	T_RSYS	s;
	TD_RSYS	d;

	EQ(tk_ref_sys(&s), E_OK);	CHECK(s.sysstat & TSS_INDP);
	EQ(td_ref_sys(&d), E_OK);	CHECK(d.sysstat & TSS_INDP);
	EQ(tk_rot_rdq(TPRI_RUN), E_OK);
	EQ(tk_rot_rdq(LOW_PRI), E_OK);
	tk_exd_tsk();			/* refused: returns to the handler */
	trace('h');
}

static ID	self;
static void suspend_self( void )	{ EQ(tk_sus_tsk(self), E_CTX); }

static void system_state( void )
{
	T_RSYS	s;
	TD_RSYS	d;
	UINT	imask;

	trace_reset();
	in_handler(handler_body);
	TRACE_IS("h");

	DI(imask);
	tk_ref_sys(&s);
	td_ref_sys(&d);
	EI(imask);
	CHECK(s.sysstat & TSS_DINT);	CHECK(d.sysstat & TSS_DINT);

	self = tk_get_tid();
	tk_dis_dsp();
	EQ(td_ref_sys(&d), E_OK);	CHECK(d.sysstat & TSS_DDSP);
	in_handler(suspend_self);
	tk_ena_dsp();
}

static volatile INT	fired;
static void on_time( void *exinf )
{
	T_RSYS	s;

	tk_ref_sys(&s);
	if ( s.sysstat & TSS_INDP ) fired++;
}

/* Spin until the system timer has just advanced */
static void next_tick( void )
{
	SYSTIM	a, b;

	tk_get_otm(&a);
	do { tk_get_otm(&b); } while ( b.lo == a.lo );
}

static void cyclic_start_and_phase( void )
{
	T_CCYC	c = { .cycatr = TA_HLNG | TA_STA, .cychdr = (FP)on_time, .cyctim = 1000, .cycphs = 0 };
	T_RCYC	r;
	TD_RCYC	d;
	ID	id;

	fired = 0;
	CREATED(id, tk_cre_cyc(&c));		/* no phase: runs at once */
	EQ(fired, 1);
	EQ(tk_sta_cyc(id), E_OK);		/* restart while running */
	EQ(td_ref_cyc(id, &d), E_OK);		CHECK(d.lfttim > 900);
	tk_del_cyc(id);

	c.cycatr = TA_HLNG | TA_PHS;	c.cycphs = 500;		/* not yet due */
	CREATED(id, tk_cre_cyc(&c));
	EQ(tk_sta_cyc(id), E_OK);
	EQ(tk_ref_cyc(id, &r), E_OK);		CHECK(r.lfttim > 400);
	tk_del_cyc(id);

	c.cyctim = 40;	c.cycphs = 10;
	CREATED(id, tk_cre_cyc(&c));
	tk_dly_tsk(100);			/* first activation time has passed */
	EQ(tk_ref_cyc(id, &r), E_OK);		CHECK(r.lfttim <= 40);
	EQ(td_ref_cyc(id, &d), E_OK);		CHECK(d.lfttim <= 40);
	EQ(tk_sta_cyc(id), E_OK);
	tk_del_cyc(id);

	c.cycatr = TA_HLNG | TA_STA;	c.cyctim = 100;	c.cycphs = TICK_MS;
	next_tick();
	CREATED(id, tk_cre_cyc(&c));
	next_tick();				/* now due at the next tick */
	EQ(tk_ref_cyc(id, &r), E_OK);		EQ(r.lfttim, 0);
	EQ(td_ref_cyc(id, &d), E_OK);		EQ(d.lfttim, 0);
	tk_del_cyc(id);
}

static void alarm_edges( void )
{
	T_CALM	c = { .almatr = TA_HLNG, .almhdr = (FP)on_time };
	T_RALM	r;
	TD_RALM	d;
	ID	id;

	fired = 0;
	CREATED(id, tk_cre_alm(&c));
	EQ(td_ref_alm(id, &d), E_OK);		EQ(d.lfttim, 0);	/* not started */
	EQ(tk_sta_alm(id, 0), E_OK);		EQ(fired, 1);
	next_tick();
	EQ(tk_sta_alm(id, TICK_MS), E_OK);
	next_tick();				/* now due at the next tick */
	EQ(tk_ref_alm(id, &r), E_OK);		EQ(r.lfttim, 0);
	EQ(td_ref_alm(id, &d), E_OK);		EQ(d.lfttim, 0);
	tk_del_alm(id);
}

#if NUM_COPROCESSOR > 0
static void quit( INT s, void *e )	{ tk_ext_tsk(); }
static void coprocessor_errors( void )
{
	T_COPREGS	regs;
	ID		plain, fpu;

	plain = spawn(quit, LOW_PRI, 0);
	fpu = spawn_atr(quit, HIGH_PRI, 0, TA_FPU);
	EQ(tk_get_cpr(plain, 0, &regs), E_PAR);
	EQ(tk_set_cpr(plain, 0, &regs), E_PAR);
	EQ(tk_del_tsk(fpu), E_OK);
	EQ(tk_get_cpr(fpu, 0, &regs), E_NOEXS);
	EQ(tk_set_cpr(fpu, 0, &regs), E_NOEXS);
	reap(plain);
}
#endif

const TEST tasks2_tests[] = {
	{ "mutex priority is recomputed on unlock", mutex_recompute },
	{ "priority change of a ceiling mutex waiter", mutex_waiter_priority },
	{ "exiting owner hands its mutex to a waiter", mutex_handover_on_exit },
	{ "polling a locked mutex", mutex_poll },
	{ "suspend and resume a waiting task", wait_suspend },
	{ "task exit with dispatch disabled", exit_with_dispatch_disabled },
	{ "system state in handlers and critical sections", system_state },
	{ "cyclic handler immediate start and phase", cyclic_start_and_phase },
	{ "alarm handler edge cases", alarm_edges },
#if NUM_COPROCESSOR > 0
	{ "coprocessor register errors", coprocessor_errors },
#endif
	{ NULL, NULL }
};
