//! STM32L4 board support: the chip's facts for the CPU layer, the board and the
//! system timer, and the Rust crates gathered into the library that the build
//! links.

#![no_std]

#[cfg(all(target_arch = "arm", feature = "board"))]
mod board;
#[cfg(target_arch = "arm")]
mod intctl;
#[cfg(all(target_arch = "arm", use_ptmr))]
mod ptimer;
mod systick;

use trs_drivers as _;
use trs_kernel as _;
use trs_monitor as _;
use trs_syslib as _;

use trs_types as _;

/// The STM32L476.
#[cfg(target_arch = "arm")]
struct Stm32l4;

#[cfg(target_arch = "arm")]
impl trs_arch_armv7m::Chip for Stm32l4 {
    const PRIORITY_BITS: u32 = 4;
    const MAX_EXTINT_PRIORITY: u32 = 1;
    const SVC_PRIORITY: u32 = 0;
    const SYSTICK_PRIORITY: u32 = 1;
    const PENDSV_PRIORITY: u32 = 15;
    // SRAM1
    const RAM_START: usize = 0x2000_0000;
    const RAM_END: usize = 0x2001_8000;
}

#[cfg(target_arch = "arm")]
trs_arch_armv7m::port!(Stm32l4, irqs = 82);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
