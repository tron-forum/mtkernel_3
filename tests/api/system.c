/* System state, version, and the device manager */
#include "test.h"

static void system_info( void )
{
	T_RSYS	s;
	T_RVER	v;

	EQ(tk_ref_sys(&s), E_OK);
	EQ(s.sysstat, TSS_TSK);
	EQ(s.runtskid, tk_get_tid());
	tk_dis_dsp();
	tk_ref_sys(&s);
	EQ(s.sysstat, TSS_DDSP);
	tk_ena_dsp();
	EQ(tk_ref_ver(&v), E_OK);
	EQ(v.prver, 3);
}

/* A RAM disk driver that completes every request at once */
static unsigned char	disk[32];
static int		opens;

static ER drv_open( ID devid, UINT omode, void *exinf )	{ opens++; return E_OK; }
static ER drv_close( ID devid, UINT option, void *exinf )	{ opens--; return E_OK; }

static ER drv_exec( T_DEVREQ *req, TMO tmout, void *exinf )
{
	unsigned char	*buf = req->buf;
	W		i;

	if ( req->start < 0 || req->start + req->size > (W)sizeof(disk) ) {
		return E_PAR;
	}
	for ( i = 0; i < req->size; i++ ) {
		if ( req->cmd == TDC_READ ) buf[i] = disk[req->start + i];
		else			    disk[req->start + i] = buf[i];
	}
	req->asize = req->size;
	req->error = E_OK;
	return E_OK;
}

static INT drv_wait( T_DEVREQ *req, INT nreq, TMO tmout, void *exinf )	{ return 0; }
static ER drv_abort( ID tskid, T_DEVREQ *req, INT nreq, void *exinf )	{ return E_OK; }
static INT drv_event( INT evttyp, void *evtinf, void *exinf )		{ return E_NOSPT; }

static void device_io( void )
{
	T_DDEV	d = { .drvatr = 0, .devatr = TDK_UNDEF, .nsub = 0, .blksz = 1,
		      .openfn = (FP)drv_open, .closefn = (FP)drv_close,
		      .execfn = (FP)drv_exec, .waitfn = (FP)drv_wait,
		      .abortfn = (FP)drv_abort, .eventfn = (FP)drv_event };
	T_RDEV	r;
	SZ	asize = 0;
	char	in[4] = { 0 };
	ID	devid, dd;

	CREATED(devid, tk_def_dev((UB*)"ramt", &d, NULL));
	CHECK(tk_ref_dev((UB*)"ramt", &r) > 0);
	EQ(r.blksz, 1);
	CREATED(dd, tk_opn_dev((UB*)"ramt", TD_UPDATE));
	EQ(opens, 1);
	EQ(tk_swri_dev(dd, 4, "abc", 4, &asize), E_OK);	EQ(asize, 4);
	EQ(tk_srea_dev(dd, 4, in, 4, &asize), E_OK);
	EQ(in[0], 'a');	EQ(in[2], 'c');
	CHECK(tk_srea_dev(dd, 30, in, 4, &asize) < E_OK);	/* driver error is returned */
	EQ(tk_cls_dev(dd, 0), E_OK);
	EQ(opens, 0);
	CHECK(tk_srea_dev(dd, 0, in, 4, &asize) < E_OK);	/* closed descriptor */
	CHECK(tk_def_dev((UB*)"ramt", NULL, NULL) >= E_OK);
	EQ(tk_opn_dev((UB*)"ramt", TD_READ), E_NOEXS);
}

const TEST system_tests[] = {
	{ "system and version information", system_info },
	{ "device manager read and write", device_io },
	{ NULL, NULL }
};
