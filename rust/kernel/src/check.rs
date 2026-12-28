//! The parameter and context checks of the system calls
//! (`kernel/tkernel/check.h`). Each can be turned off in `config/config.h`.

use trs_types::{ATR, ER, TMO};

/// `CHK_ID`: the object ID is between 1 and `max`.
pub fn id(id: trs_types::ID, max: i32) -> Result<(), ER> {
    if cfg!(chk_id) && !(1..=max).contains(&id) {
        return Err(trs_types::E_ID);
    }
    Ok(())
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
