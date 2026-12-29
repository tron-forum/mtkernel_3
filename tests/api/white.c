/*
 * White-box tests: code that no system call can reach, because it is an
 * internal service or guards a state that a healthy kernel never enters.
 * The kernel port replaces these with tests of its own internals.
 */
#include "core.h"
#include <limits.h>
#include "kernel.h"
#include "task.h"
#include "wait.h"
#include "klock.h"
#include "timer.h"

/* The lock of a fixed pool (rust/kernel/src/mempfix.rs) */
IMPORT OBJLOCK *knl_mpf_objlock( ID mpfid );

static volatile ER	got;

static void internal_allocator( void )
{
	UB	*p, *q;
	int	i;

	CHECK(knl_Imalloc(0) == NULL);
	CHECK(knl_Imalloc(INT_MAX) == NULL);	/* cannot be rounded up */
	CHECK(knl_Icalloc(0x10000, 0x10000) == NULL);	/* size overflows */
	p = knl_Imalloc(1);		CHECK(p != NULL);	knl_Ifree(p);

	p = knl_Icalloc(8, 4);		CHECK(p != NULL);
	for ( i = 0; i < 32; i++ ) EQ(p[i], 0);
	CHECK(knl_Icalloc(1, 0x100000) == NULL);

	for ( i = 0; i < 32; i++ ) p[i] = i;
	q = knl_Irealloc(p, 64);	CHECK(q != NULL);
	for ( i = 0; i < 32; i++ ) EQ(q[i], i);
	q = knl_Irealloc(q, 16);	CHECK(q != NULL);	EQ(q[15], 15);
	CHECK(knl_Irealloc(q, 0x100000) == NULL);	/* q stays valid */
	CHECK(knl_Irealloc(q, 0) == NULL);		/* frees q */
	p = knl_Irealloc(NULL, 8);	CHECK(p != NULL);	knl_Ifree(p);
}

static OBJLOCK	lock;
static void contender( INT s, void *e )
{
	knl_LockOBJ(&lock);
	trace('c');
	knl_UnlockOBJ(&lock);
	tk_ext_tsk();
}

static void object_lock_contention( void )
{
	ID	t;

	knl_InitOBJLOCK(&lock);
	knl_LockOBJ(&lock);
	t = spawn(contender, HIGH_PRI, 0);
	TRACE_IS("");
	knl_UnlockOBJ(&lock);
	TRACE_IS("c");
	reap(t);
}

/* A task waiting for a lock still counts as READY. Calls that move it in the
   ready queue take it out of the lock's queue, and it must try again. */
static void lock_wait_disturbed( void )
{
	ID	t;

	knl_InitOBJLOCK(&lock);

	/* suspended: it gets the lock only once resumed */
	trace_reset();
	knl_LockOBJ(&lock);
	t = spawn(contender, HIGH_PRI, 0);
	EQ(tk_sus_tsk(t), E_OK);
	knl_UnlockOBJ(&lock);
	TRACE_IS("");
	EQ(tk_rsm_tsk(t), E_OK);
	TRACE_IS("c");
	reap(t);

	/* priority changed: it asks for the lock again */
	trace_reset();
	knl_LockOBJ(&lock);
	t = spawn(contender, HIGH_PRI, 0);
	EQ(tk_chg_pri(t, HIGH_PRI - 1), E_OK);
	TRACE_IS("");			/* the holder still runs first */
	knl_UnlockOBJ(&lock);
	TRACE_IS("c");
	reap(t);

	/* terminated: the lock is left free */
	trace_reset();
	knl_LockOBJ(&lock);
	t = spawn(contender, HIGH_PRI, 0);
	EQ(tk_ter_tsk(t), E_OK);
	knl_UnlockOBJ(&lock);
	TRACE_IS("");
	EQ(tk_del_tsk(t), E_OK);
	knl_LockOBJ(&lock);
	knl_UnlockOBJ(&lock);
}

static void locked_fixed_pool( void )
{
	T_CMPF	c = { .mpfatr = TA_RNG0, .mpfcnt = 2, .blfsz = 16 };
	TD_RMPF	r;
	void	*p;
	ID	id;

	CREATED(id, tk_cre_mpf(&c));
	EQ(tk_get_mpf(id, &p, TMO_POL), E_OK);
	EQ(tk_rel_mpf(id, (B*)p + 1), E_PAR);	/* not the start of a block */
	knl_LockOBJ(knl_mpf_objlock(id));
	EQ(td_ref_mpf(id, &r), E_CTX);
	knl_UnlockOBJ(knl_mpf_objlock(id));
	tk_del_mpf(id);
}

static void sleeper( INT s, void *e )	{ got = tk_slp_tsk(TMO_FEVR); tk_ext_tsk(); }

/* Counters at their limit and task states that should be impossible */
static void guarded_states( void )
{
	ID	t = spawn(sleeper, LOW_PRI, 0);
	TCB	*tcb = get_tcb(t);
	UINT	imask, state;

	tk_dly_tsk(TICK_MS);			/* now asleep */

	tcb->wupcnt = INT_MAX;
	tk_rel_wai(t);	tk_ter_tsk(t);	tk_sta_tsk(t, 0);	/* clears wupcnt */
	tcb->suscnt = INT_MAX;
	EQ(tk_sus_tsk(t), E_QOVR);
	tcb->suscnt = 0;
	tcb->wupcnt = INT_MAX;
	EQ(tk_wup_tsk(t), E_QOVR);
	tcb->wupcnt = 0;

	DI(imask);
	state = tcb->state;
	tcb->state = 0x40;			/* no such state */
	EQ(tk_rsm_tsk(t), E_SYS);
	EQ(tk_frsm_tsk(t), E_SYS);
	tcb->state = state;
	tcb->klocked = TRUE;			/* holds a kernel object lock */
	EQ(tk_ter_tsk(t), E_OBJ);
	tcb->klocked = FALSE;
	EI(imask);
	reap(t);
}

/* A task suspended just before it starts to wait must become WAIT-SUSPEND */
static void wait_while_suspended( void )
{
	UINT	imask;

	DI(imask);
	knl_ctxtsk->state = TS_SUSPEND;
	knl_make_wait(10, 0);
	EQ(knl_ctxtsk->state, TS_WAITSUS);
	knl_timer_delete(&knl_ctxtsk->wtmeb);

	knl_ctxtsk->state = TS_SUSPEND;
	knl_make_wait_reltim(10, 0);
	EQ(knl_ctxtsk->state, TS_WAITSUS);
	knl_timer_delete(&knl_ctxtsk->wtmeb);
	knl_ctxtsk->state = TS_READY;
	EI(imask);
}

static void release_with_error( void )
{
	ID	t;

	got = 1;
	t = spawn(sleeper, HIGH_PRI, 0);
	BEGIN_CRITICAL_SECTION;
	knl_wait_release_ok_ercd(get_tcb(t), E_IO);
	END_CRITICAL_SECTION;
	EQ(got, E_IO);
	reap(t);
}

/* Every task starts in system mode, so user time is never charged otherwise */
static void user_loop( INT s, void *e )
{
	SYSTIM	a, b;

	tk_get_otm(&a);
	do { tk_get_otm(&b); } while ( b.lo - a.lo < 100 );
	tk_slp_tsk(TMO_FEVR);		/* exiting would clear the times */
	tk_ext_tsk();
}

static void user_time( void )
{
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG3, .task = (FP)user_loop, .itskpri = HIGH_PRI, .stksz = 1024 };
	TD_ITSK	it;
	ID	t;

	CREATED(t, tk_cre_tsk(&c));
	get_tcb(t)->isysmode = 0;
	get_tcb(t)->sysmode = 0;
	EQ(tk_sta_tsk(t, 0), E_OK);		/* runs until it sleeps */
	EQ(td_inf_tsk(t, &it, TRUE), E_OK);	CHECK(it.utime > 0);
	EQ(td_inf_tsk(t, &it, FALSE), E_OK);	EQ(it.utime, 0);	/* cleared */
	reap(t);
}

const TEST white_tests[] = {
	{ "internal memory allocator", internal_allocator },
	{ "object lock contention", object_lock_contention },
	{ "lock waiter suspended, moved and terminated", lock_wait_disturbed },
	{ "fixed pool referenced while locked", locked_fixed_pool },
	{ "overflow counters and invalid task states", guarded_states },
	{ "wait entered by a suspended task", wait_while_suspended },
	{ "wait released with an error code", release_with_error },
	{ "user time of a task in user mode", user_time },
	{ NULL, NULL }
};
