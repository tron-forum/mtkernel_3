//! The C kernel's symbols that the CPU layer uses.

use core::ffi::c_void;

pub const DDS_ENABLE: i32 = 0;
pub const DDS_DISABLE_IMPLICIT: i32 = 1;

/// Task control block; only the context pointer is used here.
#[repr(C)]
pub struct Tcb {
    _head: [u8; 24],
    /// `tskctxb.ssp`; cpu_task.h asserts this offset.
    pub ssp: *mut c_void,
}

extern "C" {
    pub static mut knl_ctxtsk: *mut Tcb;
    pub static mut knl_schedtsk: *mut Tcb;
    pub static mut knl_dispatch_disabled: i32;
    pub static mut knl_lowpow_discnt: u32;

    pub fn low_pow();
    pub fn knl_timer_handler();
    pub fn knl_unhandled_trap(mcause: u32);
}
