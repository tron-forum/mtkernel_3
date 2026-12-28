//! Timer control (was `kernel/tkernel/timer.c`): the software clock and the
//! queue of timer events, in time order.
//!
//! # Safety
//! The C callers pass valid timer event blocks, with interrupts disabled.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]
// The C names, which the remaining C code uses
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use core::mem::MaybeUninit;
use trs_types::{ABSTIM, CBACK, CNF_TIMER_PERIOD, ER, E_OK, QUEUE, RELTIM, TMEB, TMO, TMO_FEVR};

use crate::cpu::{critical_section, KernelCell};
use crate::queue;

const TIMER_PERIOD: u32 = CNF_TIMER_PERIOD as u32;
/// Times within this much after another count as later, despite wrapping.
const ABSTIM_DIFF_MIN: ABSTIM = 0x7FFF_FFFF;

/// Milliseconds since the system started (`LSYSTIM`).
#[no_mangle]
pub static knl_current_time: KernelCell<i64> = KernelCell::new(0);

/// What to add to `knl_current_time` to get the set time.
#[no_mangle]
pub static knl_real_time_ofs: KernelCell<i64> = KernelCell::new(0);

#[no_mangle]
pub static knl_timer_queue: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());

fn timer_queue() -> *mut QUEUE {
    knl_timer_queue.get().cast()
}

extern "C" {
    // Implemented by the board
    fn knl_start_hw_timer();
    fn knl_clear_hw_timer_interrupt();
    fn knl_end_of_hw_timer_interrupt();
    #[cfg(use_shutdown)]
    fn knl_terminate_hw_timer();
}

#[no_mangle]
pub unsafe extern "C" fn knl_timer_startup() -> ER {
    *knl_current_time.get() = 0;
    *knl_real_time_ofs.get() = 0;
    queue::init(timer_queue());
    knl_start_hw_timer();
    E_OK
}

#[cfg(use_shutdown)]
#[no_mangle]
pub unsafe extern "C" fn knl_timer_shutdown() {
    knl_terminate_hw_timer();
}

unsafe fn now() -> ABSTIM {
    *knl_current_time.get() as ABSTIM
}

unsafe fn enqueue(event: *mut TMEB) {
    // Compare times as distances from a point well in the past
    let origin = now().wrapping_sub(ABSTIM_DIFF_MIN);
    let time = (*event).time.wrapping_sub(origin);
    let head = timer_queue();
    let mut q = (*head).next;
    while q != head && time >= (*q.cast::<TMEB>()).time.wrapping_sub(origin) {
        q = (*q).next;
    }
    queue::insert(&raw mut (*event).queue, q);
}

/// The expiry time for a timeout starting now. A period is added so that the
/// wait is never shorter than asked.
unsafe fn after(tmout: u32) -> ABSTIM {
    now().wrapping_add(tmout).wrapping_add(TIMER_PERIOD)
}

/// Call `callback(arg)` after `tmout`. With `TMO_FEVR` the event is only made
/// safe to delete.
#[no_mangle]
pub unsafe extern "C" fn knl_timer_insert(
    event: *mut TMEB,
    tmout: TMO,
    callback: CBACK,
    arg: *mut c_void,
) {
    (*event).callback = callback;
    (*event).arg = arg;
    if tmout == TMO_FEVR {
        queue::init(&raw mut (*event).queue);
    } else {
        (*event).time = after(tmout as u32);
        enqueue(event);
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_timer_insert_reltim(
    event: *mut TMEB,
    tmout: RELTIM,
    callback: CBACK,
    arg: *mut c_void,
) {
    (*event).callback = callback;
    (*event).arg = arg;
    (*event).time = after(tmout);
    enqueue(event);
}

/// Call `callback(arg)` at `time`, in system operation time.
#[no_mangle]
pub unsafe extern "C" fn knl_timer_insert_abs(
    event: *mut TMEB,
    time: ABSTIM,
    callback: CBACK,
    arg: *mut c_void,
) {
    (*event).callback = callback;
    (*event).arg = arg;
    (*event).time = time;
    enqueue(event);
}

/// Charge the period to the running task.
#[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
unsafe fn account() {
    let tcb = *crate::task::knl_ctxtsk.get();
    if !tcb.is_null() {
        if (*tcb).sysmode > 0 {
            (*tcb).stime = (*tcb).stime.wrapping_add(TIMER_PERIOD);
        } else {
            (*tcb).utime = (*tcb).utime.wrapping_add(TIMER_PERIOD);
        }
    }
}

/// The system timer interrupt: advance the clock and run the events that are
/// due.
#[no_mangle]
pub unsafe extern "C" fn knl_timer_handler() {
    knl_clear_hw_timer_interrupt();
    critical_section(|| {
        let time = knl_current_time.get();
        *time += i64::from(TIMER_PERIOD);
        let current = now();
        #[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
        account();

        let head = timer_queue();
        while !queue::is_empty(head) {
            let event: *mut TMEB = (*head).next.cast();
            if current.wrapping_sub((*event).time) > ABSTIM_DIFF_MIN {
                break;
            }
            queue::remove(&raw mut (*event).queue);
            if let Some(callback) = (*event).callback {
                callback((*event).arg);
            }
        }
    });
    knl_end_of_hw_timer_interrupt();
}
