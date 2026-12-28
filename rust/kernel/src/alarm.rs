//! Alarm handlers (was part of `kernel/tkernel/time_calls.c`). A handler runs
//! once, a given time after it is started.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use trs_types::{
    ATR, CNF_MAX_ALMID, ER, E_LIMIT, E_OK, FP, ID, INT, QUEUE, RELTIM, TALM_STA, TALM_STP, TA_HLNG,
    TMEB, T_CALM, UINT,
};

use crate::check;
use crate::cpu::{as_handler, critical_section, interrupts_enabled};
use crate::handler::{self, check_reltim, now, TIMER_PERIOD};
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::timer::knl_timer_insert_abs;

/// Alarm handler control block. It starts as a `GCB` does, although nothing
/// waits for one.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct ALMCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    almid: ID,
    exinf: *mut c_void,
    almatr: ATR,
    almhdr: FP,
    almstat: UINT,
    /// On the timer queue while the alarm is active
    almtmeb: TMEB,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(ALMCB, almid, almatr);

static HANDLERS: Table<ALMCB, { CNF_MAX_ALMID as usize }> = Table::new();

unsafe fn active(cb: *const ALMCB) -> bool {
    (*cb).almstat & TALM_STA != 0
}

unsafe fn stop(cb: *mut ALMCB) {
    if active(cb) {
        queue::remove(&raw mut (*cb).almtmeb.queue);
        (*cb).almstat &= !TALM_STA;
    }
}

/// The timer's callback, with interrupts disabled.
unsafe extern "C" fn due(cb: *mut c_void) {
    let cb: *mut ALMCB = cb.cast();
    (*cb).almstat &= !TALM_STA;
    let (handler, exinf) = ((*cb).almhdr, (*cb).exinf);
    interrupts_enabled(|| handler::call(handler, exinf));
}

#[no_mangle]
pub unsafe extern "C" fn knl_alarmhandler_initialize() -> ER {
    HANDLERS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_alm(pk_calm: *const T_CALM) -> ID {
    check::code(create(&*pk_calm))
}

unsafe fn create(packet: &T_CALM) -> Result<ID, ER> {
    let mut valid = TA_HLNG;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.almatr, valid)?;
    check::par(packet.almhdr.is_some())?;

    critical_section(|| {
        let (cb, almid) = HANDLERS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).almatr = packet.almatr;
        (*cb).almhdr = packet.almhdr;
        (*cb).almstat = TALM_STP;
        #[cfg(use_object_name)]
        if packet.almatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(almid)
    })
}

/// Run `f` on a handler that exists, in a critical section.
unsafe fn with(almid: ID, f: impl FnOnce(*mut ALMCB)) -> Result<ER, ER> {
    critical_section(|| {
        f(HANDLERS.existing(almid)?);
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_del_alm)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_alm(almid: ID) -> ER {
    check::code(check::id(almid, CNF_MAX_ALMID).and_then(|()| {
        with(almid, |cb| unsafe {
            stop(cb);
            HANDLERS.delete(cb);
        })
    }))
}

/// Start or restart an alarm. A time of 0 runs the handler at once.
#[no_mangle]
pub unsafe extern "C" fn tk_sta_alm(almid: ID, almtim: RELTIM) -> ER {
    check::code(
        check::id(almid, CNF_MAX_ALMID)
            .and_then(|()| check_reltim(almtim))
            .and_then(|()| {
                with(almid, |cb| unsafe {
                    stop(cb);
                    if almtim > 0 {
                        let time = now().wrapping_add(almtim).wrapping_add(TIMER_PERIOD);
                        knl_timer_insert_abs(&raw mut (*cb).almtmeb, time, Some(due), cb.cast());
                        (*cb).almstat |= TALM_STA;
                    } else {
                        let (handler, exinf) = ((*cb).almhdr, (*cb).exinf);
                        as_handler(|| handler::call(handler, exinf));
                    }
                })
            }),
    )
}

#[cfg(use_func_tk_stp_alm)]
#[no_mangle]
pub unsafe extern "C" fn tk_stp_alm(almid: ID) -> ER {
    check::code(
        check::id(almid, CNF_MAX_ALMID).and_then(|()| with(almid, |cb| unsafe { stop(cb) })),
    )
}

/// How long until the handler is due, or 0 if it is not active.
#[cfg(any(use_func_tk_ref_alm, use_func_td_ref_alm))]
unsafe fn left(cb: *const ALMCB) -> RELTIM {
    if active(cb) {
        handler::time_left((*cb).almtmeb.time)
    } else {
        0
    }
}

#[cfg(use_func_tk_ref_alm)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_alm(almid: ID, pk_ralm: *mut trs_types::T_RALM) -> ER {
    check::code(check::id(almid, CNF_MAX_ALMID).and_then(|()| {
        with(almid, |cb| unsafe {
            (*pk_ralm).exinf = (*cb).exinf;
            (*pk_ralm).lfttim = left(cb);
            (*pk_ralm).almstat = (*cb).almstat;
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_alarmhandler_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_ALMID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = HANDLERS.existing(id)?;
                if (*cb).almatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_alm)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_alm(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| HANDLERS.list(list, nent))
    }

    #[cfg(use_func_td_ref_alm)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_alm(almid: ID, pk_ralm: *mut trs_types::TD_RALM) -> ER {
        check::code(check::id(almid, CNF_MAX_ALMID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = HANDLERS.existing(almid)?;
                (*pk_ralm).exinf = (*cb).exinf;
                (*pk_ralm).lfttim = left(cb);
                (*pk_ralm).almstat = (*cb).almstat;
                Ok(E_OK)
            })
        }))
    }
}
