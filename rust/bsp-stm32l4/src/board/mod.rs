//! The STM32L4 IoT-Engine board (was `kernel/sysdepend/iote_stm32l4/`): clocks
//! and pins at reset, and what the kernel asks of a board after that.

mod clock;

use trs_types::{ER, E_NOSPT, E_OK, E_PAR, W};

/// Peripheral clock enable registers and their values.
const MODULE_CLOCKS: [(usize, u32); 3] = {
    const RCC_AHB2ENR: usize = 0x4002_104C;
    const RCC_APB1ENR1: usize = 0x4002_1058;
    const RCC_APB2ENR: usize = 0x4002_1060;
    [
        // GPIO ports: D for the console, or A to D for the sample drivers
        (RCC_AHB2ENR, if cfg!(use_sdev_drv) { 0xF } else { 0x8 }),
        (RCC_APB1ENR1, 0x0002_000F),
        (RCC_APB2ENR, 0x0000_0001),
    ]
};

const GPIOD: usize = 0x4800_0C00;
const MODER: usize = 0x00;
const OTYPER: usize = 0x04;
const OSPEEDR: usize = 0x08;
const PUPDR: usize = 0x0C;
const AFRL: usize = 0x20;
const AFRH: usize = 0x24;

/// Pin functions: the console's two pins on port D.
#[cfg(not(use_sdev_drv))]
const PINS: &[(usize, u32)] = &[
    (GPIOD + MODER, 0x0000_2800),
    (GPIOD + OTYPER, 0x0000_0000),
    (GPIOD + OSPEEDR, 0x0000_1400),
    (GPIOD + PUPDR, 0x0000_1400),
    (GPIOD + AFRH, 0x0000_0000),
    (GPIOD + AFRL, 0x0770_0000),
];

/// Pin functions for the console and the sample device drivers.
#[cfg(use_sdev_drv)]
const PINS: &[(usize, u32)] = {
    const GPIOA: usize = 0x4800_0000;
    const GPIOB: usize = 0x4800_0400;
    const GPIOC: usize = 0x4800_0800;
    /// Connects a pin to the ADC
    const ASCR: usize = 0x2C;
    &[
        (GPIOA + MODER, 0xABFF_FFFF),
        (GPIOA + OTYPER, 0x0000_0000),
        (GPIOA + OSPEEDR, 0x0C00_0000),
        (GPIOA + PUPDR, 0x6400_0000),
        (GPIOA + AFRL, 0x0000_0000),
        (GPIOA + AFRH, 0x0000_0000),
        (GPIOA + ASCR, 0x0000_0017),
        (GPIOB + MODER, 0xFFAA_FFBF),
        (GPIOB + OTYPER, 0x0000_0F00),
        (GPIOB + OSPEEDR, 0x00FF_0000),
        (GPIOB + PUPDR, 0x0055_0100),
        (GPIOB + AFRL, 0x0000_0000),
        (GPIOB + AFRH, 0x0000_4444),
        (GPIOB + ASCR, 0x0000_0002),
        (GPIOC + MODER, 0xFFFF_FFFF),
        (GPIOC + OTYPER, 0x0000_0000),
        (GPIOC + OSPEEDR, 0x0000_0000),
        (GPIOC + PUPDR, 0x0000_0000),
        (GPIOC + AFRL, 0x0000_0000),
        (GPIOC + AFRH, 0x0000_0000),
        (GPIOC + ASCR, 0x0000_0018),
        (GPIOD + MODER, 0x4044_2800),
        (GPIOD + OTYPER, 0x0000_0000),
        (GPIOD + OSPEEDR, 0x0000_1400),
        (GPIOD + PUPDR, 0x0000_1400),
        // As the C had it: AFRL twice, where the first was likely meant
        // for AFRH, which keeps its reset value of 0
        (GPIOD + AFRL, 0x0000_0000),
        (GPIOD + AFRL, 0x0770_0000),
    ]
};

/// Set up clocks and pins. The reset code calls this first, before `.data` and
/// `.bss` exist, so it may use constants only.
#[no_mangle]
unsafe extern "C" fn knl_startup_hw() {
    clock::start();

    for &(address, value) in &MODULE_CLOCKS {
        let register = address as *mut u32;
        register.write_volatile(value);
        while register.read_volatile() != value {}
    }

    for &(address, value) in PINS {
        (address as *mut u32).write_volatile(value);
    }
}

/// There is nothing to turn off: stop with interrupts disabled.
#[cfg(use_shutdown)]
#[no_mangle]
unsafe extern "C" fn knl_shutdown_hw() -> ! {
    extern "C" {
        fn disint() -> u32;
    }
    disint();
    loop {
        core::hint::spin_loop();
    }
}

/// None of the restart modes is supported.
#[no_mangle]
extern "C" fn knl_restart_hw(mode: W) -> ER {
    let message = match mode {
        -1 => c"\n<< SYSTEM RESET & RESTART >>\n",
        -2 => c"\n<< SYSTEM FAST RESTART >>\n",
        -3 => c"\n<< SYSTEM RESTART >>\n",
        _ => return E_PAR,
    };
    #[cfg(all(use_system_message, use_tmonitor))]
    {
        extern "C" {
            fn tm_putstring(text: *const u8) -> i32;
        }
        unsafe {
            tm_putstring(message.as_ptr().cast());
        }
    }
    let _ = message;
    E_NOSPT
}

#[no_mangle]
extern "C" fn knl_init_device() -> ER {
    E_OK
}

/// The sample drivers are not started here. The C meant to, but never saw the
/// `DEVCNF_USE_*` settings, so an application calls their `dev_init_*` itself.
#[no_mangle]
extern "C" fn knl_start_device() -> ER {
    E_OK
}

#[cfg(use_shutdown)]
#[no_mangle]
extern "C" fn knl_finish_device() -> ER {
    E_OK
}

/// Called when there is no task to run. This board does not sleep.
#[no_mangle]
extern "C" fn low_pow() {}

/// `tk_set_pow` suspend. This board does not power off.
#[no_mangle]
extern "C" fn off_pow() {}
