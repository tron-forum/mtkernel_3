/* Power management: tk_set_pow() and the dispatcher's use of low_pow() */
#include "core.h"
#include <sys/sysdef.h>

#if TK_SUPPORT_LOWPOWER

/* Counted by the board stubs in common/glue.c */
extern volatile UINT	low_pow_calls, off_pow_calls;

static void suspend( void )
{
	UINT	before = off_pow_calls;

	EQ(tk_set_pow(TPW_DOSUSPEND), E_OK);
	EQ(off_pow_calls, before + 1);
}

/* Nothing else is ready while this task sleeps, so the dispatcher idles */
static UINT low_pow_calls_while_idle( void )
{
	UINT	before = low_pow_calls;

	EQ(tk_dly_tsk(3 * TICK_MS), E_OK);
	return low_pow_calls - before;
}

static void idle( void )
{
	CHECK(low_pow_calls_while_idle() > 0);
	EQ(tk_set_pow(TPW_DISLOWPOW), E_OK);
	EQ(tk_set_pow(TPW_DISLOWPOW), E_OK);
	EQ(low_pow_calls_while_idle(), 0);
	/* it takes as many enables as there were disables */
	EQ(tk_set_pow(TPW_ENALOWPOW), E_OK);
	EQ(low_pow_calls_while_idle(), 0);
	EQ(tk_set_pow(TPW_ENALOWPOW), E_OK);
	CHECK(low_pow_calls_while_idle() > 0);
}

static void in_task_independent( void )
{
	EQ(tk_set_pow(TPW_DISLOWPOW), E_CTX);
}

static void limits( void )
{
	INT	i, failed = 0;

	EQ(tk_set_pow(TPW_ENALOWPOW), E_OBJ);	/* not disabled */
	for ( i = 0; i < LOWPOW_LIMIT; i++ ) {
		if ( tk_set_pow(TPW_DISLOWPOW) != E_OK ) failed++;
	}
	EQ(tk_set_pow(TPW_DISLOWPOW), E_QOVR);
	for ( i = 0; i < LOWPOW_LIMIT; i++ ) {
		if ( tk_set_pow(TPW_ENALOWPOW) != E_OK ) failed++;
	}
	EQ(failed, 0);
	EQ(tk_set_pow(TPW_ENALOWPOW), E_OBJ);

	EQ(tk_set_pow(0), E_PAR);
	EQ(tk_set_pow(TPW_ENALOWPOW + 1), E_PAR);
	in_handler(in_task_independent);
}

const TEST power_tests[] = {
	{ "suspend", suspend },
	{ "low-power mode while idle", idle },
	{ "power management limits and errors", limits },
	{ NULL, NULL }
};

#else
const TEST power_tests[] = { { NULL, NULL } };
#endif
