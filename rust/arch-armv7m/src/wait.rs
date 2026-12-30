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
    // The reload value covers one timer period, so the ticks to wait are
    // `max * usec / period`. That product overflows 32 bits for waits above
    // about 5 ms (800,000 * 10,000 at 80 MHz).
    //
    // Widening to 64 bits fixes it, but the Cortex-M has no 64-bit divide
    // instruction, so it costs a library call on every wait:
    //
    // let period = u64::from(CNF_TIMER_PERIOD as u32 * 1000);
    // let mut remaining = (u64::from(max) * u64::from(usec) / period) as u32 + 1;
    //
    // Instead, split `max` into whole periods and a remainder and scale each.
    // This gives the same result in 32 bits: `usec` is at most STEP and the
    // remainder is less than `period`, so neither product can overflow.
    let period = CNF_TIMER_PERIOD as u32 * 1000;
    let mut remaining = max / period * usec + max % period * usec / period + 1;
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
