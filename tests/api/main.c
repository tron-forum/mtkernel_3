#include "test.h"
#include "board.h"

static int	failures;	/* in the current test */
static char	log_[64];
static int	log_n;

void test_fail( const char *file, int line, const char *expr, long got, long want )
{
	failures++;
	tm_printf((UB*)"# %s:%d: %s: got %d, want %d\n", file, line, expr, (INT)got, (INT)want);
}

void trace( char c )
{
	UINT	imask;

	DI(imask);
	if ( log_n < (int)sizeof(log_) - 1 ) log_[log_n++] = c;
	EI(imask);
}

void trace_reset( void )
{
	log_n = 0;
}

void trace_is( const char *file, int line, const char *want )
{
	int	i;

	for ( i = 0; i < log_n && want[i] == log_[i]; i++ );
	if ( i != log_n || want[i] != '\0' ) {
		log_[log_n] = '\0';
		failures++;
		tm_printf((UB*)"# %s:%d: order: got \"%s\", want \"%s\"\n", file, line, log_, want);
	}
}

ID spawn( void (*fn)(INT, void*), PRI pri, INT stacd )
{
	return spawn_atr(fn, pri, stacd, 0);
}

ID spawn_atr( void (*fn)(INT, void*), PRI pri, INT stacd, ATR atr )
{
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0 | atr, .task = (FP)fn, .itskpri = pri, .stksz = 1024 };
	ID	id;

	CREATED(id, tk_cre_tsk(&c));
	EQ(tk_sta_tsk(id, stacd), E_OK);
	return id;
}

void reap( ID tskid )
{
	tk_ter_tsk(tskid);	/* E_OBJ if already dormant */
	EQ(tk_del_tsk(tskid), E_OK);
}

#if FINISH_FATAL
/*
 * tk_ext_tsk() in a handler is fatal: it reports and spins for ever. It can
 * only be tested as the very last thing; the console sees the report and
 * ends the run.
 */
static void exit_in_handler( void *exinf )	{ tk_ext_tsk(); }

static void finish_in_handler( void )
{
	T_CALM	c = { .almatr = TA_HLNG, .almhdr = (FP)exit_in_handler };

	board_expect = "tk_ext_tsk was called in the task independent";
	tk_sta_alm(tk_cre_alm(&c), 0);
	tm_printf((UB*)"# tk_ext_tsk returned in a handler\n");
	board_exit(1);
}
#endif

/* Overrides the weak usermain() of the kernel */
EXPORT INT usermain( void )
{
	const TEST	*suites[] = { task_tests, sync_tests, memory_tests, time_tests, system_tests,
		blocking_tests, queue_tests, mutex_tests, error_tests, device_tests,
		lib_tests, abi_tests, fpu_tests, rendezvous_tests, debug_tests,
		stale_tests, waitq_tests, create_tests,
		tasks2_tests, white_tests,
		rdv2_tests, devio_tests,
		name_tests, power_tests,
		syslib_tests };
	const TEST	*t;
	int		i, total = 0, failed = 0;

	tk_chg_pri(TSK_SELF, TEST_PRI);

	for ( i = 0; i < (int)(sizeof(suites)/sizeof(suites[0])); i++ ) {
		for ( t = suites[i]; t->name != NULL; t++ ) {
			tm_printf((UB*)"# run %s\n", t->name);
			failures = 0;
			trace_reset();
			t->fn();
			total++;
			if ( failures ) failed++;
			tm_printf((UB*)"%s %d - %s\n", failures ? "not ok" : "ok", total, t->name);
		}
	}
	tm_printf((UB*)"1..%d\n# %d passed, %d failed\n", total, total - failed, failed);
	board_status = failed ? 1 : 0;
#if FINISH_FATAL
	finish_in_handler();		/* never returns */
#endif
	return 0;			/* the kernel shuts down */
}
