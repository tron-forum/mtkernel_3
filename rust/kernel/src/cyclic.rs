//! Cyclic handlers (was part of `kernel/tkernel/time_calls.c`). A handler runs
//! every `cyctim` milliseconds, from the timer interrupt. Its times stay in step
//! with its first one, even while it is stopped (`TA_PHS`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use trs_types::{
    ABSTIM, ATR, CNF_MAX_CYCID, ER, E_LIMIT, E_OK, FP, ID, INT, QUEUE, RELTIM, TA_HLNG, TA_PHS,
    TA_STA, TCYC_STA, TCYC_STP, TMEB, T_CCYC, UINT,
};

use crate::check;
use crate::cpu::{as_handler, critical_section, interrupts_enabled};
use crate::handler::{self, check_reltim, now, reached, TIMER_PERIOD};
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::timer::knl_timer_insert_abs;

/// Cyclic handler control block. It starts as a `GCB` does, although nothing
/// waits for one.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct CYCCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    cycid: ID,
    exinf: *mut c_void,
    cycatr: ATR,
    cychdr: FP,
    cycstat: UINT,
    cyctim: RELTIM,
    /// The next time the handler is due. On the timer queue while it is active.
    cyctmeb: TMEB,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(CYCCB, cycid, cycatr);

static HANDLERS: Table<CYCCB, { CNF_MAX_CYCID as usize }> = Table::new();

unsafe fn active(cb: *const CYCCB) -> bool {
    (*cb).cycstat & TCYC_STA != 0
}

/// The first time after now that is a whole number of periods after the last.
unsafe fn next_time(cb: *const CYCCB) -> ABSTIM {
    let now = now();
    let last = (*cb).cyctmeb.time;
    let period = (*cb).cyctim;
    let next = last.wrapping_add(period);
    if reached(now, next) {
        // A period of 0 can only get here without CHK_PAR
        let periods = now.wrapping_sub(last).checked_div(period).unwrap_or(0);
        periods
            .wrapping_add(1)
            .wrapping_mul(period)
            .wrapping_add(last)
    } else {
        next
    }
}

unsafe fn schedule(cb: *mut CYCCB, time: ABSTIM) {
    knl_timer_insert_abs(&raw mut (*cb).cyctmeb, time, Some(due), cb.cast());
}

unsafe fn stop(cb: *mut CYCCB) {
    if active(cb) {
        queue::remove(&raw mut (*cb).cyctmeb.queue);
    }
}

/// The timer's callback, with interrupts disabled.
unsafe extern "C" fn due(cb: *mut c_void) {
    let cb: *mut CYCCB = cb.cast();
    // Schedule the next first: the handler may stop or delete itself
    schedule(cb, next_time(cb));
    let (handler, exinf) = ((*cb).cychdr, (*cb).exinf);
    interrupts_enabled(|| handler::call(handler, exinf));
}

/// Run a handler now, from the task that created it.
unsafe fn run_now(cb: *mut CYCCB) {
    schedule(cb, next_time(cb));
    let (handler, exinf) = ((*cb).cychdr, (*cb).exinf);
    as_handler(|| handler::call(handler, exinf));
}

#[no_mangle]
pub unsafe extern "C" fn knl_cyclichandler_initialize() -> ER {
    HANDLERS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_cyc(pk_ccyc: *const T_CCYC) -> ID {
    check::code(create(&*pk_ccyc))
}

unsafe fn create(packet: &T_CCYC) -> Result<ID, ER> {
    let mut valid = TA_HLNG | TA_STA | TA_PHS;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.cycatr, valid)?;
    check::par(packet.cychdr.is_some())?;
    check::par(packet.cyctim > 0)?;
    check_reltim(packet.cyctim)?;

    critical_section(|| {
        let (cb, cycid) = HANDLERS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).cycatr = packet.cycatr;
        (*cb).cychdr = packet.cychdr;
        (*cb).cyctim = packet.cyctim;
        #[cfg(use_object_name)]
        if packet.cycatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }

        let first = now().wrapping_add(packet.cycphs).wrapping_add(TIMER_PERIOD);
        if packet.cycatr & TA_STA != 0 {
            (*cb).cycstat = TCYC_STA;
            if packet.cycphs == 0 {
                (*cb).cyctmeb.time = first;
                run_now(cb);
            } else {
                schedule(cb, first);
            }
        } else {
            (*cb).cycstat = TCYC_STP;
            (*cb).cyctmeb.time = first;
        }
        Ok(cycid)
    })
}

/// Run `f` on a handler that exists, in a critical section.
#[cfg(any(
    use_func_tk_del_cyc,
    use_func_tk_sta_cyc,
    use_func_tk_stp_cyc,
    use_func_tk_ref_cyc
))]
unsafe fn with(cycid: ID, f: impl FnOnce(*mut CYCCB)) -> ER {
    check::code(check::id(cycid, CNF_MAX_CYCID).and_then(|()| {
        critical_section(|| {
            f(HANDLERS.existing(cycid)?);
            Ok(E_OK)
        })
    }))
}

#[cfg(use_func_tk_del_cyc)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_cyc(cycid: ID) -> ER {
    with(cycid, |cb| unsafe {
        stop(cb);
        HANDLERS.delete(cb);
    })
}

#[cfg(use_func_tk_sta_cyc)]
#[no_mangle]
pub unsafe extern "C" fn tk_sta_cyc(cycid: ID) -> ER {
    with(cycid, |cb| unsafe {
        let now = now();
        if (*cb).cycatr & TA_PHS != 0 {
            // Keep the phase: an active handler is left as it is
            if !active(cb) {
                let mut time = (*cb).cyctmeb.time;
                if reached(now, time) {
                    time = next_time(cb);
                }
                schedule(cb, time);
            }
        } else {
            // Start a new period from now
            stop(cb);
            schedule(
                cb,
                now.wrapping_add((*cb).cyctim).wrapping_add(TIMER_PERIOD),
            );
        }
        (*cb).cycstat |= TCYC_STA;
    })
}

#[cfg(use_func_tk_stp_cyc)]
#[no_mangle]
pub unsafe extern "C" fn tk_stp_cyc(cycid: ID) -> ER {
    with(cycid, |cb| unsafe {
        stop(cb);
        (*cb).cycstat &= !TCYC_STA;
    })
}

/// How long until the handler is next due, or would be if it were active.
#[cfg(any(use_func_tk_ref_cyc, use_func_td_ref_cyc))]
unsafe fn left(cb: *const CYCCB) -> RELTIM {
    let mut time = (*cb).cyctmeb.time;
    if !active(cb) && reached(now(), time) {
        time = next_time(cb);
    }
    handler::time_left(time)
}

#[cfg(use_func_tk_ref_cyc)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_cyc(cycid: ID, pk_rcyc: *mut trs_types::T_RCYC) -> ER {
    with(cycid, |cb| unsafe {
        (*pk_rcyc).exinf = (*cb).exinf;
        (*pk_rcyc).lfttim = left(cb);
        (*pk_rcyc).cycstat = (*cb).cycstat;
    })
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_cyclichandler_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_CYCID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = HANDLERS.existing(id)?;
                if (*cb).cycatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_cyc)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_cyc(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| HANDLERS.list(list, nent))
    }

    #[cfg(use_func_td_ref_cyc)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_cyc(cycid: ID, pk_rcyc: *mut trs_types::TD_RCYC) -> ER {
        check::code(check::id(cycid, CNF_MAX_CYCID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = HANDLERS.existing(cycid)?;
                (*pk_rcyc).exinf = (*cb).exinf;
                (*pk_rcyc).lfttim = left(cb);
                (*pk_rcyc).cycstat = (*cb).cycstat;
                Ok(E_OK)
            })
        }))
    }
}
