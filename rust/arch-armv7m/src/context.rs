//! Read and change the registers a switched-out task has on its stack.
//!
//! # Safety
//! The kernel calls these, with interrupts disabled, on a task that exists and
//! is not running. The other pointers are the application's and must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{TCB, T_CREGS, T_EIT, T_REGS};

/// What a task that has not used the FPU has on its stack.
#[repr(C)]
struct Frame {
    exc_return: u32,
    r4_r11: [u32; 8],
    r0_r3: [u32; 4],
    r12: u32,
    lr: u32,
    pc: u32,
    xpsr: u32,
}

/// The same for a task with an FPU frame.
#[cfg(use_fpu)]
#[repr(C)]
struct FpuFrame {
    /// The `EXC_RETURN` bit that says whether there is an FPU frame
    fpu_flag: u32,
    s16_s31: [u32; 16],
    frame: Frame,
    s0_s15: [u32; 16],
    fpscr: u32,
}

/// Set in `EXC_RETURN` if the frame has no FPU registers.
#[cfg(use_fpu)]
const NO_FPU_FRAME: u32 = 0x10;

/// Where the integer registers are on the stack at `ssp`.
unsafe fn frame(tcb: *mut TCB, ssp: *mut u32) -> *mut Frame {
    #[cfg(use_fpu)]
    if (*tcb).tskatr & trs_types::TA_FPU != 0 && *ssp & NO_FPU_FRAME == 0 {
        return core::ptr::addr_of_mut!((*ssp.cast::<FpuFrame>()).frame);
    }
    let _ = tcb;
    ssp.cast()
}

#[no_mangle]
unsafe extern "C" fn knl_set_reg(
    tcb: *mut TCB,
    regs: *const T_REGS,
    eit: *const T_EIT,
    cregs: *const T_CREGS,
) {
    // A new stack pointer takes effect first: the registers go to its frame
    let ssp = if cregs.is_null() {
        (*tcb).tskctxb.ssp
    } else {
        (*cregs).ssp
    };
    let frame = frame(tcb, ssp.cast());

    if !regs.is_null() {
        for i in 0..4 {
            (*frame).r0_r3[i] = (*regs).r[i] as u32;
        }
        for i in 0..8 {
            (*frame).r4_r11[i] = (*regs).r[4 + i] as u32;
        }
    }
    if !eit.is_null() {
        (*frame).pc = (*eit).pc as u32;
    }
    if !cregs.is_null() {
        (*tcb).tskctxb.ssp = ssp;
    }
}

#[no_mangle]
unsafe extern "C" fn knl_get_reg(
    tcb: *mut TCB,
    regs: *mut T_REGS,
    eit: *mut T_EIT,
    cregs: *mut T_CREGS,
) {
    let frame = frame(tcb, (*tcb).tskctxb.ssp.cast());

    if !regs.is_null() {
        for i in 0..4 {
            (*regs).r[i] = (*frame).r0_r3[i] as _;
        }
        for i in 0..8 {
            (*regs).r[4 + i] = (*frame).r4_r11[i] as _;
        }
        (*regs).r[12] = (*frame).r12 as _;
        (*regs).lr = (*frame).lr as usize as _;
    }
    if !eit.is_null() {
        (*eit).pc = (*frame).pc as usize as _;
        (*eit).taskmode = 0;
    }
    if !cregs.is_null() {
        (*cregs).ssp = (*tcb).tskctxb.ssp;
    }
}

#[cfg(all(use_fpu, use_func_tk_set_cpr))]
#[no_mangle]
unsafe extern "C" fn knl_set_cpr(
    tcb: *mut TCB,
    _copno: trs_types::INT,
    copregs: *const trs_types::T_COPREGS,
) -> trs_types::ER {
    let frame = (*tcb).tskctxb.ssp.cast::<FpuFrame>();
    if (*frame).fpu_flag & NO_FPU_FRAME != 0 {
        return trs_types::E_CTX;
    }
    for i in 0..16 {
        (*frame).s0_s15[i] = (*copregs).s[i] as u32;
        (*frame).s16_s31[i] = (*copregs).s[16 + i] as u32;
    }
    (*frame).fpscr = (*copregs).fpscr;
    trs_types::E_OK
}

#[cfg(all(use_fpu, use_func_tk_get_cpr))]
#[no_mangle]
unsafe extern "C" fn knl_get_cpr(
    tcb: *mut TCB,
    _copno: trs_types::INT,
    copregs: *mut trs_types::T_COPREGS,
) -> trs_types::ER {
    let frame = (*tcb).tskctxb.ssp.cast::<FpuFrame>();
    if (*frame).fpu_flag & NO_FPU_FRAME != 0 {
        return trs_types::E_CTX;
    }
    for i in 0..16 {
        (*copregs).s[i] = (*frame).s0_s15[i] as _;
        (*copregs).s[16 + i] = (*frame).s16_s31[i] as _;
    }
    (*copregs).fpscr = (*frame).fpscr;
    trs_types::E_OK
}
