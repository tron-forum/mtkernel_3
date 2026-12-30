/* The system library: locks, memory allocation, interrupt control and waits */
#include "test.h"
#include <tk/syslib.h>

/* ---- FastLock ---- */

static FastLock		flock_;
static FastMLock	mlock_;

static void flock_user( INT stacd, void *exinf )
{
	Lock(&flock_);
	trace('0' + stacd);
	Unlock(&flock_);
	tk_ext_tsk();
}

static void fast_lock( void )
{
	ID	a, b, c;

	EQ(CreateLock(&flock_, (CONST UB*)"test"), E_OK);
	CHECK(flock_.id > 0 && flock_.name != NULL);

	/* Free: no waiting */
	Lock(&flock_);
	Unlock(&flock_);
	Lock(&flock_);
	Unlock(&flock_);

	/* Held: others wait, and get it in priority order */
	Lock(&flock_);
	a = spawn(flock_user, HIGH_PRI + 1, 2);
	b = spawn(flock_user, HIGH_PRI, 1);
	c = spawn(flock_user, HIGH_PRI + 2, 3);
	trace('h');
	Unlock(&flock_);
	TRACE_IS("h123");
	reap(a);	reap(b);	reap(c);

	DeleteLock(&flock_);
	EQ(flock_.id, 0);
	DeleteLock(&flock_);		/* again: nothing happens */
}

static void fast_lock_without_semaphores( void )
{
	T_CSEM	cs = { .sematr = TA_TFIFO, .maxsem = 1 };
	ID	ids[128];
	int	n = 0;

	while ( n < 128 && (ids[n] = tk_cre_sem(&cs)) > 0 ) n++;
	EQ(CreateLock(&flock_, (CONST UB*)"none"), E_LIMIT);
	while ( n > 0 ) EQ(tk_del_sem(ids[--n]), E_OK);
}

/* ---- FastMLock ---- */

static void mlock_user( INT stacd, void *exinf )
{
	EQ(MLock(&mlock_, stacd), E_OK);
	trace('0' + stacd % 10);
	EQ(MUnlock(&mlock_, stacd), E_OK);
	tk_ext_tsk();
}

static void multi_lock( void )
{
	ID	a, b;

	EQ(CreateMLock(&mlock_, (CONST UB*)"test"), E_OK);
	CHECK(mlock_.id > 0 && mlock_.flg == 0 && mlock_.wai == 0);

	/* Numbers are separate locks */
	EQ(MLock(&mlock_, 0), E_OK);
	EQ(MLock(&mlock_, 31), E_OK);
	EQ(mlock_.flg, 0x80000001u);
	EQ(MLockTmo(&mlock_, 0, TMO_POL), E_TMOUT);
	EQ(MLockTmo(&mlock_, 31, 2 * TICK_MS), E_TMOUT);
	EQ(mlock_.wai, 0);

	a = spawn(mlock_user, HIGH_PRI, 0);
	b = spawn(mlock_user, HIGH_PRI, 31);
	EQ(mlock_.wai, 2);
	trace('h');
	EQ(MUnlock(&mlock_, 31), E_OK);	/* wakes only the task after 31 */
	trace('i');
	EQ(MUnlock(&mlock_, 0), E_OK);
	TRACE_IS("h1i0");
	EQ(mlock_.flg, 0);
	reap(a);	reap(b);

	EQ(DeleteMLock(&mlock_), E_OK);
	EQ(mlock_.id, 0);
	EQ(DeleteMLock(&mlock_), E_PAR);

	/* The flag behind it gone already */
	EQ(CreateMLock(&mlock_, (CONST UB*)"test"), E_OK);
	EQ(tk_del_flg(mlock_.id), E_OK);
	EQ(DeleteMLock(&mlock_), E_NOEXS);
	CHECK(mlock_.id > 0);
}

static void multi_lock_without_flags( void )
{
	T_CFLG	cf = { .flgatr = TA_TFIFO };
	ID	ids[128];
	int	n = 0;

	while ( n < 128 && (ids[n] = tk_cre_flg(&cf)) > 0 ) n++;
	EQ(CreateMLock(&mlock_, (CONST UB*)"none"), E_LIMIT);
	while ( n > 0 ) EQ(tk_del_flg(ids[--n]), E_OK);
}

/* ---- Memory ---- */

#if TK_SUPPORT_MEMLIB
static void allocation( void )
{
	UB	*p, *q;
	int	i, bad = 0;

	p = Kmalloc(40);
	CHECK(p != NULL);
	for ( i = 0; i < 40; i++ ) p[i] = i + 1;
	q = Krealloc(p, 200);
	CHECK(q != NULL);
	for ( i = 0; i < 40; i++ ) bad += (q[i] != i + 1);
	EQ(bad, 0);
	Kfree(q);

	p = Kcalloc(10, 8);
	CHECK(p != NULL);
	for ( i = 0; i < 80; i++ ) bad += (p[i] != 0);
	EQ(bad, 0);
	Kfree(p);
}
#endif

/* ---- Interrupt control ---- */

static void interrupt_mask( void )
{
	UINT	outer, inner;

	DI(outer);
	CHECK(!isDI(outer));
	DI(inner);
	CHECK(isDI(inner));
	EI(inner);		/* still masked, as before the inner DI */
	DI(inner);
	CHECK(isDI(inner));
	EI(outer);
	DI(outer);
	CHECK(!isDI(outer));
	EI(outer);

	SetCpuIntLevel(INTLEVEL_DI);
	EQ(GetCpuIntLevel(), INTLEVEL_DI);
	SetCpuIntLevel(3);
	EQ(GetCpuIntLevel(), 3);
	SetCpuIntLevel(INTLEVEL_EI);
	EQ(GetCpuIntLevel(), INTLEVEL_EI);
}

static volatile INT	hits;
static void count_irq( UINT intno )
{
	arch_irq_clear(intno);
	hits++;
}

static void interrupt_control( void )
{
	T_DINT	d = { .intatr = TA_HLNG, .inthdr = (FP)count_irq };

	hits = 0;
	EQ(tk_def_int(ARCH_IRQ_1, &d), E_OK);
	EnableInt(ARCH_IRQ_1, 5);
	arch_irq_trigger(ARCH_IRQ_1);
	EQ(hits, 1);
	CHECK(!CheckInt(ARCH_IRQ_1));
	EndOfInt(ARCH_IRQ_1);
	SetIntMode(ARCH_IRQ_1, 0);	/* the default on both chips */

	/* Held back by the mask level, taken when it allows */
	SetCpuIntLevel(3);
	arch_irq_trigger(ARCH_IRQ_1);
	EQ(hits, 1);
	CHECK(CheckInt(ARCH_IRQ_1));
	SetCpuIntLevel(INTLEVEL_EI);
	__asm__ volatile("nop; nop; nop; nop");
	EQ(hits, 2);

	/* Disabled: stays pending until cleared */
	DisableInt(ARCH_IRQ_1);
	arch_irq_trigger(ARCH_IRQ_1);
	EQ(hits, 2);
	CHECK(CheckInt(ARCH_IRQ_1));
	arch_irq_clear(ARCH_IRQ_1);
	ClearInt(ARCH_IRQ_1);
	CHECK(!CheckInt(ARCH_IRQ_1));
	EnableInt(ARCH_IRQ_1, 5);
	EQ(hits, 2);
	DisableInt(ARCH_IRQ_1);

	/* Numbers that name no interrupt are ignored */
	DisableInt(199);
	ClearInt(199);
	CHECK(!CheckInt(199));
	EQ(tk_def_int(ARCH_IRQ_1, NULL), E_OK);
}

/* ---- Waits ---- */

static void busy_waits( void )
{
	SYSTIM	a, b;
	int	i;

	/* 100 ms in pieces, measured by the system clock */
	tk_dly_tsk(TICK_MS);
	tk_get_otm(&a);
	for ( i = 0; i < 20; i++ ) WaitUsec(5000);
	tk_get_otm(&b);
	CHECK(b.lo - a.lo >= 90 && b.lo - a.lo <= 130);

	tk_get_otm(&a);
	for ( i = 0; i < 20; i++ ) WaitNsec(5000000);
	tk_get_otm(&b);
	CHECK(b.lo - a.lo >= 90 && b.lo - a.lo <= 130);
	/* Waits of more than a few milliseconds at a time */
	tk_get_otm(&a);
	for ( i = 0; i < 4; i++ ) WaitUsec(25000);
	tk_get_otm(&b);
	CHECK(b.lo - a.lo >= 90 && b.lo - a.lo <= 130);

	tk_get_otm(&a);
	for ( i = 0; i < 16; i++ ) WaitUsec(6000);
	tk_get_otm(&b);
	CHECK(b.lo - a.lo >= 80 && b.lo - a.lo <= 120);

	tk_get_otm(&a);
	for ( i = 0; i < 4; i++ ) WaitNsec(25000000);
	tk_get_otm(&b);
	CHECK(b.lo - a.lo >= 90 && b.lo - a.lo <= 130);
	WaitUsec(0);
	WaitNsec(0);
}

const TEST syslib_tests[] = {
	{ "fast lock", fast_lock },
	{ "fast lock with no semaphore free", fast_lock_without_semaphores },
	{ "multi lock", multi_lock },
	{ "multi lock with no event flag free", multi_lock_without_flags },
#if TK_SUPPORT_MEMLIB
	{ "Kmalloc and friends", allocation },
#endif
	{ "interrupt mask and level", interrupt_mask },
	{ "interrupt control", interrupt_control },
	{ "busy waits", busy_waits },
	{ NULL, NULL }
};
