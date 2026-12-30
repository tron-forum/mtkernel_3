//! Busy waits, counted on the SysTick (was `wusec_armv7m.c`).
//!
//! # Safety
//! For privileged code, with the SysTick running.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::CNF_TIMER_PERIOD;

const SYST_RVR: *const u32 = 0xE000_E014 as *const u32;
const SYST_CVR: *const u32 = 0xE000_E018 as *const u32;
/// Longer waits are made of this many microseconds at a time
const STEP: u32 = 10_000;

unsafe fn wait_us(usec: u32) {
    let max = SYST_RVR.read_volatile();
    // As the C had it: this product overflows above about 5 ms, so such a
    // wait ends early
    let mut remaining = max.wrapping_mul(usec) / (CNF_TIMER_PERIOD as u32 * 1000) + 1;
    let count = || SYST_CVR.read_volatile() & 0x00FF_FFFF;

    let mut current = count();
    loop {
        let previous = current;
        current = count();
        let elapsed = if previous >= current {
            previous - current
        } else {
            previous.wrapping_add(max) - current
        };
        if elapsed >= remaining {
            break;
        }
        remaining -= elapsed;
    }
}

#[no_mangle]
pub unsafe extern "C" fn WaitUsec(mut usec: u32) {
    while usec >= STEP {
        wait_us(STEP);
        usec -= STEP;
    }
    wait_us(usec);
}

#[no_mangle]
pub unsafe extern "C" fn WaitNsec(mut nsec: u32) {
    while nsec >= STEP * 1000 {
        wait_us(STEP);
        nsec -= STEP * 1000;
    }
    wait_us(nsec / 1000 + 1);
}
