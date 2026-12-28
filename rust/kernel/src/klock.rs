//! Kernel object lock (was `kernel/tkernel/klock.c`). The holder runs before
//! every other task. Locks do not nest.
//!
//! # Safety
//! `loc` must be a valid lock, and the caller a task.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{KLOCKED, KLOCKWAIT, OBJLOCK, TCB};

use crate::cpu::critical_section;
use crate::task::{knl_ctxtsk, knl_schedtsk, ready_queue};
use crate::{queue, ready_queue as rdyq};

/// Take the lock. Do not call from a critical section.
#[no_mangle]
pub unsafe extern "C" fn knl_LockOBJ(loc: *mut OBJLOCK) {
    loop {
        let locked = critical_section(|| {
            let tcb = *knl_ctxtsk.get();
            if (*tcb).klock & KLOCKED != 0 {
                return true;
            }
            // A null link marks a free lock
            if (*loc).wtskq.next.is_null() {
                queue::init(&raw mut (*loc).wtskq);
                (*tcb).klock |= KLOCKED;
                (*ready_queue()).klocktsk = tcb;
                true
            } else {
                rdyq::delete(ready_queue(), tcb);
                (*tcb).klock |= KLOCKWAIT;
                queue::insert(&raw mut (*tcb).tskque, &raw mut (*loc).wtskq);
                *knl_schedtsk.get() = rdyq::top(ready_queue());
                false
            }
        });
        // The wait can end without the lock, so check again
        if locked {
            break;
        }
    }
}

/// Release the lock, passing it to the first waiter.
#[no_mangle]
pub unsafe extern "C" fn knl_UnlockOBJ(loc: *mut OBJLOCK) {
    critical_section(|| {
        (**knl_ctxtsk.get()).klock &= !KLOCKED;
        (*ready_queue()).klocktsk = ptr::null_mut();

        let tcb: *mut TCB = queue::remove_next(&raw mut (*loc).wtskq).cast();
        if tcb.is_null() {
            (*loc).wtskq.next = ptr::null_mut();
        } else {
            (*tcb).klock &= !KLOCKWAIT;
            (*tcb).klock |= KLOCKED;
            rdyq::insert_top(ready_queue(), tcb);
        }
        *knl_schedtsk.get() = rdyq::top(ready_queue());
    });
}
