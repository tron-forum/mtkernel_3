//! The system time calls (was part of `kernel/tkernel/time_calls.c`).
//!
//! `knl_current_time` counts milliseconds since the system started.
//! `knl_real_time_ofs` is added to it for the time that has been set, kept as
//! UTC (from 1970). The "system time" of `tk_get_tim` counts from 1985.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, E_OK, SYSTIM, UW, W};

use crate::check;
use crate::cpu::{critical_section, interrupts_disabled};
use crate::timer::{knl_current_time, knl_real_time_ofs};

/// Milliseconds from 1970 to 1985.
const DIFF_TRON_UTC: i64 = 473_385_600_000;

#[cfg(any(use_func_td_get_utc, use_func_td_get_tim, use_func_td_get_otm))]
extern "C" {
    /// Implemented by the board
    fn knl_get_hw_timer_nsec() -> UW;
}

fn to_millis(time: &SYSTIM) -> i64 {
    (i64::from(time.hi) << 32) | i64::from(time.lo)
}

fn to_systim(millis: i64) -> SYSTIM {
    SYSTIM {
        hi: (millis >> 32) as W,
        lo: millis as UW,
    }
}

/// The time that has been set, as UTC. Call with interrupts disabled.
unsafe fn utc() -> i64 {
    (*knl_current_time.get()).wrapping_add(*knl_real_time_ofs.get())
}

/// Make the time `utc` now.
#[cfg(any(use_func_tk_set_utc, use_func_tk_set_tim))]
unsafe fn set_utc(utc: i64) {
    critical_section(|| {
        *knl_real_time_ofs.get() = utc.wrapping_sub(*knl_current_time.get());
    });
}

#[cfg(use_func_tk_set_utc)]
#[no_mangle]
pub unsafe extern "C" fn tk_set_utc(pk_tim: *const SYSTIM) -> ER {
    check::code(check::par((*pk_tim).hi >= 0).map(|()| {
        set_utc(to_millis(&*pk_tim));
        E_OK
    }))
}

#[cfg(use_func_tk_get_utc)]
#[no_mangle]
pub unsafe extern "C" fn tk_get_utc(pk_tim: *mut SYSTIM) -> ER {
    critical_section(|| *pk_tim = to_systim(utc()));
    E_OK
}

#[cfg(use_func_tk_set_tim)]
#[no_mangle]
pub unsafe extern "C" fn tk_set_tim(pk_tim: *const SYSTIM) -> ER {
    check::code(check::par((*pk_tim).hi >= 0).map(|()| {
        set_utc(to_millis(&*pk_tim).wrapping_add(DIFF_TRON_UTC));
        E_OK
    }))
}

#[cfg(use_func_tk_get_tim)]
#[no_mangle]
pub unsafe extern "C" fn tk_get_tim(pk_tim: *mut SYSTIM) -> ER {
    let now = critical_section(|| utc());
    *pk_tim = to_systim(now.wrapping_sub(DIFF_TRON_UTC));
    E_OK
}

/// The operating time: since the system started.
#[cfg(use_func_tk_get_otm)]
#[no_mangle]
pub unsafe extern "C" fn tk_get_otm(pk_tim: *mut SYSTIM) -> ER {
    critical_section(|| *pk_tim = to_systim(*knl_current_time.get()));
    E_OK
}

// The debugger's forms also give the nanoseconds since the last tick

#[cfg(use_func_td_get_utc)]
#[no_mangle]
pub unsafe extern "C" fn td_get_utc(tim: *mut SYSTIM, ofs: *mut UW) -> ER {
    interrupts_disabled(|| {
        *ofs = knl_get_hw_timer_nsec();
        *tim = to_systim(utc());
    });
    E_OK
}

#[cfg(all(use_dbgspt, use_func_td_get_tim))]
#[no_mangle]
pub unsafe extern "C" fn td_get_tim(tim: *mut SYSTIM, ofs: *mut UW) -> ER {
    let now = interrupts_disabled(|| {
        *ofs = knl_get_hw_timer_nsec();
        utc()
    });
    *tim = to_systim(now.wrapping_sub(DIFF_TRON_UTC));
    E_OK
}

#[cfg(all(use_dbgspt, use_func_td_get_otm))]
#[no_mangle]
pub unsafe extern "C" fn td_get_otm(tim: *mut SYSTIM, ofs: *mut UW) -> ER {
    interrupts_disabled(|| {
        *ofs = knl_get_hw_timer_nsec();
        *tim = to_systim(*knl_current_time.get());
    });
    E_OK
}
