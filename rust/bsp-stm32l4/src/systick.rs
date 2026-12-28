//! The system timer on the Cortex-M SysTick (was in `sys_timer.h`).

use core::ptr::{read_volatile, write_volatile};
use trs_types::{CNF_TIMER_PERIOD, UINT};

const SCB_ICSR: *mut u32 = 0xE000_ED04 as *mut u32;
const ICSR_PENDSTCLR: u32 = 1 << 25;
const SYST_CSR: *mut u32 = 0xE000_E010 as *mut u32;
const SYST_RVR: *mut u32 = 0xE000_E014 as *mut u32;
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
