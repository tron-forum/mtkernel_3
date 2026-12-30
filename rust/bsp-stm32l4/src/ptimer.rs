//! Physical timers on TIM2 to TIM5 (was `ptimer_stm32l4.c`).
//!
//! # Safety
//! For privileged code; the pointers must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr::addr_of_mut;

use trs_types::{ER, E_OK, E_PAR, FP, TA_ALM_PTMR, TA_CYC_PTMR, TA_HLNG, T_DINT, T_DPTMR, T_RPTMR};

use crate::intctl::{ClearInt, DisableInt, EnableInt};

const TIMERS: usize = 4;

// What differs between the timers
const BASE: [usize; TIMERS] = [0x4000_0000, 0x4000_0400, 0x4000_0800, 0x4000_0C00];
const INTNO: [u32; TIMERS] = [28, 29, 30, 50];
/// TIM2 and TIM5 count in 32 bits, the others in 16
const WIDE: [bool; TIMERS] = [true, false, false, true];
const PRIORITY: i32 = 5;
const PRESCALER: u16 = 0;
/// The timers' clock, in MHz as the C reported it
const PCLK1_MHZ: u32 = 80;

const CR1: usize = 0x00;
const DIER: usize = 0x0C;
const SR: usize = 0x10;
const CNT: usize = 0x24;
const PSC: usize = 0x28;
const ARR: usize = 0x2C;
const CR1_CEN: u16 = 1 << 0;
const CR1_OPM: u16 = 1 << 3;
const DIER_UIE: u16 = 1 << 0;

#[derive(Clone, Copy)]
struct Timer {
    /// `TA_ALM_PTMR` or `TA_CYC_PTMR`, once started
    mode: u32,
    handler: FP,
    exinf: *mut c_void,
}

static mut TIMER: [Timer; TIMERS] = [Timer {
    mode: u32::MAX,
    handler: None,
    exinf: core::ptr::null_mut(),
}; TIMERS];

unsafe fn timer(index: usize) -> *mut Timer {
    addr_of_mut!(TIMER).cast::<Timer>().add(index)
}

/// The index of timer `ptmrno`, which counts from 1.
fn index(ptmrno: u32) -> Result<usize, ER> {
    match ptmrno as usize {
        n @ 1..=TIMERS => Ok(n - 1),
        _ => Err(E_PAR),
    }
}

fn limit_of(index: usize) -> u32 {
    if WIDE[index] {
        u32::MAX
    } else {
        0xFFFF
    }
}

unsafe fn write16(index: usize, register: usize, value: u16) {
    ((BASE[index] + register) as *mut u16).write_volatile(value);
}

unsafe fn interrupt(intno: u32, index: usize) {
    write16(index, SR, 0);
    ClearInt(intno);
    let timer = timer(index).read_volatile();
    if let Some(handler) = timer.handler {
        // `FP` has no argument; this handler takes `exinf`
        let handler: unsafe extern "C" fn(*mut c_void) = core::mem::transmute(handler);
        handler(timer.exinf);
    }
    if core::ptr::addr_of!((*self::timer(index)).mode).read_volatile() == TA_ALM_PTMR {
        DisableInt(intno);
    }
}

unsafe extern "C" fn interrupt1(intno: u32) {
    interrupt(intno, 0);
}
unsafe extern "C" fn interrupt2(intno: u32) {
    interrupt(intno, 1);
}
unsafe extern "C" fn interrupt3(intno: u32) {
    interrupt(intno, 2);
}
unsafe extern "C" fn interrupt4(intno: u32) {
    interrupt(intno, 3);
}

const HANDLERS: [unsafe extern "C" fn(u32); TIMERS] =
    [interrupt1, interrupt2, interrupt3, interrupt4];

#[no_mangle]
unsafe extern "C" fn StartPhysicalTimer(ptmrno: u32, limit: u32, mode: u32) -> ER {
    extern "C" {
        fn tk_def_int(intno: u32, dint: *const T_DINT) -> ER;
    }
    let Ok(n) = index(ptmrno) else {
        return E_PAR;
    };
    if limit == 0 || mode > TA_CYC_PTMR || limit > limit_of(n) {
        return E_PAR;
    }
    (*timer(n)).mode = mode;

    write16(n, CR1, 0);
    write16(n, PSC, PRESCALER);
    ((BASE[n] + ARR) as *mut u32).write_volatile(limit);

    // `tk_def_int` passes the interrupt number, which `FP` does not show
    let dint = T_DINT {
        intatr: TA_HLNG,
        inthdr: core::mem::transmute::<unsafe extern "C" fn(u32), FP>(HANDLERS[n]),
    };
    let error = tk_def_int(INTNO[n], &dint);
    if error != E_OK {
        return error;
    }
    write16(n, SR, 0);
    write16(n, DIER, DIER_UIE);
    EnableInt(INTNO[n], PRIORITY);

    let one_pulse = if mode == TA_ALM_PTMR { CR1_OPM } else { 0 };
    write16(n, CR1, CR1_CEN | one_pulse);
    E_OK
}

#[no_mangle]
unsafe extern "C" fn StopPhysicalTimer(ptmrno: u32) -> ER {
    let Ok(n) = index(ptmrno) else {
        return E_PAR;
    };
    DisableInt(INTNO[n]);
    write16(n, CR1, 0);
    E_OK
}

#[no_mangle]
unsafe extern "C" fn GetPhysicalTimerCount(ptmrno: u32, count: *mut u32) -> ER {
    let Ok(n) = index(ptmrno) else {
        return E_PAR;
    };
    *count = ((BASE[n] + CNT) as *const u32).read_volatile() & limit_of(n);
    E_OK
}

#[no_mangle]
unsafe extern "C" fn DefinePhysicalTimerHandler(ptmrno: u32, definition: *const T_DPTMR) -> ER {
    let Ok(n) = index(ptmrno) else {
        return E_PAR;
    };
    if definition.is_null() {
        (*timer(n)).handler = None;
    } else {
        (*timer(n)).handler = (*definition).ptmrhdr;
        (*timer(n)).exinf = (*definition).exinf;
    }
    E_OK
}

#[no_mangle]
unsafe extern "C" fn GetPhysicalTimerConfig(ptmrno: u32, config: *mut T_RPTMR) -> ER {
    let Ok(n) = index(ptmrno) else {
        return E_PAR;
    };
    (*config).ptmrclk = PCLK1_MHZ / (u32::from(PRESCALER) + 1);
    // The C looked this up one timer too low, and before the table for timer 1
    (*config).maxcount = limit_of(n);
    (*config).defhdr = 1;
    E_OK
}
