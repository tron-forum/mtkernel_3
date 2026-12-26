/* FPU register preservation across task switches (hardware float build) */
#include "test.h"

#if defined(__ARM_FP)

/* Load s16-s31, call fn(), store s16-s31: a voluntary switch */
void fp_hold_callee( const UW *in, UW *out, void (*fn)(void) );
/* Load s0-s31, spin until *flag != 0, store s0-s31: preemption */
void fp_hold_all( const UW *in, UW *out, volatile int *flag );
/* overwrite s0-s31; only for a task that uses no float code afterwards */
void fp_fill( const UW *in );

__asm__(
"	.syntax unified\n"
"	.thumb\n"
"	.text\n"
"	.thumb_func\n"
"	.global fp_hold_callee\n"
"fp_hold_callee:\n"
"	push	{r4, lr}\n"
"	vpush	{s16-s31}\n"
"	mov	r4, r1\n"
"	vldm	r0, {s16-s31}\n"
"	blx	r2\n"
"	vstm	r4, {s16-s31}\n"
"	vpop	{s16-s31}\n"
"	pop	{r4, pc}\n"
"	.thumb_func\n"
"	.global fp_hold_all\n"
"fp_hold_all:\n"
"	vpush	{s16-s31}\n"
"	vldm	r0, {s0-s31}\n"
"1:	ldr	r3, [r2]\n"
"	cmp	r3, #0\n"
"	beq	1b\n"
"	vstm	r1, {s0-s31}\n"
"	vpop	{s16-s31}\n"
"	bx	lr\n"
"	.thumb_func\n"
"	.global fp_fill\n"
"fp_fill:\n"
"	vldm	r0, {s0-s31}\n"
"	bx	lr\n"
);

/*
 * A task must ask for TA_FPU to have s16-s31 saved. (ALWAYS_FPU_ATR in
 * config.h is not implemented for Armv7-M.) Each test body runs in such a task.
 */
static ID fpu_spawn( void (*fn)(INT, void*), PRI pri, INT stacd )
{
	return spawn_atr(fn, pri, stacd, TA_FPU);
}

static void in_fpu_task( void (*body)(INT, void*) )
{
	ID	t = fpu_spawn(body, TEST_PRI - 1, 0);
	T_RTSK	r;

	while ( tk_ref_tsk(t, &r) == E_OK && r.tskstat != TTS_DMT ) tk_dly_tsk(TICK_MS);
	reap(t);
}

static UW	pat[3][32];

static void make_patterns( void )
{
	int	i, j;

	for ( i = 0; i < 3; i++ )
		for ( j = 0; j < 32; j++ ) pat[i][j] = 0x40000000u + (i << 16) + j;
}

static int same( const UW *a, const UW *b, int n )
{
	int	i;

	for ( i = 0; i < n && a[i] == b[i]; i++ );
	return i;		/* index of first difference, n if equal */
}

static UW get_fpscr( void )	{ UW v; __asm__ volatile("vmrs %0, fpscr" : "=r"(v)); return v; }
static void set_fpscr( UW v )	{ __asm__ volatile("vmsr fpscr, %0" :: "r"(v)); }

static void rotate( void )	{ tk_rot_rdq(TPRI_RUN); tk_rot_rdq(TPRI_RUN); }

static void holder( INT i, void *exinf )
{
	UW	out[16];
	int	n;

	for ( n = 0; n < 5; n++ ) {
		fp_hold_callee(pat[i], out, rotate);
		if ( same(pat[i], out, 16) != 16 ) trace('!');
	}
	trace('0' + i);
	tk_ext_tsk();
}

static void voluntary_switch_body( INT stacd, void *exinf )
{
	ID	a, b, c;

	make_patterns();
	a = fpu_spawn(holder, LOW_PRI, 0);
	b = fpu_spawn(holder, LOW_PRI, 1);
	c = fpu_spawn(holder, LOW_PRI, 2);
	tk_dly_tsk(5 * TICK_MS);
	TRACE_IS("012");
	reap(a);	reap(b);	reap(c);
	tk_ext_tsk();
}
static void voluntary_switch( void )	{ in_fpu_task(voluntary_switch_body); }

static volatile int	woke;
static void clobber( INT stacd, void *exinf )
{
	tk_dly_tsk(2 * TICK_MS);
	set_fpscr(0);
	fp_fill(pat[1]);
	woke = 1;
	tk_ext_tsk();
}

static void preemption_body( INT stacd, void *exinf )
{
	static UW	out[32];
	UW	old = get_fpscr(), seen;
	ID	t;

	make_patterns();
	woke = 0;
	set_fpscr(0x00C00000);		/* round toward zero */
	t = fpu_spawn(clobber, HIGH_PRI, 0);
	fp_hold_all(pat[0], out, &woke);
	seen = get_fpscr();
	set_fpscr(old);
	EQ(same(pat[0], out, 32), 32);
	EQ(seen & 0x00C00000, 0x00C00000);
	reap(t);
	tk_ext_tsk();
}
static void preemption( void )	{ in_fpu_task(preemption_body); }

static void integer_only( INT stacd, void *exinf )	{ trace('i'); tk_ext_tsk(); }
static void switch_to_new_task( void )
{
	ID	t = spawn(integer_only, HIGH_PRI, 0);	/* never touched the FPU */

	reap(t);
	t = fpu_spawn(holder, HIGH_PRI, 2);
	reap(t);
}

static void new_tasks_between_body( INT stacd, void *exinf )
{
	UW	out[16];

	make_patterns();
	fp_hold_callee(pat[0], out, switch_to_new_task);
	EQ(same(pat[0], out, 16), 16);
	TRACE_IS("i2");
	tk_ext_tsk();
}
static void new_tasks_between( void )	{ in_fpu_task(new_tasks_between_body); }

static volatile UW	after[16];
static void sleep_forever( void )	{ tk_slp_tsk(TMO_FEVR); }
static void cpr_sleeper( INT stacd, void *exinf )
{
	UW	out[16];
	int	i;

	fp_hold_callee(pat[0], out, sleep_forever);
	for ( i = 0; i < 16; i++ ) after[i] = out[i];
	tk_ext_tsk();
}

static void coprocessor_registers_body( INT stacd, void *exinf )
{
	T_COPREGS	cp;
	ID		t;

	make_patterns();
	t = fpu_spawn(cpr_sleeper, HIGH_PRI, 0);
	EQ(tk_get_cpr(t, 0, &cp), E_OK);
	EQ(same((const UW*)&cp.s[16], pat[0], 16), 16);
	cp.s[20] = 0x3f800000;
	EQ(tk_set_cpr(t, 0, &cp), E_OK);
	tk_wup_tsk(t);
	EQ(after[4], 0x3f800000);
	EQ(after[5], pat[0][5]);
	reap(t);
	tk_ext_tsk();
}
static void coprocessor_registers( void )	{ in_fpu_task(coprocessor_registers_body); }

const TEST fpu_tests[] = {
	{ "FPU registers across voluntary switches", voluntary_switch },
	{ "FPU registers across preemption", preemption },
	{ "FPU registers across tasks that are new", new_tasks_between },
	{ "task coprocessor registers", coprocessor_registers },
	{ NULL, NULL }
};

#else
const TEST fpu_tests[] = { { NULL, NULL } };
#endif
