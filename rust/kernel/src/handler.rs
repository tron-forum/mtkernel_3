//! What cyclic and alarm handlers share.
//!
//! # Safety
//! `handler` must be a function that takes the extended information.

use core::ffi::c_void;
use trs_types::{ABSTIM, CNF_TIMER_PERIOD, ER, FP, RELTIM};

use crate::check;
use crate::timer::knl_current_time;

pub const TIMER_PERIOD: ABSTIM = CNF_TIMER_PERIOD as ABSTIM;

/// `CHK_PAR`: a relative time must be below half the range of times.
pub fn check_reltim(time: RELTIM) -> Result<(), ER> {
    check::par(time < 0x8000_0000)
}

/// The operating time in the timer's short form.
pub unsafe fn now() -> ABSTIM {
    *knl_current_time.get() as ABSTIM
}

/// Whether `time` has come at `current`, allowing for wrapping.
pub fn reached(current: ABSTIM, time: ABSTIM) -> bool {
    current.wrapping_sub(time) <= 0x7FFF_FFFF
}

/// How long from now until `time`, as the reference calls report it.
#[cfg(any(
    use_func_tk_ref_cyc,
    use_func_td_ref_cyc,
    use_func_tk_ref_alm,
    use_func_td_ref_alm
))]
pub unsafe fn time_left(time: ABSTIM) -> RELTIM {
    let next_tick = now().wrapping_add(TIMER_PERIOD);
    if reached(next_tick, time) {
        0
    } else {
        time.wrapping_sub(next_tick)
    }
}

/// `TA_HLNG`: call the handler with its extended information.
pub unsafe fn call(handler: FP, exinf: *mut c_void) {
    if let Some(handler) = handler {
        let handler: unsafe extern "C" fn(*mut c_void) = core::mem::transmute(handler);
        handler(exinf);
    }
}
