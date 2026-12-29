//! What the portable kernel needs from the processor: critical sections,
//! dispatching and a new task's first stack frame. The kernel's globals are
//! only touched with interrupts disabled, or before tasks run.
//!
//! # Safety
//! Only the kernel calls these, in privileged mode.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::cell::UnsafeCell;
use trs_types::{DDS_ENABLE, TCB, UINT};

use crate::task::{knl_ctxtsk, knl_dispatch_disabled, knl_schedtsk};

/// A kernel global that C code also reads and writes under its own name.
#[repr(transparent)]
pub struct KernelCell<T>(UnsafeCell<T>);

// One processor; the users of each global disable interrupts around it
unsafe impl<T> Sync for KernelCell<T> {}

impl<T> KernelCell<T> {
    pub const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }

    pub const fn get(&self) -> *mut T {
        self.0.get()
    }
}

extern "C" {
    fn disint() -> UINT;
    fn knl_dispatch();
    #[cfg(target_arch = "arm")]
    fn set_basepri(state: UINT);
    #[cfg(target_arch = "arm")]
    fn get_basepri() -> UINT;
    #[cfg(target_arch = "riscv32")]
    fn knl_rv_getint() -> UINT;
    static mut knl_taskindp: trs_types::W;
    #[cfg(target_arch = "riscv32")]
    fn knl_rv_restore(state: UINT);
}

unsafe fn restore(state: UINT) {
    #[cfg(target_arch = "arm")]
    set_basepri(state);
    #[cfg(target_arch = "riscv32")]
    knl_rv_restore(state);
}

/// Run `f` with interrupts disabled (`BEGIN_DISABLE_INTERRUPT`).
pub unsafe fn interrupts_disabled<R>(f: impl FnOnce() -> R) -> R {
    let state = disint();
    let result = f();
    restore(state);
    result
}

/// Run `f` with interrupts disabled, then switch tasks if `f` made another task
/// the one to run (`BEGIN_CRITICAL_SECTION`).
pub unsafe fn critical_section<R>(f: impl FnOnce() -> R) -> R {
    let state = disint();
    let result = f();
    // Not if interrupts were already off: the outer section dispatches
    if state == 0
        && *knl_ctxtsk.get() != *knl_schedtsk.get()
        && *knl_dispatch_disabled.get() == DDS_ENABLE
    {
        knl_dispatch();
    }
    restore(state);
    result
}

/// True in a handler, or before there are tasks (`in_indp()`).
pub unsafe fn task_independent() -> bool {
    core::ptr::addr_of!(knl_taskindp).read_volatile() > 0 || (*knl_ctxtsk.get()).is_null()
}

/// Run a handler with interrupts enabled, from a place where they are
/// disabled (`ENABLE_INTERRUPT_UPTO`).
#[cfg(any(use_cyclichandler, use_alarmhandler))]
pub unsafe fn interrupts_enabled(f: impl FnOnce()) {
    restore(0);
    f();
    disint();
}

/// Run a handler called from a task as task-independent code
/// (`ENTER_TASK_INDEPENDENT`).
#[cfg(any(use_cyclichandler, use_alarmhandler))]
pub unsafe fn as_handler(f: impl FnOnce()) {
    let depth = core::ptr::addr_of_mut!(knl_taskindp);
    depth.write_volatile(depth.read_volatile() + 1);
    f();
    depth.write_volatile(depth.read_volatile() - 1);
}

/// True while interrupts are masked (`isDI()`).
unsafe fn interrupts_masked() -> bool {
    #[cfg(target_arch = "arm")]
    let masked = get_basepri() != 0;
    #[cfg(target_arch = "riscv32")]
    let masked = knl_rv_getint() != 0;
    masked
}

/// True where the caller cannot wait: dispatching is disabled, interrupts are
/// masked, or this is not a task (`in_ddsp()`).
pub unsafe fn dispatch_disabled() -> bool {
    *knl_dispatch_disabled.get() != DDS_ENABLE || cpu_locked()
}

/// True with interrupts masked or outside a task (`in_loc()`).
pub unsafe fn cpu_locked() -> bool {
    interrupts_masked() || task_independent()
}

/// Build the stack frame that the first dispatch of the task restores.
#[cfg(target_arch = "arm")]
pub unsafe fn setup_context(tcb: *mut TCB) {
    // From the low address: EXC_RETURN, r4-r11, r0-r3, r12, lr, pc, xPSR
    let ssp = (*tcb).isstack.cast::<u32>().sub(17);
    ssp.write(0xFFFF_FFF9);
    ssp.add(14).write(0);
    ssp.add(15)
        .write((*tcb).task.map_or(0, |task| task as usize as u32) & !1);
    ssp.add(16).write(0x0100_0000);
    (*tcb).tskctxb.ssp = ssp.cast();
}

/// Build the stack frame that the first dispatch of the task restores.
#[cfg(target_arch = "riscv32")]
pub unsafe fn setup_context(tcb: *mut TCB) {
    extern "C" {
        fn knl_rv_setup_context(
            isstack: *mut core::ffi::c_void,
            task: trs_types::FP,
        ) -> *mut core::ffi::c_void;
    }
    (*tcb).tskctxb.ssp = knl_rv_setup_context((*tcb).isstack, (*tcb).task);
}

/// Give the start code to a task's first stack frame (`knl_setup_stacd`).
#[cfg(target_arch = "arm")]
pub unsafe fn setup_stacd(tcb: *mut TCB, stacd: trs_types::INT) {
    // r0 and r1, after EXC_RETURN and r4-r11
    let ssp = (*tcb).tskctxb.ssp.cast::<u32>();
    ssp.add(9).write(stacd as u32);
    ssp.add(10).write((*tcb).exinf as usize as u32);
}

/// Give the start code to a task's first stack frame (`knl_setup_stacd`).
#[cfg(target_arch = "riscv32")]
pub unsafe fn setup_stacd(tcb: *mut TCB, stacd: trs_types::INT) {
    extern "C" {
        fn knl_rv_setup_stacd(ssp: *mut core::ffi::c_void, stacd: i32, exinf: usize);
    }
    knl_rv_setup_stacd((*tcb).tskctxb.ssp, stacd, (*tcb).exinf as usize);
}

/// Drop what the processor still holds for a task that has ended
/// (`knl_cleanup_context`).
pub unsafe fn cleanup_context(tcb: *mut TCB) {
    // The running task must not have its FPU registers saved for it later
    #[cfg(all(target_arch = "arm", use_fpu))]
    if tcb == *knl_ctxtsk.get() {
        // Clear CONTROL.FPCA
        core::arch::asm!(
            "mrs {control}, control",
            "bic {control}, {control}, #4",
            "msr control, {control}",
            "isb",
            control = out(reg) _,
        );
    }
    let _ = tcb;
}
