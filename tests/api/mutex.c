/* Priority inheritance chains and ceiling rules */
#include "test.h"

static ID	m1, m2;
static volatile ER	r_high;

static PRI pri_of( ID t )
{
	T_RTSK	r = { 0 };

	tk_ref_tsk(t, &r);
	return r.tskpri;
}
#define MY_PRI	pri_of(TSK_SELF)

static void middle( INT stacd, void *exinf )	/* holds m2, wants m1 */
{
	tk_loc_mtx(m2, TMO_FEVR);
	tk_loc_mtx(m1, TMO_FEVR);
	trace('M');
	tk_unl_mtx(m1);
	tk_unl_mtx(m2);
	tk_ext_tsk();
}

static void want( INT tmout, void *exinf )	/* wants m2 */
{
	r_high = tk_loc_mtx(m2, tmout);
	if ( r_high == E_OK ) { trace('H'); tk_unl_mtx(m2); }
	tk_ext_tsk();
}

static void want_m1( INT stacd, void *exinf )
{
	if ( tk_loc_mtx(m1, TMO_FEVR) == E_OK ) { trace('1'); tk_unl_mtx(m1); }
	tk_ext_tsk();
}

static void create_pair( void )
{
	T_CMTX	c = { .mtxatr = TA_INHERIT };

	CREATED(m1, tk_cre_mtx(&c));
	CREATED(m2, tk_cre_mtx(&c));
}

static void chain( void )
{
	ID	mid, high;

	create_pair();
	tk_loc_mtx(m1, TMO_FEVR);
	mid = spawn(middle, 8, 0);
	EQ(MY_PRI, 8);
	high = spawn(want, HIGH_PRI, TMO_FEVR);
	EQ(pri_of(mid), HIGH_PRI);
	EQ(MY_PRI, HIGH_PRI);		/* inherited through two mutexes */
	tk_unl_mtx(m1);
	EQ(MY_PRI, TEST_PRI);
	TRACE_IS("MH");
	reap(mid);	reap(high);
	tk_del_mtx(m1);	tk_del_mtx(m2);
}

static void priority_drops( int how )
{
	ID	mid, high;

	create_pair();
	tk_loc_mtx(m1, TMO_FEVR);
	mid = spawn(middle, 8, 0);
	high = spawn(want, HIGH_PRI, how == 0 ? 3 * TICK_MS : TMO_FEVR);
	EQ(MY_PRI, HIGH_PRI);
	switch ( how ) {
	case 0:	tk_dly_tsk(5 * TICK_MS);	EQ(r_high, E_TMOUT);	break;
	case 1:	tk_rel_wai(high);		EQ(r_high, E_RLWAI);	break;
	default: tk_ter_tsk(high);		break;
	}
	EQ(pri_of(mid), 8);
	EQ(MY_PRI, 8);
	tk_unl_mtx(m1);
	EQ(MY_PRI, TEST_PRI);
	reap(mid);	reap(high);
	tk_del_mtx(m1);	tk_del_mtx(m2);
}

static void drop_on_timeout( void )	{ priority_drops(0); }
static void drop_on_release( void )	{ priority_drops(1); }
static void drop_on_terminate( void )	{ priority_drops(2); }

static void two_held( void )
{
	ID	a, b;

	create_pair();
	tk_loc_mtx(m1, TMO_FEVR);
	tk_loc_mtx(m2, TMO_FEVR);
	a = spawn(want_m1, 8, 0);
	b = spawn(want, HIGH_PRI, TMO_FEVR);
	EQ(MY_PRI, HIGH_PRI);
	tk_unl_mtx(m2);
	EQ(MY_PRI, 8);			/* m1 still has a waiter */
	TRACE_IS("H");
	tk_unl_mtx(m1);
	EQ(MY_PRI, TEST_PRI);
	TRACE_IS("H1");
	reap(a);	reap(b);
	tk_del_mtx(m1);	tk_del_mtx(m2);
}

static void base_priority_change( void )
{
	T_RTSK	r;
	ID	a;

	create_pair();
	tk_loc_mtx(m1, TMO_FEVR);
	a = spawn(want_m1, HIGH_PRI, 0);
	EQ(tk_chg_pri(TSK_SELF, 20), E_OK);
	tk_ref_tsk(TSK_SELF, &r);
	EQ(r.tskpri, HIGH_PRI);		/* keeps the inherited priority */
	EQ(r.tskbpri, 20);
	tk_unl_mtx(m1);
	EQ(MY_PRI, 20);
	tk_chg_pri(TSK_SELF, TEST_PRI);
	reap(a);
	tk_del_mtx(m1);	tk_del_mtx(m2);
}

static void ceiling_violations( void )
{
	T_CMTX	c = { .mtxatr = TA_CEILING, .ceilpri = TEST_PRI + 1 };

	CREATED(m1, tk_cre_mtx(&c));
	EQ(tk_loc_mtx(m1, TMO_POL), E_ILUSE);	/* base priority above ceiling */
	tk_del_mtx(m1);

	c.ceilpri = HIGH_PRI;
	CREATED(m1, tk_cre_mtx(&c));
	tk_loc_mtx(m1, TMO_POL);
	EQ(tk_chg_pri(TSK_SELF, HIGH_PRI - 1), E_ILUSE);
	tk_unl_mtx(m1);
	tk_del_mtx(m1);
}

static void deleting_restores( void )
{
	ID	a;

	create_pair();
	tk_loc_mtx(m1, TMO_FEVR);
	a = spawn(want_m1, HIGH_PRI, 0);
	EQ(tk_del_mtx(m1), E_OK);
	EQ(MY_PRI, TEST_PRI);
	reap(a);
	tk_del_mtx(m2);
}

const TEST mutex_tests[] = {
	{ "inheritance chain", chain },
	{ "inherited priority drops on timeout", drop_on_timeout },
	{ "inherited priority drops on forced release", drop_on_release },
	{ "inherited priority drops on termination", drop_on_terminate },
	{ "two inheritance mutexes held", two_held },
	{ "base priority change while inheriting", base_priority_change },
	{ "ceiling violations", ceiling_violations },
	{ "deleting a mutex restores priority", deleting_restores },
	{ NULL, NULL }
};
