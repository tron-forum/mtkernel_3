//! ESP32-C6 board support, and the library that the build links.

#![no_std]

mod chip;

use trs_drivers as _;
use trs_kernel as _;
use trs_monitor as _;
use trs_syslib as _;

trs_arch_riscv::port!(chip::Esp32c6);

use trs_types as _;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    trs_arch_riscv::csr::disable_interrupts();
    loop {
        core::hint::spin_loop();
    }
}
