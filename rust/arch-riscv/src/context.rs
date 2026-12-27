//! The register frame of a task that is not running.

use core::ffi::c_void;

use crate::kernel::Tcb;

/// One frame, as `trap_entry` saves it. Slot `n` holds register `x<n>`,
/// except slot 0 (mepc) and slot 2 (mstatus; sp is the frame's address).
#[repr(C, align(16))]
pub struct Frame {
    pub x: [usize; 32],
}

const MEPC: usize = 0;
const RA: usize = 1;
const MSTATUS: usize = 2;
const A0: usize = 10;
const A1: usize = 11;

/// mstatus of a new task: machine mode, interrupts on after `mret`.
const INITIAL_MSTATUS: usize = 0x1880;

/// The registers in the order of `T_REGS.r`: a0-a7, s0-s11, t0-t6.
const REG_ORDER: [usize; 27] = [
    10, 11, 12, 13, 14, 15, 16, 17, 8, 9, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 5, 6, 7, 28, 29,
    30, 31,
];

#[repr(C)]
pub struct TRegs {
    r: [usize; 27],
    ra: usize,
}

#[repr(C)]
pub struct TEit {
    pc: usize,
    mstatus: usize,
    taskmode: usize,
}

#[repr(C)]
pub struct TCregs {
    ssp: *mut c_void,
}

/// Build the start frame below `isstack` and return the new stack pointer.
///
/// # Safety
/// `isstack` is the top of a stack with room for a frame.
#[no_mangle]
pub unsafe extern "C" fn knl_rv_setup_context(isstack: *mut u8, task: usize) -> *mut Frame {
    let top = isstack.sub(isstack as usize % 16);
    let frame = top.cast::<Frame>().sub(1);
    let gp: usize;
    let tp: usize;
    core::arch::asm!("mv {}, gp", "mv {}, tp", out(reg) gp, out(reg) tp);
    let mut x = [0; 32];
    x[MEPC] = task & !1;
    x[MSTATUS] = INITIAL_MSTATUS;
    x[3] = gp;
    x[4] = tp;
    x[RA] = 0;
    frame.write(Frame { x });
    frame
}

/// Set the arguments of a task that has not run yet.
///
/// # Safety
/// `ssp` is a frame from `knl_rv_setup_context`.
#[no_mangle]
pub unsafe extern "C" fn knl_rv_setup_stacd(ssp: *mut Frame, stacd: i32, exinf: usize) {
    (*ssp).x[A0] = stacd as usize;
    (*ssp).x[A1] = exinf;
}

/// # Safety
/// `tcb` is a task that is not running; the other pointers are valid or null.
#[no_mangle]
pub unsafe extern "C" fn knl_get_reg(
    tcb: *mut Tcb,
    regs: *mut TRegs,
    eit: *mut TEit,
    cregs: *mut TCregs,
) {
    let frame = &*(*tcb).ssp.cast::<Frame>();
    if let Some(regs) = regs.as_mut() {
        for (out, &n) in regs.r.iter_mut().zip(REG_ORDER.iter()) {
            *out = frame.x[n];
        }
        regs.ra = frame.x[RA];
    }
    if let Some(eit) = eit.as_mut() {
        eit.pc = frame.x[MEPC];
        eit.mstatus = frame.x[MSTATUS];
        eit.taskmode = 0;
    }
    if let Some(cregs) = cregs.as_mut() {
        cregs.ssp = (*tcb).ssp;
    }
}

/// # Safety
/// As for `knl_get_reg`.
#[no_mangle]
pub unsafe extern "C" fn knl_set_reg(
    tcb: *mut Tcb,
    regs: *const TRegs,
    eit: *const TEit,
    cregs: *const TCregs,
) {
    let ssp = match cregs.as_ref() {
        Some(c) => c.ssp,
        None => (*tcb).ssp,
    };
    let frame = &mut *ssp.cast::<Frame>();
    if let Some(regs) = regs.as_ref() {
        for (&value, &n) in regs.r.iter().zip(REG_ORDER.iter()) {
            frame.x[n] = value;
        }
        frame.x[RA] = regs.ra;
    }
    // mstatus is left alone: changing it could turn a task's interrupts off
    if let Some(eit) = eit.as_ref() {
        frame.x[MEPC] = eit.pc;
    }
    (*tcb).ssp = ssp;
}
