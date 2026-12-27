//! CPU layer of the kernel for 32-bit RISC-V, in machine mode.
//!
//! The kernel is still C. These are the functions its CPU-dependent headers
//! declare. Code common to RISC-V chips is here and in `context` and `trap`;
//! everything that differs between chips is behind `chip`.

#![no_std]

mod context;
mod csr;
mod kernel;
mod trap;

#[cfg(feature = "esp32c6")]
#[path = "esp32c6.rs"]
mod chip;

#[cfg(not(feature = "esp32c6"))]
compile_error!("no chip selected");

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    csr::disable_interrupts();
    loop {}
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
