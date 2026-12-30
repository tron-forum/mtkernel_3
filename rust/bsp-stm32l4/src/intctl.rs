//! Interrupt control (was `int_stm32l4.c`). Numbers up to 81 are the NVIC's;
//! 200 to 239 are the lines of the external interrupt controller (EXTI).
//!
//! # Safety
//! For privileged code only.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_arch_armv7m::intmask;

use crate::Stm32l4;

const MAX_NVIC_INTNO: u32 = 81;
const MIN_EXTI_INTNO: u32 = 200;
const MAX_EXTI_INTNO: u32 = 239;
const IM_LOW: u32 = 0x0001;
const IM_HI: u32 = 0x0002;

// The first register of each pair; the second is 0x20 above
const EXTI_IMR: usize = 0x4001_0400;
const EXTI_RTSR: usize = 0x4001_0408;
const EXTI_FTSR: usize = 0x4001_040C;
const EXTI_PR: usize = 0x4001_0414;

enum Line {
    Nvic(u32),
    Exti(u32),
    None,
}

fn line(intno: u32) -> Line {
    match intno {
        0..=MAX_NVIC_INTNO => Line::Nvic(intno),
        MIN_EXTI_INTNO..=MAX_EXTI_INTNO => Line::Exti(intno - MIN_EXTI_INTNO),
        _ => Line::None,
    }
}

/// The register and bit of an EXTI line.
fn exti(first: usize, line: u32) -> (*mut u32, u32) {
    let address = first + if line < 32 { 0 } else { 0x20 };
    (address as *mut u32, 1 << (line % 32))
}

unsafe fn set(first: usize, line: u32) {
    let (register, mask) = exti(first, line);
    register.write_volatile(register.read_volatile() | mask);
}

#[no_mangle]
pub unsafe extern "C" fn EnableInt(intno: u32, level: i32) {
    match line(intno) {
        Line::Nvic(n) => intmask::enable::<Stm32l4>(n, level),
        Line::Exti(n) => set(EXTI_IMR, n),
        Line::None => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn DisableInt(intno: u32) {
    match line(intno) {
        Line::Nvic(n) => intmask::disable_line(n),
        Line::Exti(n) => {
            let (register, mask) = exti(EXTI_IMR, n);
            register.write_volatile(register.read_volatile() & !mask);
        }
        Line::None => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn ClearInt(intno: u32) {
    match line(intno) {
        Line::Nvic(n) => intmask::clear_pending(n),
        Line::Exti(n) => {
            // The register clears the bits written as 1: write this line's only
            let (register, mask) = exti(EXTI_PR, n);
            register.write_volatile(mask);
        }
        Line::None => {}
    }
}

#[no_mangle]
extern "C" fn EndOfInt(_intno: u32) {}

#[no_mangle]
unsafe extern "C" fn CheckInt(intno: u32) -> i32 {
    match line(intno) {
        Line::Nvic(n) => intmask::pending(n),
        Line::Exti(n) => {
            let (register, mask) = exti(EXTI_PR, n);
            i32::from(register.read_volatile() & mask != 0)
        }
        Line::None => 0,
    }
}

/// Which edges raise an EXTI line. It does nothing for the NVIC's.
#[no_mangle]
unsafe extern "C" fn SetIntMode(intno: u32, mode: u32) {
    if let Line::Exti(n) = line(intno) {
        if mode & IM_HI != 0 {
            set(EXTI_RTSR, n);
        }
        if mode & IM_LOW != 0 {
            set(EXTI_FTSR, n);
        }
    }
}
