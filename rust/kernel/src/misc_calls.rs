//! The system state and version calls (was `kernel/tkernel/misc_calls.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, E_OK};

/// `TSS_*`: the state of the system as the caller sees it.
#[cfg(any(use_func_tk_ref_sys, all(use_dbgspt, use_func_td_ref_sys)))]
unsafe fn system_state() -> (trs_types::UINT, trs_types::ID, trs_types::ID) {
    use crate::cpu;
    use crate::task::{knl_ctxtsk, knl_schedtsk};

    let state = if cpu::task_independent() {
        trs_types::TSS_INDP
    } else {
        // In the quasi-task part: the task is running a system call's code
        let quasi = cpu::interrupts_disabled(|| {
            let tcb = *knl_ctxtsk.get();
            (*tcb).sysmode > trs_types::H::from((*tcb).isysmode)
        });
        let mut state = if quasi {
            trs_types::TSS_QTSK
        } else {
            trs_types::TSS_TSK
        };
        if cpu::cpu_locked() {
            state |= trs_types::TSS_DINT;
        }
        if cpu::dispatch_disabled() {
            state |= trs_types::TSS_DDSP;
        }
        state
    };
    let id = |tcb: *mut trs_types::TCB| if tcb.is_null() { 0 } else { (*tcb).tskid };
    (state, id(*knl_ctxtsk.get()), id(*knl_schedtsk.get()))
}

#[cfg(use_func_tk_ref_sys)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_sys(pk_rsys: *mut trs_types::T_RSYS) -> ER {
    let (sysstat, runtskid, schedtskid) = system_state();
    (*pk_rsys).sysstat = sysstat;
    (*pk_rsys).runtskid = runtskid;
    (*pk_rsys).schedtskid = schedtskid;
    E_OK
}

#[cfg(all(use_dbgspt, use_func_td_ref_sys))]
#[no_mangle]
pub unsafe extern "C" fn td_ref_sys(pk_rsys: *mut trs_types::TD_RSYS) -> ER {
    let (sysstat, runtskid, schedtskid) = system_state();
    (*pk_rsys).sysstat = sysstat;
    (*pk_rsys).runtskid = runtskid;
    (*pk_rsys).schedtskid = schedtskid;
    E_OK
}

/// The version of the specification and of this kernel.
#[cfg(use_func_tk_ref_ver)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_ver(pk_rver: *mut trs_types::T_RVER) -> ER {
    /// Specification 3.00, of the uT-Kernel series
    const VER_SPVER: u16 = 0x6300;

    pk_rver.write(trs_types::T_RVER {
        maker: trs_types::CNF_VER_MAKER as u16,
        prid: trs_types::CNF_VER_PRID as u16,
        spver: VER_SPVER,
        prver: trs_types::CNF_VER_PRVER as u16,
        prno: [
            trs_types::CNF_VER_PRNO1 as u16,
            trs_types::CNF_VER_PRNO2 as u16,
            trs_types::CNF_VER_PRNO3 as u16,
            trs_types::CNF_VER_PRNO4 as u16,
        ],
    });
    E_OK
}
