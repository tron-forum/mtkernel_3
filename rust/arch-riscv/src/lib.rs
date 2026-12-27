//! CPU layer of the kernel for 32-bit RISC-V, in machine mode.
//!
//! The kernel is still C. These are the functions its CPU-dependent headers
//! declare. What differs between chips is behind the [`Chip`] trait; a board
//! crate implements it and calls [`port!`] once.

#![no_std]

pub mod context;
pub mod csr;
pub mod kernel;
pub mod trap;

/// What the trap handling needs from a chip's interrupt controller.
pub trait Chip {
    /// Interrupt line of the software interrupt that requests a dispatch.
    const DISPATCH_LINE: u32;
    /// Its priority, which must be the lowest in use.
    const DISPATCH_PRIORITY: u32;
    /// The threshold that lets every priority in use through.
    const BASE_THRESHOLD: u32;

    fn threshold() -> u32;
    fn set_threshold(value: u32);
    fn priority(line: u32) -> u32;

    fn request_dispatch();
    fn clear_dispatch();
    fn dispatch_requested() -> bool;

    /// # Safety
    /// Call once, with interrupts disabled.
    unsafe fn init_interrupts();

    /// Call the handler for an interrupt line. Interrupts are enabled.
    ///
    /// # Safety
    /// Call from the trap handler only.
    unsafe fn handle(line: u32);
}

/// The memory the kernel allocates from, as the linker script lays it out.
mod memory {
    use core::ptr::addr_of;

    extern "C" {
        static __heap_start: u8;
        static __heap_end: u8;
    }

    #[no_mangle]
    static mut knl_lowmem_top: *const u8 = addr_of!(__heap_start);
    #[no_mangle]
    static mut knl_lowmem_limit: *const u8 = addr_of!(__heap_end);
}
