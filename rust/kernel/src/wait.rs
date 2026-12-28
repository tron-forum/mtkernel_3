//! Common routines for waiting (was `kernel/tkernel/wait.c`).
//!
//! # Safety
//! The C callers pass valid pointers, with interrupts disabled.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use trs_types::{
    ATR, ER, E_DLT, E_OK, E_TMOUT, GCB, ID, QUEUE, RELTIM, TA_TPRI, TCB, TMO, TMO_POL, TS_READY,
    TS_SUSPEND, TS_WAIT, TS_WAITSUS,
};

use crate::queue;
use crate::task::{knl_ctxtsk, knl_make_non_ready, knl_make_ready};
use crate::timer::{knl_timer_insert, knl_timer_insert_reltim};

/// The task stops waiting: READY, or still suspended.
unsafe fn make_non_wait(tcb: *mut TCB) {
    if (*tcb).state == TS_WAIT {
        knl_make_ready(tcb);
    } else {
        (*tcb).state = TS_SUSPEND;
    }
}

/// Take the task off the timer and wait queues and end its wait.
unsafe fn release(tcb: *mut TCB) {
    queue::remove(&raw mut (*tcb).wtmeb.queue);
    queue::remove(&raw mut (*tcb).tskque);
    make_non_wait(tcb);
}

unsafe fn run_release_hook(tcb: *mut TCB) {
    if let Some(hook) = (*(*tcb).wspec).rel_wai_hook {
        hook(tcb);
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_wait_release_ok(tcb: *mut TCB) {
    release(tcb);
    *(*tcb).wercd = E_OK;
}

#[no_mangle]
pub unsafe extern "C" fn knl_wait_release_ok_ercd(tcb: *mut TCB, ercd: ER) {
    release(tcb);
    *(*tcb).wercd = ercd;
}

#[no_mangle]
pub unsafe extern "C" fn knl_wait_release_ng(tcb: *mut TCB, ercd: ER) {
    release(tcb);
    run_release_hook(tcb);
    *(*tcb).wercd = ercd;
}

/// The timer's callback. The timer event is already off its queue.
#[no_mangle]
pub unsafe extern "C" fn knl_wait_release_tmout(tcb: *mut TCB) {
    queue::remove(&raw mut (*tcb).tskque);
    make_non_wait(tcb);
    run_release_hook(tcb);
}

unsafe extern "C" fn timed_out(tcb: *mut c_void) {
    knl_wait_release_tmout(tcb.cast());
}

unsafe fn enter_wait() -> *mut TCB {
    let tcb = *knl_ctxtsk.get();
    // An interrupt handler may have changed the state since the call began
    match (*tcb).state {
        TS_READY => {
            knl_make_non_ready(tcb);
            (*tcb).state = TS_WAIT;
        }
        TS_SUSPEND => (*tcb).state = TS_WAITSUS,
        _ => {}
    }
    tcb
}

/// Take a waiting task off the timer and wait queues, leaving it in WAIT, to
/// move it to another wait.
#[cfg(all(use_legacy_api, use_rendezvous))]
pub(crate) unsafe fn cancel(tcb: *mut TCB) {
    queue::remove(&raw mut (*tcb).wtmeb.queue);
    queue::remove(&raw mut (*tcb).tskque);
}

/// Give a task that was taken off its queues a wait with no time limit.
#[cfg(all(use_legacy_api, use_rendezvous))]
pub(crate) unsafe fn wait_forever(tcb: *mut TCB) {
    knl_timer_insert(
        &raw mut (*tcb).wtmeb,
        trs_types::TMO_FEVR,
        Some(timed_out),
        tcb.cast(),
    );
}

/// Put the calling task into WAIT with a timeout.
#[no_mangle]
pub unsafe extern "C" fn knl_make_wait(tmout: TMO, _atr: ATR) {
    let tcb = enter_wait();
    knl_timer_insert(&raw mut (*tcb).wtmeb, tmout, Some(timed_out), tcb.cast());
}

#[no_mangle]
pub unsafe extern "C" fn knl_make_wait_reltim(tmout: RELTIM, _atr: ATR) {
    let tcb = enter_wait();
    knl_timer_insert_reltim(&raw mut (*tcb).wtmeb, tmout, Some(timed_out), tcb.cast());
}

/// Release every waiter of a deleted object with `E_DLT`.
#[no_mangle]
pub unsafe extern "C" fn knl_wait_delete(wait_queue: *mut QUEUE) {
    while !queue::is_empty(wait_queue) {
        let tcb: *mut TCB = (*wait_queue).next.cast();
        release(tcb);
        *(*tcb).wercd = E_DLT;
    }
}

/// The ID of the first waiting task, or 0.
#[no_mangle]
pub unsafe extern "C" fn knl_wait_tskid(wait_queue: *mut QUEUE) -> ID {
    if queue::is_empty(wait_queue) {
        0
    } else {
        (*(*wait_queue).next.cast::<TCB>()).tskid
    }
}

/// Queue by priority, behind the tasks of the same priority.
pub(crate) unsafe fn insert_by_priority(tcb: *mut TCB, head: *mut QUEUE) {
    let mut q = (*head).next;
    while q != head && (*q.cast::<TCB>()).priority <= (*tcb).priority {
        q = (*q).next;
    }
    queue::insert(&raw mut (*tcb).tskque, q);
}

/// Make the calling task wait for the object. Its result is `E_TMOUT` until
/// something releases it.
#[no_mangle]
pub unsafe extern "C" fn knl_gcb_make_wait(gcb: *mut GCB, tmout: TMO) {
    let tcb = *knl_ctxtsk.get();
    *(*tcb).wercd = E_TMOUT;
    if tmout != TMO_POL {
        (*tcb).wid = (*gcb).objid;
        knl_make_wait(tmout, (*gcb).objatr);
        if (*gcb).objatr & TA_TPRI != 0 {
            insert_by_priority(tcb, &raw mut (*gcb).wait_queue);
        } else {
            queue::insert(&raw mut (*tcb).tskque, &raw mut (*gcb).wait_queue);
        }
    }
}

/// Move a waiter to its place for its new priority (`TA_TPRI` objects).
#[no_mangle]
pub unsafe extern "C" fn knl_gcb_change_priority(gcb: *mut GCB, tcb: *mut TCB) {
    queue::remove(&raw mut (*tcb).tskque);
    insert_by_priority(tcb, &raw mut (*gcb).wait_queue);
}

/// The task that would head the wait queue if `tcb` joined it.
#[no_mangle]
pub unsafe extern "C" fn knl_gcb_top_of_wait_queue(gcb: *mut GCB, tcb: *mut TCB) -> *mut TCB {
    if queue::is_empty(&raw const (*gcb).wait_queue) {
        return tcb;
    }
    let first: *mut TCB = (*gcb).wait_queue.next.cast();
    if (*gcb).objatr & TA_TPRI == 0 || (*tcb).priority >= (*first).priority {
        first
    } else {
        tcb
    }
}
