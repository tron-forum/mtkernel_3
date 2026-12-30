//! Interrupt masking with `BASEPRI`, and the NVIC (was `int_armv7m.c`).
//!
//! # Safety
//! For privileged code only.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use crate::{priority, Chip};

/// What `GetCpuIntLevel` returns when nothing is masked.
const INTLEVEL_EI: i32 = 255;

const NVIC_ISER: usize = 0xE000_E100;
const NVIC_ICER: usize = 0xE000_E180;
const NVIC_ICPR: usize = 0xE000_E280;
const NVIC_IPR: usize = 0xE000_E400;

// These orders memory accesses around them: no `nomem` on the assembly

#[no_mangle]
pub unsafe extern "C" fn set_basepri(value: u32) {
    core::arch::asm!("msr basepri, {}", "isb", in(reg) value, options(nostack));
}

#[no_mangle]
pub unsafe extern "C" fn get_basepri() -> u32 {
    let value: u32;
    core::arch::asm!("mrs {}, basepri", out(reg) value, options(nostack));
    value
}

/// Mask the interrupts that may call the kernel, and say what was masked.
pub unsafe fn disable<C: Chip>() -> u32 {
    let old = get_basepri();
    set_basepri(priority::<C>(C::MAX_EXTINT_PRIORITY));
    old
}

pub unsafe fn set_level<C: Chip>(level: i32) {
    // `INTLEVEL_EI` shifts out of the register, which unmasks everything
    set_basepri((level.wrapping_add(1) as u32) << (8 - C::PRIORITY_BITS));
}

pub unsafe fn level<C: Chip>() -> i32 {
    let level = (get_basepri() >> (8 - C::PRIORITY_BITS)) as i32 - 1;
    if level < 0 {
        INTLEVEL_EI
    } else {
        level
    }
}

/// The word and bit of an interrupt in a set of NVIC registers.
fn bit(base: usize, intno: u32) -> (*mut u32, u32) {
    (
        (base + (intno as usize / 32) * 4) as *mut u32,
        1 << (intno % 32),
    )
}

pub unsafe fn enable<C: Chip>(intno: u32, level: i32) {
    let old = disable::<C>();
    let value = (level as u32) << (8 - C::PRIORITY_BITS);
    ((NVIC_IPR + intno as usize) as *mut u8).write_volatile(value as u8);
    let (register, mask) = bit(NVIC_ISER, intno);
    register.write_volatile(mask);
    set_basepri(old);
}

pub unsafe fn disable_line(intno: u32) {
    let (register, mask) = bit(NVIC_ICER, intno);
    register.write_volatile(mask);
}

pub unsafe fn clear_pending(intno: u32) {
    let (register, mask) = bit(NVIC_ICPR, intno);
    register.write_volatile(mask);
}

/// Nonzero if the interrupt is pending: its bit, as `CheckInt` returns it.
pub unsafe fn pending(intno: u32) -> i32 {
    let (register, mask) = bit(NVIC_ICPR, intno);
    (register.read_volatile() & mask) as i32
}
