//! Task switching, in the PendSV exception (was `dispatch.S`).
//!
//! A switched-out task's stack holds, from the low address: the `EXC_RETURN`
//! of its FPU frame and s16-s31 (only if it used the FPU), `EXC_RETURN`,
//! r4-r11, and the frame the processor pushed.

use trs_types::{CNF_TMP_STACK_SIZE, DDS_DISABLE_IMPLICIT, TCB};

pub const TMP_STACK_SIZE: usize = CNF_TMP_STACK_SIZE as usize;
/// For the assembler's `.if`.
pub const USE_FPU: u32 = cfg!(use_fpu) as u32;

const SCB_ICSR: *mut u32 = 0xE000_ED04 as *mut u32;
const ICSR_PENDSVSET: u32 = 1 << 28;

#[repr(C, align(8))]
pub struct TmpStack([u8; TMP_STACK_SIZE]);

/// The stack of a dispatch that has no task to save.
#[no_mangle]
#[link_section = ".noinit"]
pub static mut knl_tmp_stack: TmpStack = TmpStack([0; TMP_STACK_SIZE]);

extern "C" {
    static mut knl_ctxtsk: *mut TCB;
    static mut knl_dispatch_disabled: i32;
    fn set_basepri(state: u32);
}

/// Request a dispatch. It is taken when interrupts allow.
///
/// # Safety
/// For the kernel, in privileged mode.
#[no_mangle]
pub unsafe extern "C" fn knl_dispatch() {
    SCB_ICSR.write_volatile(ICSR_PENDSVSET);
}

/// Start the scheduled task, abandoning the context of the caller.
///
/// # Safety
/// For the kernel, when the caller's task has no context left to save.
#[no_mangle]
pub unsafe extern "C" fn knl_force_dispatch() {
    core::ptr::addr_of_mut!(knl_dispatch_disabled).write_volatile(DDS_DISABLE_IMPLICIT);
    core::ptr::addr_of_mut!(knl_ctxtsk).write_volatile(core::ptr::null_mut());
    SCB_ICSR.write_volatile(ICSR_PENDSVSET);
    set_basepri(0);
}

/// The PendSV handler, `knl_dispatch_entry`. Part of [`port!`](crate::port).
#[macro_export]
#[doc(hidden)]
macro_rules! dispatcher {
    ($chip:ty) => {
        core::arch::global_asm!(
            r#"
            .syntax unified
            .thumb
            .fpu fpv4-sp-d16
            .section .text.knl_dispatch_entry, "ax", %progbits
            .balign 4
            .global knl_dispatch_entry
            .type knl_dispatch_entry, %function
            .thumb_func
        knl_dispatch_entry:
            ldr     r0, ={dispatch_disabled}
            movs    r1, #1
            str     r1, [r0]

            ldr     r0, ={ctxtsk}
            ldr     r1, [r0]
            cmp     r1, #0
            bne     1f
            ldr     sp, ={tmp_stack}+{tmp_size}
            b       3f

            // Save the running task
        1:  push    {{r4-r11}}
            push    {{lr}}
            .if {fpu}
            ldr     r2, [r1, #{tskatr}]
            ands    r2, r2, #{ta_fpu}
            beq     2f
            ands    r3, lr, #0x10           // set if there is no FPU frame
            bne     2f
            vpush   {{s16-s31}}
            push    {{r3}}
            .endif
        2:  str     sp, [r1, #{ssp}]
            movs    r2, #0
            str     r2, [r0]

            // Take the next task, waiting for one if there is none
        3:  ldr     r4, ={ctxtsk}
            ldr     r5, ={schedtsk}
            ldr     r6, ={lowpow_discnt}
        4:  ldr     r2, ={masked}
            msr     basepri, r2
            ldr     r8, [r5]
            cmp     r8, #0
            bne     5f
            ldr     ip, [r6]
            cmp     ip, #0
            it      eq
            bleq    {low_pow}
            movs    r2, #0
            msr     basepri, r2
            b       4b

            // Restore it
        5:  str     r8, [r4]
            ldr     sp, [r8, #{ssp}]
            .if {fpu}
            ldr     r0, [r8, #{tskatr}]
            ands    r0, r0, #{ta_fpu}
            beq     6f
            ldr     r3, [sp]
            ands    r3, r3, #0x10
            bne     6f
            pop     {{r3}}
            vpop    {{s16-s31}}
            .endif
        6:  pop     {{lr}}
            pop     {{r4-r11}}
            ldr     r0, ={dispatch_disabled}
            movs    r1, #0
            str     r1, [r0]
            msr     basepri, r1
            bx      lr
            .ltorg
            .size knl_dispatch_entry, . - knl_dispatch_entry
"#,
            ctxtsk = sym $crate::dispatch::symbols::knl_ctxtsk,
            schedtsk = sym $crate::dispatch::symbols::knl_schedtsk,
            dispatch_disabled = sym $crate::dispatch::symbols::knl_dispatch_disabled,
            lowpow_discnt = sym $crate::dispatch::symbols::knl_lowpow_discnt,
            low_pow = sym $crate::dispatch::symbols::low_pow,
            tmp_stack = sym $crate::dispatch::knl_tmp_stack,
            tmp_size = const $crate::dispatch::TMP_STACK_SIZE,
            tskatr = const core::mem::offset_of!($crate::dispatch::Tcb, tskatr),
            ssp = const core::mem::offset_of!($crate::dispatch::Tcb, tskctxb)
                + core::mem::offset_of!($crate::dispatch::Ctxb, ssp),
            ta_fpu = const $crate::dispatch::TA_FPU,
            fpu = const $crate::dispatch::USE_FPU,
            masked = const $crate::priority::<$chip>(<$chip as $crate::Chip>::MAX_EXTINT_PRIORITY),
        );
    };
}

// What the macro refers to
pub use trs_types::{CTXB as Ctxb, TA_FPU, TCB as Tcb};

/// The kernel's symbols that the dispatcher names.
pub mod symbols {
    extern "C" {
        pub static mut knl_ctxtsk: *mut super::TCB;
        pub static mut knl_schedtsk: *mut super::TCB;
        pub static mut knl_dispatch_disabled: i32;
        pub static mut knl_lowpow_discnt: u32;
        pub fn low_pow();
    }
}
