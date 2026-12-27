//! The portable kernel. It is ported from `kernel/tkernel/` module by module.

#![no_std]

/// Placeholder that shows the running C kernel can call into Rust.
/// `tests/api/rust.c` calls it. Remove it when the first real module lands.
#[no_mangle]
pub extern "C" fn knl_rs_scaffold(value: u32) -> u32 {
    value ^ u32::from_be_bytes(*b"Rust")
}
