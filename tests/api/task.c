/* Task management, task synchronization and scheduling */
#include "test.h"

static void mark( INT stacd, void *exinf )	{ trace((char)stacd); tk_ext_tsk(); }

static volatile ER	slp_result;
static void sleeper( INT stacd, void *exinf )
{
	slp_result = tk_slp_tsk(TMO_FEVR);
	trace('w');
	tk_ext_tsk();
}

static void lifecycle( void )
{
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)mark, .itskpri = HIGH_PRI, .stksz = 1024 };
	T_RTSK	r;
	ID	id;

	CREATED(id, tk_cre_tsk(&c));
	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskstat, TTS_DMT);
	EQ(tk_sta_tsk(id, 'a'), E_OK);	trace('m');
	TRACE_IS("am");			/* higher priority ran first */
	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskstat, TTS_DMT);
	EQ(tk_del_tsk(id), E_OK);
	EQ(tk_ref_tsk(id, &r), E_NOEXS);
}

/*
 * Regression: tk_ext_tsk() writes the next start frame at the top of the stack
 * it is still running on. With too small a DORMANT_STACK_SIZE this hard faults.
 */
static void restart_after_exit( void )
{
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)mark, .itskpri = HIGH_PRI, .stksz = 1024 };
	ID	id;

	CREATED(id, tk_cre_tsk(&c));
	EQ(tk_sta_tsk(id, 'a'), E_OK);
	EQ(tk_sta_tsk(id, 'b'), E_OK);
	TRACE_IS("ab");
	EQ(tk_del_tsk(id), E_OK);
}

static void errors( void )
{
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)mark, .itskpri = 0, .stksz = 1024 };
	ID	id;

	EQ(tk_cre_tsk(&c), E_PAR);			/* priority 0 */
	EQ(tk_sta_tsk(-1, 0), E_ID);
	EQ(tk_sta_tsk(tk_get_tid(), 0), E_OBJ);		/* self */
	id = spawn(sleeper, HIGH_PRI, 0);
	EQ(tk_sta_tsk(id, 0), E_OBJ);			/* not dormant */
	EQ(tk_del_tsk(id), E_OBJ);
	reap(id);
}

static void priority_order( void )
{
	ID	a = spawn(mark, LOW_PRI, 'l'), b = spawn(mark, LOW_PRI - 1, 'h');

	TRACE_IS("");		/* neither preempts the test */
	tk_dly_tsk(TICK_MS);
	TRACE_IS("hl");
	reap(a);		reap(b);
}

static void sleep_wakeup( void )
{
	T_RTSK	r;
	ID	id = spawn(sleeper, HIGH_PRI, 0);

	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskstat, TTS_WAI);	EQ(r.tskwait, TTW_SLP);
	EQ(tk_wup_tsk(id), E_OK);
	TRACE_IS("w");
	EQ(slp_result, E_OK);
	reap(id);

	/* queued wake-ups for the current task */
	EQ(tk_slp_tsk(TMO_POL), E_TMOUT);
	EQ(tk_wup_tsk(tk_get_tid()), E_OBJ);	/* not allowed on self */
}

static void wup_queue_body( INT stacd, void *exinf )
{
	tk_dly_tsk(3 * TICK_MS);
	EQ(tk_slp_tsk(TMO_POL), E_OK);		/* consumes one of the three */
	EQ(tk_can_wup(TSK_SELF), 2);		/* returns and clears the rest */
	EQ(tk_slp_tsk(TMO_POL), E_TMOUT);
	trace('d');
	tk_ext_tsk();
}

static void wakeup_queueing( void )
{
	ID	id = spawn(wup_queue_body, HIGH_PRI, 0);

	/* the task is in a delay, so all three are queued */
	EQ(tk_wup_tsk(id), E_OK);
	EQ(tk_wup_tsk(id), E_OK);
	EQ(tk_wup_tsk(id), E_OK);
	tk_dly_tsk(5 * TICK_MS);
	TRACE_IS("d");
	reap(id);
}

static void release_wait( void )
{
	ID	id = spawn(sleeper, HIGH_PRI, 0);

	EQ(tk_rel_wai(id), E_OK);
	EQ(slp_result, E_RLWAI);
	EQ(tk_rel_wai(id), E_OBJ);		/* no longer waiting */
	reap(id);
}

static void suspend_resume( void )
{
	T_RTSK	r;
	ID	id = spawn(mark, LOW_PRI, 's');

	EQ(tk_sus_tsk(id), E_OK);
	EQ(tk_sus_tsk(id), E_OK);		/* nests */
	tk_dly_tsk(TICK_MS);
	TRACE_IS("");
	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskstat, TTS_SUS);	EQ(r.suscnt, 2);
	EQ(tk_rsm_tsk(id), E_OK);
	tk_dly_tsk(TICK_MS);
	TRACE_IS("");
	EQ(tk_rsm_tsk(id), E_OK);
	tk_dly_tsk(TICK_MS);
	TRACE_IS("s");
	reap(id);

	id = spawn(mark, LOW_PRI, 'f');
	tk_sus_tsk(id);			tk_sus_tsk(id);
	EQ(tk_frsm_tsk(id), E_OK);		/* clears every level */
	tk_dly_tsk(TICK_MS);
	TRACE_IS("sf");
	EQ(tk_rsm_tsk(id), E_OBJ);
	reap(id);
}

static void terminate( void )
{
	T_RTSK	r;
	ID	id = spawn(sleeper, HIGH_PRI, 0);

	EQ(tk_ter_tsk(id), E_OK);
	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskstat, TTS_DMT);
	EQ(tk_ter_tsk(id), E_OBJ);
	TRACE_IS("");			/* it never returned from the sleep */
	EQ(tk_del_tsk(id), E_OK);
}

static void change_priority( void )
{
	T_RTSK	r;
	ID	id = spawn(mark, LOW_PRI, 'c');

	EQ(tk_chg_pri(id, HIGH_PRI), E_OK);	trace('m');
	TRACE_IS("cm");				/* raised task preempts at once */
	reap(id);

	id = spawn(sleeper, HIGH_PRI, 0);
	EQ(tk_chg_pri(id, LOW_PRI), E_OK);
	EQ(tk_ref_tsk(id, &r), E_OK);	EQ(r.tskpri, LOW_PRI);	EQ(r.tskbpri, LOW_PRI);
	reap(id);
}

static void rotate_and_dispatch_disable( void )
{
	ID	a, b;

	a = spawn(mark, TEST_PRI, 'a');		/* same priority: queued behind us */
	TRACE_IS("");
	EQ(tk_rot_rdq(TPRI_RUN), E_OK);
	TRACE_IS("a");
	reap(a);

	EQ(tk_dis_dsp(), E_OK);
	b = spawn(mark, HIGH_PRI, 'b');
	TRACE_IS("a");				/* held off */
	EQ(tk_slp_tsk(TMO_FEVR), E_CTX);	/* cannot wait while disabled */
	EQ(tk_ena_dsp(), E_OK);
	TRACE_IS("ab");
	reap(b);
}

const TEST task_tests[] = {
	{ "task lifecycle", lifecycle },
	{ "task errors", errors },
	{ "priority order", priority_order },
	{ "sleep and wakeup", sleep_wakeup },
	{ "wakeup queueing", wakeup_queueing },
	{ "release wait", release_wait },
	{ "suspend and resume", suspend_resume },
	{ "terminate", terminate },
	{ "change priority", change_priority },
	{ "rotate ready queue, disable dispatch", rotate_and_dispatch_disable },
	{ "restart a task after it exits", restart_after_exit },
	{ NULL, NULL }
};
