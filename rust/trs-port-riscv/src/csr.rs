use core::arch::asm;

const MIE: usize = 8;

/// Disable interrupts; returns true if they were enabled.
#[inline]
pub fn disable_interrupts() -> bool {
    let old: usize;
    unsafe { asm!("csrrci {}, mstatus, 8", out(reg) old) };
    old & MIE != 0
}

#[inline]
pub fn enable_interrupts() {
    unsafe { asm!("csrsi mstatus, 8") };
}

#[inline]
pub fn interrupts_enabled() -> bool {
    let v: usize;
    unsafe { asm!("csrr {}, mstatus", out(reg) v) };
    v & MIE != 0
}
