/* Creation failures, user buffers and allocator free lists */
#include "core.h"

static void nop_task( INT s, void *e )	{ tk_ext_tsk(); }
static UW	ubuf[256] __attribute__((aligned(16)));

static void user_buffers( void )
{
	T_CMPF	pf = { .mpfatr = TA_RNG0 | TA_USERBUF, .mpfcnt = 4, .blfsz = 13, .bufptr = ubuf };
	T_CMPL	pl = { .mplatr = TA_RNG0 | TA_USERBUF, .mplsz = 131, .bufptr = ubuf };
	T_CMBF	bf = { .mbfatr = TA_USERBUF, .bufsz = 33, .maxmsz = 8, .bufptr = ubuf };
	T_CTSK	ts = { .tskatr = TA_HLNG | TA_RNG0 | TA_USERBUF, .task = (FP)nop_task,
		       .itskpri = HIGH_PRI, .stksz = 16, .bufptr = ubuf };
	void	*p;
	ID	id;

	EQ(tk_cre_mpf(&pf), E_PAR);	pf.blfsz = 16;
	CREATED(id, tk_cre_mpf(&pf));	EQ(tk_get_mpf(id, &p, TMO_POL), E_OK);
	CHECK(p == ubuf);		EQ(tk_del_mpf(id), E_OK);

	EQ(tk_cre_mpl(&pl), E_PAR);	pl.mplsz = 256;
	CREATED(id, tk_cre_mpl(&pl));	EQ(tk_del_mpl(id), E_OK);

	EQ(tk_cre_mbf(&bf), E_PAR);	bf.bufsz = 64;
	CREATED(id, tk_cre_mbf(&bf));	EQ(tk_del_mbf(id), E_OK);

	EQ(tk_cre_tsk(&ts), E_PAR);	ts.stksz = sizeof(ubuf);
	CREATED(id, tk_cre_tsk(&ts));	EQ(tk_sta_tsk(id, 0), E_OK);
	EQ(tk_del_tsk(id), E_OK);
}

static void out_of_memory( void )
{
	T_CTSK	ts = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)nop_task, .itskpri = 5, .stksz = 0x100000 };
	T_CMBF	bf = { .bufsz = 0x100000, .maxmsz = 8 };

	EQ(tk_cre_tsk(&ts), E_NOMEM);
	EQ(tk_cre_mbf(&bf), E_NOMEM);
}

/* A full object table must not leak the memory allocated for the refused one */
#define FILL(type, make, del, max, refused) do {			\
		ID ids_[(max) + 1]; int n_ = 0, i_; ID id_;		\
		while ( (id_ = (make)) > 0 && n_ < (max) ) ids_[n_++] = id_; \
		EQ(id_, E_LIMIT);					\
		for ( i_ = 0; i_ < 8; i_++ ) EQ((make), E_LIMIT);	\
		for ( i_ = 0; i_ < n_; i_++ ) EQ(del(ids_[i_]), E_OK);	\
	} while (0)

static void table_full( void )
{
	T_CTSK	ts = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)nop_task, .itskpri = 20, .stksz = 256 };
	T_CMPF	pf = { .mpfatr = TA_RNG0, .mpfcnt = 4, .blfsz = 64 };
	T_CMPL	pl = { .mplatr = TA_RNG0, .mplsz = 512 };
	T_CMBF	bf = { .bufsz = 256, .maxmsz = 8 };

	FILL(tsk, tk_cre_tsk(&ts), tk_del_tsk, CNF_MAX_TSKID, 0);
	FILL(mpf, tk_cre_mpf(&pf), tk_del_mpf, CNF_MAX_MPFID, 0);
	FILL(mpl, tk_cre_mpl(&pl), tk_del_mpl, CNF_MAX_MPLID, 0);
	FILL(mbf, tk_cre_mbf(&bf), tk_del_mbf, CNF_MAX_MBFID, 0);
}

/* Several free blocks of one size share a list inside the allocator */
static void variable_pool_free_lists( void )
{
	T_CMPL	pl = { .mplatr = TA_RNG0, .mplsz = 1024 };
	T_RMPL	r;
	TD_RMPL	t;
	void	*a[9], *p;
	ID	id;
	int	i, round;

	CREATED(id, tk_cre_mpl(&pl));
	for ( round = 0; round < 6; round++ ) {
		for ( i = 0; i < 9; i++ ) EQ(tk_get_mpl(id, 48, &a[i], TMO_POL), E_OK);
		for ( i = 0; i < 9; i += 2 ) EQ(tk_rel_mpl(id, a[i]), E_OK);
		EQ(tk_ref_mpl(id, &r), E_OK);		CHECK(r.frsz >= 4 * 48);
		EQ(td_ref_mpl(id, &t), E_OK);		EQ(t.frsz, r.frsz);
		for ( i = 0; i < 5; i++ ) {		/* reuse them */
			EQ(tk_get_mpl(id, 48, &p, TMO_POL), E_OK);
			a[(round + i) % 5 * 2] = p;
		}
		/* release everything in a different order each round */
		for ( i = 0; i < 9; i++ ) EQ(tk_rel_mpl(id, a[(i * (round % 2 ? 2 : 4) + round) % 9]), E_OK);
	}
	/* a large block split so that the rest is not at the end of the pool */
	EQ(tk_get_mpl(id, 200, &a[0], TMO_POL), E_OK);
	EQ(tk_get_mpl(id, 48, &a[1], TMO_POL), E_OK);
	EQ(tk_rel_mpl(id, a[0]), E_OK);
	EQ(tk_get_mpl(id, 64, &a[2], TMO_POL), E_OK);
	CHECK(a[2] == a[0]);
	EQ(tk_rel_mpl(id, a[2]), E_OK);
	EQ(tk_rel_mpl(id, a[2]), E_PAR);			/* released twice */
	EQ(tk_rel_mpl(id, ubuf), E_PAR);			/* not from this pool */
	EQ(tk_rel_mpl(id, a[1]), E_OK);
	EQ(tk_ref_mpl(id, &r), E_OK);
	tk_del_mpl(id);
}

const TEST create_tests[] = {
	{ "objects in user buffers", user_buffers },
	{ "creation without enough memory", out_of_memory },
	{ "full object tables free their memory", table_full },
	{ "variable pool free lists", variable_pool_free_lists },
	{ NULL, NULL }
};
