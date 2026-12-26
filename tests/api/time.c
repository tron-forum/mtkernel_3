/* System time, delays, timeouts, cyclic and alarm handlers, interrupts */
#include "test.h"

static volatile int	count;
static volatile ID	target;

static UW now( void )
{
	SYSTIM	t;

	tk_get_otm(&t);
	return t.lo;
}

static void delay_and_timeout( void )
{
	UW	t0 = now(), dt;

	EQ(tk_dly_tsk(5 * TICK_MS), E_OK);
	dt = now() - t0;
	CHECK(dt >= 5 * TICK_MS && dt <= 7 * TICK_MS);
	t0 = now();
	EQ(tk_slp_tsk(3 * TICK_MS), E_TMOUT);
	dt = now() - t0;
	CHECK(dt >= 3 * TICK_MS && dt <= 5 * TICK_MS);
}

static void system_time( void )
{
	SYSTIM	set = { .hi = 1, .lo = 0 }, get;

	EQ(tk_set_tim(&set), E_OK);
	EQ(tk_dly_tsk(2 * TICK_MS), E_OK);
	EQ(tk_get_tim(&get), E_OK);
	EQ(get.hi, 1);
	CHECK(get.lo >= 2 * TICK_MS && get.lo <= 4 * TICK_MS);
}

static void cyc_handler( void *exinf )	{ count++; }

static void cyclic( void )
{
	T_CCYC	c = { .cycatr = TA_HLNG, .cychdr = (FP)cyc_handler, .cyctim = 2 * TICK_MS };
	T_RCYC	r;
	ID	id;
	int	n;

	count = 0;
	CREATED(id, tk_cre_cyc(&c));
	tk_dly_tsk(5 * TICK_MS);
	EQ(count, 0);				/* created stopped */
	EQ(tk_sta_cyc(id), E_OK);
	EQ(tk_ref_cyc(id, &r), E_OK);	EQ(r.cycstat, TCYC_STA);
	tk_dly_tsk(20 * TICK_MS);
	n = count;
	CHECK(n >= 9 && n <= 11);
	EQ(tk_stp_cyc(id), E_OK);
	n = count;
	tk_dly_tsk(5 * TICK_MS);
	EQ(count, n);
	EQ(tk_del_cyc(id), E_OK);
}

static void alm_handler( void *exinf )	{ count++; tk_wup_tsk(target); }

static void alarm( void )
{
	T_CALM	c = { .almatr = TA_HLNG, .almhdr = (FP)alm_handler };
	T_RALM	r;
	ID	id;

	count = 0;
	target = tk_get_tid();
	CREATED(id, tk_cre_alm(&c));
	EQ(tk_sta_alm(id, 3 * TICK_MS), E_OK);
	EQ(tk_slp_tsk(20 * TICK_MS), E_OK);	/* woken by the handler */
	EQ(count, 1);
	tk_dly_tsk(10 * TICK_MS);
	EQ(count, 1);				/* fires once */
	EQ(tk_ref_alm(id, &r), E_OK);	EQ(r.almstat, TALM_STP);
	EQ(tk_sta_alm(id, 3 * TICK_MS), E_OK);
	EQ(tk_stp_alm(id), E_OK);
	tk_dly_tsk(5 * TICK_MS);
	EQ(count, 1);
	EQ(tk_del_alm(id), E_OK);
}

#define TEST_IRQ	5
static volatile ER	in_handler_wait;

static void irq_handler( UINT intno )
{
	count++;
	in_handler_wait = tk_slp_tsk(TMO_FEVR);	/* waiting is illegal here */
	tk_wup_tsk(target);
	trace('i');
}

static void irq_waiter( INT stacd, void *exinf )
{
	tk_slp_tsk(TMO_FEVR);
	trace('t');
	tk_ext_tsk();
}

static void interrupt( void )
{
	T_DINT	d = { .intatr = TA_HLNG, .inthdr = (FP)irq_handler };
	ID	a;

	count = 0;
	EQ(tk_def_int(TEST_IRQ, &d), E_OK);
	EnableInt(TEST_IRQ, 5);
	a = spawn(irq_waiter, HIGH_PRI, 0);
	target = a;
	*(_UW*)0xE000E200 = 1U << TEST_IRQ;	/* NVIC set-pending */
	__asm__ volatile("dsb; isb");
	EQ(count, 1);
	EQ(in_handler_wait, E_CTX);
	TRACE_IS("it");				/* dispatch waits for handler to end */
	DisableInt(TEST_IRQ);
	EQ(tk_def_int(TEST_IRQ, NULL), E_OK);
	reap(a);
}

const TEST time_tests[] = {
	{ "delay and timeout", delay_and_timeout },
	{ "system time", system_time },
	{ "cyclic handler", cyclic },
	{ "alarm handler", alarm },
	{ "interrupt handler", interrupt },
	{ NULL, NULL }
};
