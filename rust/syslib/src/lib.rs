//! The system library (libtk): the parts every processor shares (was
//! `lib/libtk/`). Interrupt control and busy waits are in the CPU and board
//! crates.
//!
//! # Safety
//! The pointers come from the application, which must pass valid ones: a lock
//! it has created, or memory it got from these functions.

#![no_std]
// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

#[cfg(use_fast_lock)]
mod fastlock;
#[cfg(use_multi_lock)]
mod fastmlock;
#[cfg(use_imalloc)]
mod memory;

/// `SetOBJNAME`: the first four bytes of `exinf` name the object.
#[cfg(any(use_fast_lock, use_multi_lock))]
fn object_name(name: &[u8; 4]) -> *mut core::ffi::c_void {
    u32::from_ne_bytes(*name) as usize as *mut core::ffi::c_void
}
