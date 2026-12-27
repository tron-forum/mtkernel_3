//! Debugger support.
//!
//! Mirrors `include/tk/dbgspt.h`. `tests/abi/abi.py` checks every item here against C.

use core::ffi::c_void;

use crate::*;

pub const TN_TSK: INT = 0x01;
pub const TN_SEM: INT = 0x02;
pub const TN_FLG: INT = 0x03;
pub const TN_MBX: INT = 0x04;
pub const TN_MBF: INT = 0x05;
pub const TN_POR: INT = 0x06;
pub const TN_MTX: INT = 0x07;
pub const TN_MPL: INT = 0x08;
pub const TN_MPF: INT = 0x09;
pub const TN_CYC: INT = 0x0a;
pub const TN_ALM: INT = 0x0b;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSEM {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub semcnt: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RFLG {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub flgptn: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMBX {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub pk_msg: *mut T_MSG,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMTX {
    pub exinf: *mut c_void,
    pub htsk: ID,
    pub wtsk: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMBF {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub stsk: ID,
    pub msgsz: INT,
    pub frbufsz: W,
    pub maxmsz: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RPOR {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub atsk: ID,
    pub maxcmsz: INT,
    pub maxrmsz: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMPF {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub frbcnt: W,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RMPL {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub frsz: W,
    pub maxsz: W,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RCYC {
    pub exinf: *mut c_void,
    pub lfttim: RELTIM,
    pub cycstat: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RALM {
    pub exinf: *mut c_void,
    pub lfttim: RELTIM,
    pub almstat: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSSY {
    pub ssypri: PRI,
    pub resblksz: W,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RTSK {
    pub exinf: *mut c_void,
    pub tskpri: PRI,
    pub tskbpri: PRI,
    pub tskstat: UINT,
    pub tskwait: UW,
    pub wid: ID,
    pub wupcnt: INT,
    pub suscnt: INT,
    pub task: FP,
    pub stksz: W,
    pub istack: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_ITSK {
    pub stime: RELTIM,
    pub utime: RELTIM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_RSYS {
    pub sysstat: UINT,
    pub runtskid: ID,
    pub schedtskid: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HSVC {
    pub enter: FP,
    pub leave: FP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HDSP {
    pub exec: FP,
    pub stop: FP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TD_HINT {
    pub enter: FP,
    pub leave: FP,
}
