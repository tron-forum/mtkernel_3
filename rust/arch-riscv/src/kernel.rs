//! The C kernel's symbols that the CPU layer uses.

pub use trs_types::{DDS_DISABLE_IMPLICIT, DDS_ENABLE, TCB};

extern "C" {
    pub static mut knl_ctxtsk: *mut TCB;
    pub static mut knl_schedtsk: *mut TCB;
    pub static mut knl_dispatch_disabled: i32;
    pub static mut knl_lowpow_discnt: u32;

    pub fn low_pow();
    pub fn knl_timer_handler();
    pub fn knl_unhandled_trap(mcause: u32);
}
