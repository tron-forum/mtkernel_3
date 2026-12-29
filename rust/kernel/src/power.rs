//! Power management (was `kernel/tkernel/power.c`).
//!
//! `tk_set_pow` is not here: no supported board sets `TK_SUPPORT_LOWPOWER`.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]
// The C name, which the dispatchers use
#![allow(non_upper_case_globals)]

use crate::cpu::KernelCell;

/// While above 0, the dispatcher does not call `low_pow()` when idle.
#[no_mangle]
pub static knl_lowpow_discnt: KernelCell<trs_types::UINT> = KernelCell::new(0);
