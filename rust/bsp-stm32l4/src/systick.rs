//! The system timer on the Cortex-M SysTick (was in `sys_timer.h`).

use core::ptr::{read_volatile, write_volatile};
use trs_types::{CNF_TIMER_PERIOD, UINT};

const SCB_ICSR: *mut u32 = 0xE000_ED04 as *mut u32;
const ICSR_PENDSTCLR: u32 = 1 << 25;
const SYST_CSR: *mut u32 = 0xE000_E010 as *mut u32;
const SYST_RVR: *mut u32 = 0xE000_E014 as *mut u32;
const SYST_CVR: *mut u32 = 0xE000_E018 as *mut u32;
/// Set when the count has reloaded; reading it clears it
const CSR_COUNTFLAG: u32 = 1 << 16;
/// Count the processor clock, and interrupt
const CSR_SETUP: u32 = 0b110;
const CSR_ENABLE: u32 = 0b001;
/// The system timer's clock: HCLK, 80 MHz
const TMCLK_KHZ: u32 = 80_000;

extern "C" {
    fn disint() -> UINT;
    fn set_basepri(state: UINT);
}

#[no_mangle]
unsafe extern "C" fn knl_start_hw_timer() {
    let state = disint();
    write_volatile(SYST_CSR, CSR_SETUP);
    write_volatile(SYST_RVR, CNF_TIMER_PERIOD as u32 * TMCLK_KHZ - 1);
    write_volatile(SYST_CSR, CSR_SETUP | CSR_ENABLE);
    set_basepri(state);
}

#[no_mangle]
unsafe extern "C" fn knl_clear_hw_timer_interrupt() {
    read_volatile(SYST_CSR); // Clears COUNTFLAG
    write_volatile(SCB_ICSR, ICSR_PENDSTCLR);
}

#[no_mangle]
extern "C" fn knl_end_of_hw_timer_interrupt() {}

#[no_mangle]
unsafe extern "C" fn knl_terminate_hw_timer() {
    write_volatile(SYST_CSR, 0);
}

/// Nanoseconds since the last tick the kernel counted, which may be more than
/// a period if a tick is pending.
#[no_mangle]
unsafe extern "C" fn knl_get_hw_timer_nsec() -> u32 {
    let count = || read_volatile(SYST_CVR) & 0x00FF_FFFF;
    let reloaded = || read_volatile(SYST_CSR) & CSR_COUNTFLAG != 0;

    let state = disint();
    let reload = read_volatile(SYST_RVR);
    let mut wrapped = reloaded();
    let mut left = count();
    if !wrapped {
        // It may have reloaded since
        wrapped = reloaded();
        if wrapped {
            left = count();
        }
    }
    set_basepri(state);

    let mut elapsed = reload - left;
    if wrapped {
        elapsed += reload + 1;
    }
    (u64::from(elapsed) * 1_000_000 / u64::from(TMCLK_KHZ)) as u32
}
