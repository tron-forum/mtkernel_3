//! Intrusive doubly linked ring queues (`include/sys/queue.h`), for the kernel
//! code ported to Rust. C code keeps using the header's inline functions on the
//! same structures.
//!
//! # Safety
//! Every queue pointer, and every link reachable from it, must be valid, and
//! nothing else may change the queue during the call (the kernel holds its
//! lock or has interrupts disabled).

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::QUEUE;

/// Make `que` empty, or an entry that is in no queue.
pub unsafe fn init(que: *mut QUEUE) {
    (*que).next = que;
    (*que).prev = que;
}

pub unsafe fn is_empty(que: *const QUEUE) -> bool {
    ptr::eq((*que).next, que)
}

/// Insert `entry` just before `que`: at the end, if `que` is the queue's head.
pub unsafe fn insert(entry: *mut QUEUE, que: *mut QUEUE) {
    (*entry).prev = (*que).prev;
    (*entry).next = que;
    (*(*que).prev).next = entry;
    (*que).prev = entry;
}

/// Take `entry` out of its queue. Its own links are left as they were, so
/// [`init`] it before removing it again.
pub unsafe fn remove(entry: *mut QUEUE) {
    if !is_empty(entry) {
        (*(*entry).prev).next = (*entry).next;
        (*(*entry).next).prev = (*entry).prev;
    }
}

/// Take out and return the entry after `que`, or null if the queue is empty.
pub unsafe fn remove_next(que: *mut QUEUE) -> *mut QUEUE {
    if is_empty(que) {
        return ptr::null_mut();
    }
    let entry = (*que).next;
    (*que).next = (*entry).next;
    (*(*entry).next).prev = que;
    entry
}

/// For the test that compares these with the C functions.
#[cfg(feature = "test-exports")]
mod exports {
    use super::*;

    #[no_mangle]
    unsafe extern "C" fn knl_rs_que_init(que: *mut QUEUE) {
        init(que);
    }

    #[no_mangle]
    unsafe extern "C" fn knl_rs_que_empty(que: *const QUEUE) -> trs_types::BOOL {
        is_empty(que).into()
    }

    #[no_mangle]
    unsafe extern "C" fn knl_rs_que_insert(entry: *mut QUEUE, que: *mut QUEUE) {
        insert(entry, que);
    }

    #[no_mangle]
    unsafe extern "C" fn knl_rs_que_remove(entry: *mut QUEUE) {
        remove(entry);
    }

    #[no_mangle]
    unsafe extern "C" fn knl_rs_que_remove_next(que: *mut QUEUE) -> *mut QUEUE {
        remove_next(que)
    }
}
