//! STM32L4 board support: the system timer, and the Rust crates gathered into
//! the library that the build links. The rest of the board and CPU code is C.

#![no_std]

mod systick;

use trs_arch_armv7m as _;
use trs_drivers as _;
use trs_kernel as _;
use trs_monitor as _;
use trs_syslib as _;

use trs_types as _;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
