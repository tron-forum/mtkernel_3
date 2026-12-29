//! CPU control: dispatch disable and task registers (was
//! `kernel/tkernel/cpuctl.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, E_OK};

/// Dispatch disable and enable.
mod dispatch {
    #[allow(unused_imports)]
    use super::*;

    #[cfg(use_func_tk_dis_dsp)]
    #[no_mangle]
    unsafe extern "C" fn tk_dis_dsp() -> ER {
        if cfg!(chk_ctx) && crate::cpu::cpu_locked() {
            return trs_types::E_CTX;
        }
        *crate::task::knl_dispatch_disabled.get() = trs_types::DDS_DISABLE;
        E_OK
    }

    #[cfg(use_func_tk_ena_dsp)]
    #[no_mangle]
    unsafe extern "C" fn tk_ena_dsp() -> ER {
        use crate::task::{knl_ctxtsk, knl_dispatch_disabled, knl_schedtsk};
        extern "C" {
            fn knl_dispatch();
        }

        if cfg!(chk_ctx) && crate::cpu::cpu_locked() {
            return trs_types::E_CTX;
        }
        *knl_dispatch_disabled.get() = trs_types::DDS_ENABLE;
        if *knl_ctxtsk.get() != *knl_schedtsk.get() {
            knl_dispatch();
        }
        E_OK
    }
}

/// Another task's registers, as the processor layer saved them.
mod registers {
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use trs_types::{E_NOEXS, ID, TCB, TS_NONEXIST, T_CREGS, T_EIT, T_REGS};

    extern "C" {
        #[cfg(any(use_func_tk_set_reg, all(use_dbgspt, use_func_td_set_reg)))]
        fn knl_set_reg(
            tcb: *mut TCB,
            regs: *const T_REGS,
            eit: *const T_EIT,
            cregs: *const T_CREGS,
        );
        #[cfg(any(use_func_tk_get_reg, all(use_dbgspt, use_func_td_get_reg)))]
        fn knl_get_reg(tcb: *mut TCB, regs: *mut T_REGS, eit: *mut T_EIT, cregs: *mut T_CREGS);
    }

    /// Run `f` on an existing task other than the caller, for the `tk_` calls.
    #[cfg(any(use_func_tk_set_reg, use_func_tk_get_reg))]
    unsafe fn with_task(tskid: ID, f: impl FnOnce(*mut TCB)) -> Result<ER, ER> {
        crate::check::in_task()?;
        crate::check::task_id(tskid)?;
        crate::check::not_self(tskid)?;
        let tcb = crate::task_manage::tcb(tskid);
        crate::cpu::critical_section(|| {
            if (*tcb).state == TS_NONEXIST {
                return Err(E_NOEXS);
            }
            f(tcb);
            Ok(E_OK)
        })
    }

    /// The same for the debugger's calls, which handlers may make.
    #[cfg(all(use_dbgspt, any(use_func_td_set_reg, use_func_td_get_reg)))]
    unsafe fn with_task_for_debugger(tskid: ID, f: impl FnOnce(*mut TCB)) -> Result<ER, ER> {
        crate::check::task_id(tskid)?;
        let tcb = crate::task_manage::tcb(tskid);
        if tcb == *crate::task::knl_ctxtsk.get() {
            return Err(trs_types::E_OBJ);
        }
        crate::cpu::interrupts_disabled(|| {
            if (*tcb).state == TS_NONEXIST {
                return Err(E_NOEXS);
            }
            f(tcb);
            Ok(E_OK)
        })
    }

    #[cfg(use_func_tk_set_reg)]
    #[no_mangle]
    unsafe extern "C" fn tk_set_reg(
        tskid: ID,
        pk_regs: *const T_REGS,
        pk_eit: *const T_EIT,
        pk_cregs: *const T_CREGS,
    ) -> ER {
        crate::check::code(with_task(tskid, |tcb| {
            knl_set_reg(tcb, pk_regs, pk_eit, pk_cregs)
        }))
    }

    #[cfg(use_func_tk_get_reg)]
    #[no_mangle]
    unsafe extern "C" fn tk_get_reg(
        tskid: ID,
        pk_regs: *mut T_REGS,
        pk_eit: *mut T_EIT,
        pk_cregs: *mut T_CREGS,
    ) -> ER {
        crate::check::code(with_task(tskid, |tcb| {
            knl_get_reg(tcb, pk_regs, pk_eit, pk_cregs)
        }))
    }

    #[cfg(all(use_dbgspt, use_func_td_set_reg))]
    #[no_mangle]
    unsafe extern "C" fn td_set_reg(
        tskid: ID,
        regs: *const T_REGS,
        eit: *const T_EIT,
        cregs: *const T_CREGS,
    ) -> ER {
        crate::check::code(with_task_for_debugger(tskid, |tcb| {
            knl_set_reg(tcb, regs, eit, cregs)
        }))
    }

    #[cfg(all(use_dbgspt, use_func_td_get_reg))]
    #[no_mangle]
    unsafe extern "C" fn td_get_reg(
        tskid: ID,
        regs: *mut T_REGS,
        eit: *mut T_EIT,
        cregs: *mut T_CREGS,
    ) -> ER {
        crate::check::code(with_task_for_debugger(tskid, |tcb| {
            knl_get_reg(tcb, regs, eit, cregs)
        }))
    }
}

/// Another task's FPU registers. Only the Arm FPU is a coprocessor here.
#[cfg(all(target_arch = "arm", use_fpu))]
mod coprocessor {
    use super::*;
    use trs_types::{E_NOEXS, E_PAR, ID, INT, TA_COP0, TCB, TS_NONEXIST, T_COPREGS};

    const NUM_COPROCESSOR: INT = 1;

    extern "C" {
        #[cfg(use_func_tk_set_cpr)]
        fn knl_set_cpr(tcb: *mut TCB, copno: INT, copregs: *const T_COPREGS) -> ER;
        #[cfg(use_func_tk_get_cpr)]
        fn knl_get_cpr(tcb: *mut TCB, copno: INT, copregs: *mut T_COPREGS) -> ER;
    }

    #[cfg(any(use_func_tk_set_cpr, use_func_tk_get_cpr))]
    unsafe fn with_task(tskid: ID, copno: INT, f: impl FnOnce(*mut TCB) -> ER) -> Result<ER, ER> {
        crate::check::in_task()?;
        crate::check::task_id(tskid)?;
        crate::check::not_self(tskid)?;
        let tcb = crate::task_manage::tcb(tskid);
        // The task must have asked for the coprocessor when it was created
        if !(0..NUM_COPROCESSOR).contains(&copno) || (*tcb).tskatr & (TA_COP0 << copno) == 0 {
            return Err(E_PAR);
        }
        crate::cpu::critical_section(|| {
            if (*tcb).state == TS_NONEXIST {
                return Err(E_NOEXS);
            }
            Ok(f(tcb))
        })
    }

    #[cfg(use_func_tk_set_cpr)]
    #[no_mangle]
    unsafe extern "C" fn tk_set_cpr(tskid: ID, copno: INT, pk_copregs: *const T_COPREGS) -> ER {
        crate::check::code(with_task(tskid, copno, |tcb| {
            knl_set_cpr(tcb, copno, pk_copregs)
        }))
    }

    #[cfg(use_func_tk_get_cpr)]
    #[no_mangle]
    unsafe extern "C" fn tk_get_cpr(tskid: ID, copno: INT, pk_copregs: *mut T_COPREGS) -> ER {
        crate::check::code(with_task(tskid, copno, |tcb| {
            knl_get_cpr(tcb, copno, pk_copregs)
        }))
    }
}
