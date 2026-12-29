/* Object names: td_ref_dsname() and td_set_dsname() on every kind of object */
#include "core.h"

#if USE_OBJECT_NAME

#define NO_SUCH_ID	1000

static void nop( void *exinf )			{ }
static void nop_task( INT stacd, void *exinf )	{ tk_ext_tsk(); }

static BOOL is_name( const UB *got, const char *want )
{
	INT	i;

	for ( i = 0; i < OBJECT_NAME_LENGTH; i++ ) {
		if ( got[i] != (UB)want[i] ) return FALSE;
		if ( want[i] == '\0' ) break;
	}
	return TRUE;
}

/* "named" was created with TA_DSNAME and the name "first"; "unnamed" without */
static void check_names( UINT type, ID named, ID unnamed )
{
	UB	got[OBJECT_NAME_LENGTH] = { 0 };

	CHECK(named > 0 && unnamed > 0);
	EQ(td_ref_dsname(type, named, got), E_OK);
	CHECK(is_name(got, "first"));
	EQ(td_set_dsname(type, named, (const UB*)"second"), E_OK);
	EQ(td_ref_dsname(type, named, got), E_OK);
	CHECK(is_name(got, "second"));
	/* a longer name is cut to OBJECT_NAME_LENGTH */
	EQ(td_set_dsname(type, named, (const UB*)"abcdefghij"), E_OK);
	EQ(td_ref_dsname(type, named, got), E_OK);
	CHECK(is_name(got, "abcdefgh"));

	EQ(td_ref_dsname(type, unnamed, got), E_OBJ);
	EQ(td_set_dsname(type, unnamed, (const UB*)"x"), E_OBJ);
	EQ(td_ref_dsname(type, NO_SUCH_ID, got), E_ID);
	EQ(td_set_dsname(type, NO_SUCH_ID, (const UB*)"x"), E_ID);
}

static void check_gone( UINT type, ID id )
{
	UB	got[OBJECT_NAME_LENGTH];

	EQ(td_ref_dsname(type, id, got), E_NOEXS);
	EQ(td_set_dsname(type, id, (const UB*)"x"), E_NOEXS);
}

/* Create one object with a name and one without, check both, delete them */
#define NAMES(type, T_C, cre, del, atrfield, atr, ...) do {		\
		T_C	n = { .atrfield = (atr) | TA_DSNAME, .dsname = "first", __VA_ARGS__ }; \
		T_C	u = { .atrfield = (atr), __VA_ARGS__ };		\
		ID	a = cre(&n), b = cre(&u);			\
		check_names(type, a, b);				\
		EQ(del(a), E_OK);	EQ(del(b), E_OK);		\
		check_gone(type, a);					\
	} while (0)

static void tasks( void )
{
	UB	got[OBJECT_NAME_LENGTH];

	NAMES(TN_TSK, T_CTSK, tk_cre_tsk, tk_del_tsk, tskatr, TA_HLNG | TA_RNG0,
		.task = (FP)nop_task, .itskpri = LOW_PRI, .stksz = 1024);
	/* the initial task, which runs the tests, has no name */
	EQ(td_ref_dsname(TN_TSK, TSK_SELF, got), E_OBJ);
}

static void sync_objects( void )
{
	NAMES(TN_SEM, T_CSEM, tk_cre_sem, tk_del_sem, sematr, TA_TFIFO, .maxsem = 1);
	NAMES(TN_FLG, T_CFLG, tk_cre_flg, tk_del_flg, flgatr, TA_TFIFO, .iflgptn = 0);
	NAMES(TN_MBX, T_CMBX, tk_cre_mbx, tk_del_mbx, mbxatr, TA_TFIFO, .exinf = NULL);
	NAMES(TN_MBF, T_CMBF, tk_cre_mbf, tk_del_mbf, mbfatr, TA_TFIFO, .bufsz = 32, .maxmsz = 8);
	NAMES(TN_MTX, T_CMTX, tk_cre_mtx, tk_del_mtx, mtxatr, TA_TFIFO, .ceilpri = 0);
#if USE_LEGACY_API && USE_RENDEZVOUS
	NAMES(TN_POR, T_CPOR, tk_cre_por, tk_del_por, poratr, TA_TFIFO, .maxcmsz = 8, .maxrmsz = 8);
#endif
}

static void pools_and_timers( void )
{
	NAMES(TN_MPL, T_CMPL, tk_cre_mpl, tk_del_mpl, mplatr, TA_RNG0, .mplsz = 128);
	NAMES(TN_MPF, T_CMPF, tk_cre_mpf, tk_del_mpf, mpfatr, TA_RNG0, .mpfcnt = 2, .blfsz = 16);
	NAMES(TN_CYC, T_CCYC, tk_cre_cyc, tk_del_cyc, cycatr, TA_HLNG,
		.cychdr = (FP)nop, .cyctim = 100);
	NAMES(TN_ALM, T_CALM, tk_cre_alm, tk_del_alm, almatr, TA_HLNG, .almhdr = (FP)nop);
}

static void bad_types( void )
{
	UB	got[OBJECT_NAME_LENGTH];

	EQ(td_ref_dsname(TN_ALM + 1, 1, got), E_PAR);
	EQ(td_set_dsname(TN_ALM + 1, 1, (const UB*)"x"), E_PAR);
}

const TEST name_tests[] = {
	{ "task names", tasks },
	{ "synchronization object names", sync_objects },
	{ "memory pool and time handler names", pools_and_timers },
	{ "object names of unknown types", bad_types },
	{ NULL, NULL }
};

#else
const TEST name_tests[] = { { NULL, NULL } };
#endif
