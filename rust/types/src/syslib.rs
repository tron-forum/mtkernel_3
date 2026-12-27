//! System library objects.
//!
//! Mirrors `include/tk/syslib.h`. `tests/abi/abi.py` checks every item here against C.

#[cfg(use_ptmr)]
use core::ffi::c_void;

use crate::*;

#[cfg(use_ptmr)]
pub const TA_ALM_PTMR: UINT = 0;
#[cfg(use_ptmr)]
pub const TA_CYC_PTMR: UINT = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastLock {
    pub cnt: INT,
    pub id: ID,
    pub name: *const UB,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastMLock {
    pub flg: UINT,
    pub wai: INT,
    pub id: ID,
    pub name: *const UB,
}

#[cfg(use_ptmr)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DPTMR {
    pub exinf: *mut c_void,
    pub ptmratr: ATR,
    pub ptmrhdr: FP,
}

#[cfg(use_ptmr)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RPTMR {
    pub ptmrclk: UW,
    pub maxcount: UW,
    pub defhdr: BOOL,
}
