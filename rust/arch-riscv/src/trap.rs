//! Trap entry, the dispatcher and interrupt handlers.
//!
//! Every trap saves a whole `Frame` on the running task's stack. A task switch
//! is a software interrupt of the lowest priority, so it happens only when no
//! other handler is active, and it returns with a different task's frame.

use core::arch::asm;
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::context::Frame;
use crate::csr::{disable_interrupts, enable_interrupts, interrupts_enabled};
use crate::kernel::*;
use crate::Chip;

#[doc(hidden)]
pub const TMP_STACK_SIZE: usize = 2048;

#[repr(C, align(16))]
struct Stack([u8; TMP_STACK_SIZE]);

/// Stack for the dispatcher when there is no current task.
#[no_mangle]
static mut knl_tmp_stack: Stack = Stack([0; TMP_STACK_SIZE]);

/// Depth of the task-independent part, as the C headers see it.
#[no_mangle]
static mut knl_taskindp: i32 = 0;

/// Run `f` as part of the task-independent portion.
///
/// # Safety
/// Call from an interrupt handler only.
pub unsafe fn task_independent(f: impl FnOnce()) {
    *addr_of_mut!(knl_taskindp) += 1;
    f();
    *addr_of_mut!(knl_taskindp) -= 1;
}

/// Depth of interrupt handlers, not counting the dispatcher.
static mut NEST: u32 = 0;

#[doc(hidden)]
pub unsafe extern "C" fn handle_trap<C: Chip>(frame: *mut Frame) -> *mut Frame {
    let mcause: u32;
    asm!("csrr {}, mcause", out(reg) mcause);
    if mcause & 0x8000_0000 == 0 {
        knl_unhandled_trap(mcause);
        return frame;
    }
    let line = mcause & 0x1f;
    if line == C::DISPATCH_LINE {
        C::clear_dispatch();
        return dispatch::<C>(frame);
    }
    // Let only more urgent interrupts in while this one is handled
    let threshold = C::threshold();
    C::set_threshold(C::priority(line) + 1);
    *addr_of_mut!(NEST) += 1;
    enable_interrupts();
    C::handle(line);
    disable_interrupts();
    *addr_of_mut!(NEST) -= 1;
    C::set_threshold(threshold);
    frame
}

/// Save the current task, if any, and resume the scheduled one.
unsafe fn dispatch<C: Chip>(frame: *mut Frame) -> *mut Frame {
    addr_of_mut!(knl_dispatch_disabled).write_volatile(DDS_DISABLE_IMPLICIT);
    let current = addr_of!(knl_ctxtsk).read_volatile();
    if !current.is_null() {
        (*current).tskctxb.ssp = frame.cast();
        addr_of_mut!(knl_ctxtsk).write_volatile(null_mut());
    }
    let next = loop {
        let next = addr_of!(knl_schedtsk).read_volatile();
        if !next.is_null() {
            break next;
        }
        if addr_of!(knl_lowpow_discnt).read_volatile() == 0 {
            low_pow();
        }
        // Idle: take interrupts, but not another dispatch
        C::set_threshold(C::DISPATCH_PRIORITY + 1);
        enable_interrupts();
        asm!("nop", "nop");
        disable_interrupts();
    };
    C::set_threshold(C::BASE_THRESHOLD);
    addr_of_mut!(knl_ctxtsk).write_volatile(next);
    addr_of_mut!(knl_dispatch_disabled).write_volatile(DDS_ENABLE);
    (*next).tskctxb.ssp.cast()
}

#[doc(hidden)]
pub unsafe fn force_dispatch<C: Chip>() -> ! {
    disable_interrupts();
    addr_of_mut!(knl_dispatch_disabled).write_volatile(DDS_DISABLE_IMPLICIT);
    addr_of_mut!(knl_ctxtsk).write_volatile(null_mut());
    C::set_threshold(C::BASE_THRESHOLD);
    C::request_dispatch();
    enable_interrupts();
    loop {
        core::hint::spin_loop();
    }
}

/// Restore what `disint` returned.
#[doc(hidden)]
pub unsafe fn restore<C: Chip>(state: u32) {
    if state != 0 {
        disable_interrupts();
        return;
    }
    enable_interrupts();
    // The request takes a few cycles to arrive. A task must not run on past
    // the point where it was to be switched out, so wait for it.
    if addr_of!(NEST).read_volatile() == 0 && C::threshold() <= C::BASE_THRESHOLD {
        while C::dispatch_requested() {}
    }
}

#[no_mangle]
pub extern "C" fn disint() -> u32 {
    u32::from(!disable_interrupts())
}

#[no_mangle]
pub extern "C" fn knl_rv_getint() -> u32 {
    u32::from(!interrupts_enabled())
}

/// Define the vectors and the kernel's entry points that depend on the chip.
#[macro_export]
macro_rules! port {
    ($chip:ty) => {
        core::arch::global_asm!(
            r#"
            .section .text.knl_rv_vectors, "ax"
            .balign 256
            .option push
            .option norvc
            .global knl_rv_vectors
        knl_rv_vectors:             // exceptions use slot 0, interrupt n slot n
            .rept 32
            j   knl_rv_trap_entry
            .endr
            .option pop

        knl_rv_trap_entry:
            // A dispatch with no current task must not use the old task's stack,
            // which may have been freed.
            csrw    mscratch, t0
            lw      t0, knl_ctxtsk
            bnez    t0, 1f
            csrr    t0, mcause
            andi    t0, t0, 31
            addi    t0, t0, -{dispatch}
            bnez    t0, 1f
            la      sp, knl_tmp_stack + {tmp_size}
        1:  csrr    t0, mscratch

            addi    sp, sp, -128
            sw      x1,    4(sp)
            .irp n,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
            sw      x\n, \n*4(sp)
            .endr
            csrr    t0, mepc
            sw      t0,    0(sp)
            csrr    t0, mstatus
            sw      t0,    8(sp)

            mv      a0, sp
            call    {handler}
            mv      sp, a0

            lw      t0,    0(sp)
            csrw    mepc, t0
            lw      t0,    8(sp)
            csrw    mstatus, t0
            lw      x1,    4(sp)
            .irp n,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
            lw      x\n, \n*4(sp)
            .endr
            addi    sp, sp, 128
            mret
"#,
            dispatch = const <$chip as $crate::Chip>::DISPATCH_LINE,
            tmp_size = const $crate::trap::TMP_STACK_SIZE,
            handler = sym $crate::trap::handle_trap::<$chip>,
        );

        /// Point the processor at our vectors and set up the interrupt controller.
        #[no_mangle]
        pub unsafe extern "C" fn knl_init_interrupt() -> i32 {
            extern "C" {
                static knl_rv_vectors: u8;
            }
            // Bit 0 selects vectored mode
            core::arch::asm!("csrw mtvec, {}", in(reg) core::ptr::addr_of!(knl_rv_vectors) as usize + 1);
            <$chip as $crate::Chip>::init_interrupts();
            0 // E_OK
        }

        /// Request a dispatch. It is taken when interrupts allow.
        #[no_mangle]
        pub extern "C" fn knl_dispatch() {
            <$chip as $crate::Chip>::request_dispatch();
        }

        /// Start the scheduled task, abandoning the context of the caller.
        #[no_mangle]
        pub unsafe extern "C" fn knl_force_dispatch() -> ! {
            $crate::trap::force_dispatch::<$chip>()
        }

        /// Restore what `disint` returned.
        #[no_mangle]
        pub unsafe extern "C" fn knl_rv_restore(state: u32) {
            $crate::trap::restore::<$chip>(state)
        }
    };
}
