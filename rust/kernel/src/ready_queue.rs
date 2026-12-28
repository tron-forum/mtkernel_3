//! The ready queue (`kernel/tkernel/ready_queue.h`): a queue per priority, and
//! a bitmap of the priorities that have tasks.
//!
//! # Safety
//! Call with interrupts disabled, with valid pointers.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{CNF_MAX_TSKPRI, INT, KLOCKED, KLOCKWAIT, RDYQUE, TCB};

use crate::queue;
use crate::tstdlib::{knl_bitclr, knl_bitsearch1, knl_bitset};

const NUM_TSKPRI: INT = CNF_MAX_TSKPRI;

pub unsafe fn initialize(rq: *mut RDYQUE) {
    (*rq).top_priority = NUM_TSKPRI;
    for i in 0..NUM_TSKPRI as usize {
        queue::init(&raw mut (*rq).tskque[i]);
    }
    (*rq).null = ptr::null_mut();
    (*rq).klocktsk = ptr::null_mut();
    (*rq).bitmap = [0; (NUM_TSKPRI as usize).div_ceil(32)];
}

/// The task to run.
pub unsafe fn top(rq: *mut RDYQUE) -> *mut TCB {
    // A task holding a kernel lock comes before every priority
    if !(*rq).klocktsk.is_null() {
        return (*rq).klocktsk;
    }
    // When the queue is empty this reads the `null` member after the array
    let top = (*rq).top_priority as usize;
    (*(&raw mut (*rq).tskque).cast::<trs_types::QUEUE>().add(top))
        .next
        .cast()
}

unsafe fn mark(rq: *mut RDYQUE, tcb: *mut TCB, priority: INT) {
    knl_bitset((&raw mut (*rq).bitmap).cast(), priority);
    if (*tcb).klock & KLOCKED != 0 {
        (*rq).klocktsk = tcb;
    }
}

/// Add at the end of the task's priority. True if it is now the highest.
pub unsafe fn insert(rq: *mut RDYQUE, tcb: *mut TCB) -> bool {
    let priority = INT::from((*tcb).priority);
    queue::insert(
        &raw mut (*tcb).tskque,
        &raw mut (*rq).tskque[priority as usize],
    );
    mark(rq, tcb, priority);
    let higher = priority < (*rq).top_priority;
    if higher {
        (*rq).top_priority = priority;
    }
    higher
}

/// Add at the head of the task's priority.
pub unsafe fn insert_top(rq: *mut RDYQUE, tcb: *mut TCB) {
    let priority = INT::from((*tcb).priority);
    queue::insert(&raw mut (*tcb).tskque, (*rq).tskque[priority as usize].next);
    mark(rq, tcb, priority);
    if priority < (*rq).top_priority {
        (*rq).top_priority = priority;
    }
}

pub unsafe fn delete(rq: *mut RDYQUE, tcb: *mut TCB) {
    let priority = INT::from((*tcb).priority);
    if (*rq).klocktsk == tcb {
        (*rq).klocktsk = ptr::null_mut();
    }

    queue::remove(&raw mut (*tcb).tskque);
    if (*tcb).klock & KLOCKWAIT != 0 {
        // It was waiting for a kernel lock, not in the ready queue
        (*tcb).klock &= !KLOCKWAIT;
        return;
    }
    if !queue::is_empty(&raw const (*rq).tskque[priority as usize]) {
        return;
    }

    let bitmap = (&raw mut (*rq).bitmap).cast();
    knl_bitclr(bitmap, priority);
    if priority != (*rq).top_priority {
        return;
    }
    let next = knl_bitsearch1(bitmap, priority, NUM_TSKPRI - priority);
    (*rq).top_priority = if next >= 0 {
        priority + next
    } else {
        NUM_TSKPRI
    };
}

/// Move the first task of `priority` to the end.
pub unsafe fn rotate(rq: *mut RDYQUE, priority: INT) {
    let head = &raw mut (*rq).tskque[priority as usize];
    let first = queue::remove_next(head);
    if !first.is_null() {
        queue::insert(first, head);
    }
}
