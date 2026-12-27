//! CPU layer for Armv7-M. Still C and assembly; see
//! `kernel/sysdepend/cpu/core/armv7m/`.

#![no_std]

/// `dispatch.S` reaches into the task control block with the offsets in
/// `offset.h`. These hold the Rust layout to the same numbers.
#[cfg(target_arch = "arm")]
mod offset {
    use core::mem::offset_of;
    use trs_types::{CTXB, TCB};

    const _: () = assert!(offset_of!(TCB, tskid) == 8);
    const _: () = assert!(offset_of!(TCB, tskatr) == 16);
    const _: () = assert!(offset_of!(TCB, tskctxb) == 24);
    const _: () = assert!(offset_of!(TCB, state) == 39);
    const _: () = assert!(offset_of!(CTXB, ssp) == 0);
}
