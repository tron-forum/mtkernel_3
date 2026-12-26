/* Variable and fixed size memory pools */
#include "test.h"

static ID	pool;
static void	*volatile got;

static void mpf_taker( INT stacd, void *exinf )
{
	void	*p = NULL;

	if ( tk_get_mpf(pool, &p, TMO_FEVR) == E_OK ) got = p;
	tk_ext_tsk();
}

static void fixed_pool( void )
{
	T_CMPF	c = { .mpfatr = TA_TFIFO | TA_RNG0, .mpfcnt = 2, .blfsz = 32 };
	T_RMPF	r;
	void	*a, *b, *x;
	ID	t;

	CREATED(pool, tk_cre_mpf(&c));
	EQ(tk_get_mpf(pool, &a, TMO_POL), E_OK);
	EQ(tk_get_mpf(pool, &b, TMO_POL), E_OK);
	CHECK(a != b);
	CHECK((char*)b - (char*)a >= 32 || (char*)a - (char*)b >= 32);
	EQ(tk_get_mpf(pool, &x, TMO_POL), E_TMOUT);
	EQ(tk_ref_mpf(pool, &r), E_OK);	EQ(r.frbcnt, 0);

	got = NULL;
	t = spawn(mpf_taker, HIGH_PRI, 0);
	EQ(tk_rel_mpf(pool, a), E_OK);		/* goes straight to the waiter */
	CHECK(got == a);
	reap(t);
	EQ(tk_rel_mpf(pool, a), E_OK);
	EQ(tk_rel_mpf(pool, b), E_OK);
	EQ(tk_ref_mpf(pool, &r), E_OK);	EQ(r.frbcnt, 2);
	EQ(tk_del_mpf(pool), E_OK);
}

static void variable_pool( void )
{
	T_CMPL	c = { .mplatr = TA_TFIFO | TA_RNG0, .mplsz = 1024 };
	T_RMPL	before, after;
	unsigned char	*p[3];
	void	*x;
	int	i, j;

	CREATED(pool, tk_cre_mpl(&c));
	EQ(tk_ref_mpl(pool, &before), E_OK);
	for ( i = 0; i < 3; i++ ) {
		EQ(tk_get_mpl(pool, 100, (void**)&p[i], TMO_POL), E_OK);
		for ( j = 0; j < 100; j++ ) p[i][j] = (unsigned char)i;
	}
	for ( i = 0; i < 3; i++ ) {		/* blocks do not overlap */
		for ( j = 0; j < 100 && p[i][j] == i; j++ );
		EQ(j, 100);
	}
	EQ(tk_get_mpl(pool, 900, &x, TMO_POL), E_TMOUT);
	EQ(tk_get_mpl(pool, 2000, &x, TMO_POL), E_PAR);
	EQ(tk_rel_mpl(pool, p[1]), E_OK);	/* release out of order */
	EQ(tk_rel_mpl(pool, p[0]), E_OK);
	EQ(tk_rel_mpl(pool, p[2]), E_OK);
	EQ(tk_ref_mpl(pool, &after), E_OK);
	EQ(after.frsz, before.frsz);		/* fragments were merged */
	EQ(after.maxsz, before.maxsz);
	EQ(tk_del_mpl(pool), E_OK);
}

const TEST memory_tests[] = {
	{ "fixed size memory pool", fixed_pool },
	{ "variable size memory pool", variable_pool },
	{ NULL, NULL }
};
