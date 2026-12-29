/* Every call on a deleted (or never created) object must report E_NOEXS */
#include "core.h"

static void nop( void *exinf )	{ }
static void nop_task( INT s, void *e )	{ tk_ext_tsk(); }

static void (*volatile hdr_fn)(void);
static void trampoline( void *exinf )	{ hdr_fn(); }

void in_handler( void (*fn)(void) )
{
	T_CALM	c = { .almatr = TA_HLNG, .almhdr = (FP)trampoline };
	ID	id;

	hdr_fn = fn;
	CREATED(id, tk_cre_alm(&c));
	EQ(tk_sta_alm(id, 0), E_OK);
	EQ(tk_del_alm(id), E_OK);
}

static void sync_objects( void )
{
	T_CSEM	cs = { .maxsem = 1 };
	T_CFLG	cf = { 0 };
	T_CMBX	cx = { 0 };
	T_CMBF	cb = { .bufsz = 32, .maxmsz = 8 };
	T_CMTX	cm = { 0 };
	T_RSEM	rs;	T_RFLG rf;	T_RMBX rx;	T_RMBF rb;	T_RMTX rm;
	T_MSG	msg, *pm;
	char	buf[8];
	UINT	ptn;
	ID	id;

	CREATED(id, tk_cre_sem(&cs));	EQ(tk_del_sem(id), E_OK);
	EQ(tk_del_sem(id), E_NOEXS);	EQ(tk_sig_sem(id, 1), E_NOEXS);
	EQ(tk_wai_sem(id, 1, TMO_POL), E_NOEXS);	EQ(tk_ref_sem(id, &rs), E_NOEXS);

	CREATED(id, tk_cre_flg(&cf));	EQ(tk_del_flg(id), E_OK);
	EQ(tk_del_flg(id), E_NOEXS);	EQ(tk_set_flg(id, 1), E_NOEXS);
	EQ(tk_clr_flg(id, 0), E_NOEXS);	EQ(tk_ref_flg(id, &rf), E_NOEXS);
	EQ(tk_wai_flg(id, 1, TWF_ANDW, &ptn, TMO_POL), E_NOEXS);

	CREATED(id, tk_cre_mbx(&cx));	EQ(tk_del_mbx(id), E_OK);
	EQ(tk_del_mbx(id), E_NOEXS);	EQ(tk_snd_mbx(id, &msg), E_NOEXS);
	EQ(tk_rcv_mbx(id, &pm, TMO_POL), E_NOEXS);	EQ(tk_ref_mbx(id, &rx), E_NOEXS);

	CREATED(id, tk_cre_mbf(&cb));	EQ(tk_del_mbf(id), E_OK);
	EQ(tk_del_mbf(id), E_NOEXS);	EQ(tk_snd_mbf(id, buf, 1, TMO_POL), E_NOEXS);
	EQ(tk_rcv_mbf(id, buf, TMO_POL), E_NOEXS);	EQ(tk_ref_mbf(id, &rb), E_NOEXS);

	CREATED(id, tk_cre_mtx(&cm));	EQ(tk_del_mtx(id), E_OK);
	EQ(tk_del_mtx(id), E_NOEXS);	EQ(tk_loc_mtx(id, TMO_POL), E_NOEXS);
	EQ(tk_unl_mtx(id), E_NOEXS);	EQ(tk_ref_mtx(id, &rm), E_NOEXS);
}

static void pools_and_timers( void )
{
	T_CMPF	cf = { .mpfatr = TA_RNG0, .mpfcnt = 2, .blfsz = 16 };
	T_CMPL	cl = { .mplatr = TA_RNG0, .mplsz = 128 };
	T_CCYC	cc = { .cycatr = TA_HLNG, .cychdr = (FP)nop, .cyctim = 100 };
	T_CALM	ca = { .almatr = TA_HLNG, .almhdr = (FP)nop };
	T_RMPF	rf;	T_RMPL rl;	T_RCYC rc;	T_RALM ra;
	void	*p = NULL;
	ID	id;

	CREATED(id, tk_cre_mpf(&cf));	EQ(tk_del_mpf(id), E_OK);
	EQ(tk_del_mpf(id), E_NOEXS);	EQ(tk_get_mpf(id, &p, TMO_POL), E_NOEXS);
	EQ(tk_rel_mpf(id, p), E_NOEXS);	EQ(tk_ref_mpf(id, &rf), E_NOEXS);

	CREATED(id, tk_cre_mpl(&cl));	EQ(tk_del_mpl(id), E_OK);
	EQ(tk_del_mpl(id), E_NOEXS);	EQ(tk_get_mpl(id, 16, &p, TMO_POL), E_NOEXS);
	EQ(tk_rel_mpl(id, p), E_NOEXS);	EQ(tk_ref_mpl(id, &rl), E_NOEXS);

	CREATED(id, tk_cre_cyc(&cc));	EQ(tk_del_cyc(id), E_OK);
	EQ(tk_del_cyc(id), E_NOEXS);	EQ(tk_sta_cyc(id), E_NOEXS);
	EQ(tk_stp_cyc(id), E_NOEXS);	EQ(tk_ref_cyc(id, &rc), E_NOEXS);

	CREATED(id, tk_cre_alm(&ca));	EQ(tk_del_alm(id), E_OK);
	EQ(tk_del_alm(id), E_NOEXS);	EQ(tk_sta_alm(id, 10), E_NOEXS);
	EQ(tk_stp_alm(id), E_NOEXS);	EQ(tk_ref_alm(id, &ra), E_NOEXS);
}

static void debugger_calls_on_stale_ids( void )
{
	TD_RSEM s; TD_RFLG f; TD_RMBX x; TD_RMBF b; TD_RMTX m; TD_RMPF pf;
	TD_RMPL pl; TD_RCYC c; TD_RALM a; TD_RTSK t; TD_ITSK it;
	T_REGS	r; T_EIT e; T_CREGS cr;
	ID	l[2];
	ID	id = 3;

	EQ(td_ref_sem(id, &s), E_NOEXS);	EQ(td_ref_flg(id, &f), E_NOEXS);
	EQ(td_ref_mbx(id, &x), E_NOEXS);	EQ(td_ref_mbf(id, &b), E_NOEXS);
	EQ(td_ref_mtx(id, &m), E_NOEXS);	EQ(td_ref_mpf(id, &pf), E_NOEXS);
	EQ(td_ref_mpl(id, &pl), E_NOEXS);	EQ(td_ref_cyc(id, &c), E_NOEXS);
	EQ(td_ref_alm(id, &a), E_NOEXS);
	EQ(td_sem_que(id, l, 2), E_NOEXS);	EQ(td_flg_que(id, l, 2), E_NOEXS);
	EQ(td_mbx_que(id, l, 2), E_NOEXS);	EQ(td_mtx_que(id, l, 2), E_NOEXS);
	EQ(td_smbf_que(id, l, 2), E_NOEXS);	EQ(td_rmbf_que(id, l, 2), E_NOEXS);
	EQ(td_mpf_que(id, l, 2), E_NOEXS);	EQ(td_mpl_que(id, l, 2), E_NOEXS);
	id = CNF_MAX_TSKID;
	EQ(td_ref_tsk(id, &t), E_NOEXS);	EQ(td_inf_tsk(id, &it, FALSE), E_NOEXS);
	EQ(td_get_reg(id, &r, &e, &cr), E_NOEXS);
	EQ(td_set_reg(id, &r, &e, &cr), E_NOEXS);
	EQ(td_get_reg(tk_get_tid(), &r, &e, &cr), E_OBJ);
	EQ(td_set_reg(tk_get_tid(), &r, &e, &cr), E_OBJ);
}

static void task_calls_on_stale_ids( void )
{
	T_RTSK	rt;
	T_REGS	r; T_EIT e; T_CREGS cr;
	ID	id = CNF_MAX_TSKID, dorm;
	T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)nop_task, .itskpri = LOW_PRI, .stksz = 512 };

	EQ(tk_chg_pri(id, 3), E_NOEXS);		EQ(tk_ref_tsk(id, &rt), E_NOEXS);
	EQ(tk_sus_tsk(id), E_NOEXS);		EQ(tk_rsm_tsk(id), E_NOEXS);
	EQ(tk_frsm_tsk(id), E_NOEXS);		EQ(tk_wup_tsk(id), E_NOEXS);
	EQ(tk_can_wup(id), E_NOEXS);		EQ(tk_rel_wai(id), E_NOEXS);
	EQ(tk_get_reg(id, &r, &e, &cr), E_NOEXS);
	EQ(tk_set_reg(id, &r, &e, &cr), E_NOEXS);

	CREATED(dorm, tk_cre_tsk(&c));
	EQ(tk_sus_tsk(dorm), E_OBJ);		EQ(tk_rsm_tsk(dorm), E_OBJ);
	EQ(tk_frsm_tsk(dorm), E_OBJ);		EQ(tk_wup_tsk(dorm), E_OBJ);
	EQ(tk_can_wup(dorm), E_OBJ);
	/* TPRI_INI restores the creation priority */
	EQ(tk_chg_pri(TSK_SELF, TEST_PRI - 1), E_OK);
	EQ(tk_chg_pri(TSK_SELF, TPRI_INI), E_OK);
	EQ(tk_chg_pri(TSK_SELF, TEST_PRI), E_OK);
	EQ(tk_del_tsk(dorm), E_OK);
}

static void object_names_unsupported( void )
{
	UB	name[8] = "x";

#if USE_OBJECT_NAME
	EQ(td_ref_dsname(0, 1, name), E_PAR);	/* no such object type */
	EQ(td_set_dsname(0, 1, name), E_PAR);
#else
	EQ(td_ref_dsname(0, 1, name), E_NOSPT);
	EQ(td_set_dsname(0, 1, name), E_NOSPT);
#endif
}

const TEST stale_tests[] = {
	{ "calls on deleted semaphores, flags, mailboxes, buffers, mutexes", sync_objects },
	{ "calls on deleted pools and time handlers", pools_and_timers },
	{ "debugger calls on missing objects", debugger_calls_on_stale_ids },
	{ "task calls on missing and dormant tasks", task_calls_on_stale_ids },
	{ "object name calls on a bad type", object_names_unsupported },
	{ NULL, NULL }
};
