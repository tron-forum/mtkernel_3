//! The parameter and context checks of the system calls
//! (`kernel/tkernel/check.h`). Each can be turned off in `config/config.h`.

use trs_types::{ATR, CNF_MAX_TSKID, CNF_MAX_TSKPRI, ER, ID, PRI, TMO, TSK_SELF};

/// `CHK_ID`: the object ID is between 1 and `max`.
pub fn id(id: trs_types::ID, max: i32) -> Result<(), ER> {
    if cfg!(chk_id) && !(1..=max).contains(&id) {
        return Err(trs_types::E_ID);
    }
    Ok(())
}

/// A task ID that may not mean the caller (`CHECK_TSKID`).
///
/// # Safety
/// Only the kernel calls this, in privileged mode.
pub unsafe fn task_id(tskid: ID) -> Result<(), ER> {
    if cfg!(chk_id) && tskid == TSK_SELF && !crate::cpu::task_independent() {
        return Err(trs_types::E_OBJ);
    }
    id(tskid, CNF_MAX_TSKID)
}

/// A task ID, or `TSK_SELF` from a task (`CHECK_TSKID_SELF`).
///
/// # Safety
/// Only the kernel calls this, in privileged mode.
pub unsafe fn task_id_or_self(tskid: ID) -> Result<(), ER> {
    if tskid == TSK_SELF && !crate::cpu::task_independent() {
        return Ok(());
    }
    id(tskid, CNF_MAX_TSKID)
}

/// `CHK_SELF`: a task does not name itself (`CHECK_NONSELF`).
///
/// # Safety
/// Only the kernel calls this, in privileged mode.
pub unsafe fn not_self(tskid: ID) -> Result<(), ER> {
    if cfg!(chk_self)
        && !crate::cpu::task_independent()
        && tskid == (**crate::task::knl_ctxtsk.get()).tskid
    {
        return Err(trs_types::E_OBJ);
    }
    Ok(())
}

/// `CHK_PAR`: a task priority (`CHECK_PRI`).
pub fn priority(pri: PRI) -> Result<(), ER> {
    par((1..=CNF_MAX_TSKPRI).contains(&pri))
}

/// `CHK_PAR`: a condition that the parameters must meet.
pub fn par(valid: bool) -> Result<(), ER> {
    if cfg!(chk_par) && !valid {
        return Err(trs_types::E_PAR);
    }
    Ok(())
}

pub fn timeout(tmout: TMO) -> Result<(), ER> {
    par(tmout >= trs_types::TMO_FEVR)
}

/// `CHK_RSATR`: no attribute bits other than `valid`.
pub fn attributes(atr: ATR, valid: ATR) -> Result<(), ER> {
    if cfg!(chk_rsatr) && atr & !valid != 0 {
        return Err(trs_types::E_RSATR);
    }
    Ok(())
}

/// `CHK_CTX`: the caller may be made to wait.
///
/// # Safety
/// Only the kernel calls this, in privileged mode.
pub unsafe fn dispatch() -> Result<(), ER> {
    if cfg!(chk_ctx) && crate::cpu::dispatch_disabled() {
        return Err(trs_types::E_CTX);
    }
    Ok(())
}

/// `CHK_CTX`: the caller is a task, not a handler.
///
/// # Safety
/// Only the kernel calls this, in privileged mode.
pub unsafe fn in_task() -> Result<(), ER> {
    if cfg!(chk_ctx) && crate::cpu::task_independent() {
        return Err(trs_types::E_CTX);
    }
    Ok(())
}

/// A system call's return value: the value, or the error code.
pub fn code(result: Result<ER, ER>) -> ER {
    result.unwrap_or_else(|error| error)
}
