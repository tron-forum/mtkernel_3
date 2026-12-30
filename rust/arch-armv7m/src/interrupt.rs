//! Interrupt handlers (was `interrupt.c`).
//!
//! # Safety
//! For the vector table and the kernel only.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ATR, ER, E_OK, TA_HLNG, W};

use crate::exception::Default_Handler;

/// Nonzero in a handler: how deep in task-independent code.
#[no_mangle]
static mut knl_taskindp: W = 0;

extern "C" {
    fn knl_timer_handler();
}

/// Run `f` as task-independent code (`ENTER_TASK_INDEPENDENT`).
unsafe fn task_independent(f: impl FnOnce()) {
    let depth = core::ptr::addr_of_mut!(knl_taskindp);
    depth.write_volatile(depth.read_volatile() + 1);
    f();
    depth.write_volatile(depth.read_volatile() - 1);
}

/// The system timer's interrupt.
#[no_mangle]
pub unsafe extern "C" fn knl_systim_inthdr() {
    task_independent(|| knl_timer_handler());
}

/// Call the high-level language handler of the interrupt being serviced.
pub unsafe fn call_hll(handlers: *const usize) {
    let ipsr: u32;
    core::arch::asm!("mrs {}, ipsr", out(reg) ipsr, options(nomem, nostack));
    let intno = ipsr - 16;
    task_independent(|| {
        let handler = handlers.add(intno as usize).read_volatile();
        // Only `define` puts this in the table, after storing a handler
        let handler: unsafe extern "C" fn(u32) = core::mem::transmute(handler);
        handler(intno);
    });
}

/// `knl_define_inthdr`: `vectors` and `handlers` are indexed by interrupt
/// number, which the caller has checked.
pub unsafe fn define(
    vectors: *mut usize,
    handlers: *mut usize,
    intno: usize,
    intatr: ATR,
    inthdr: Option<unsafe extern "C" fn()>,
    hll: unsafe extern "C" fn(),
) -> ER {
    let vector = match inthdr {
        Some(inthdr) if intatr & TA_HLNG != 0 => {
            handlers.add(intno).write_volatile(inthdr as usize);
            hll as usize
        }
        Some(inthdr) => inthdr as usize,
        None => Default_Handler as *const () as usize,
    };
    vectors.add(intno).write_volatile(vector);
    E_OK
}

#[no_mangle]
extern "C" fn knl_return_inthdr() {}

#[no_mangle]
extern "C" fn knl_init_interrupt() -> ER {
    E_OK
}
