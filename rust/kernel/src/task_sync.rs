//! Task-attached synchronization (was `kernel/tkernel/task_sync.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{
    ER, E_OK, ID, INT, RELTIM, TA_NULL, TCB, TMO, TMO_POL, TS_NONEXIST, TS_READY, TS_SUSPEND,
    TS_WAIT, TS_WAITSUS, TTW_DLY, TTW_SLP, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::queue;
use crate::task::{knl_ctxtsk, knl_make_non_ready, knl_make_ready};
use crate::task_manage::{alive, tcb, wrong_state};
use crate::wait::{knl_make_wait, knl_make_wait_reltim, knl_wait_release_ok};

#[cfg(use_func_tk_sus_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_sus_tsk(tskid: ID) -> ER {
    check::code(suspend(tskid))
}

#[cfg(use_func_tk_sus_tsk)]
unsafe fn suspend(tskid: ID) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if !alive(tcb) {
            return Err(wrong_state(tcb));
        }
        // From a handler this may be the running task, which cannot stop
        // while dispatching is disabled
        if tcb == *knl_ctxtsk.get()
            && *crate::task::knl_dispatch_disabled.get() >= trs_types::DDS_DISABLE
        {
            return Err(trs_types::E_CTX);
        }
        if (*tcb).suscnt == INT::MAX {
            return Err(trs_types::E_QOVR);
        }
        (*tcb).suscnt += 1;

        if (*tcb).state == TS_READY {
            knl_make_non_ready(tcb);
            (*tcb).state = TS_SUSPEND;
        } else if (*tcb).state == TS_WAIT {
            (*tcb).state = TS_WAITSUS;
        }
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_rsm_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_rsm_tsk(tskid: ID) -> ER {
    check::code(resume(tskid, false))
}

#[cfg(use_func_tk_frsm_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_frsm_tsk(tskid: ID) -> ER {
    check::code(resume(tskid, true))
}

/// Undo one suspension, or with `force` all of them.
#[cfg(any(use_func_tk_rsm_tsk, use_func_tk_frsm_tsk))]
unsafe fn resume(tskid: ID, force: bool) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        match (*tcb).state {
            TS_SUSPEND | TS_WAITSUS => {}
            TS_NONEXIST => return Err(trs_types::E_NOEXS),
            trs_types::TS_DORMANT | TS_READY | TS_WAIT => return Err(trs_types::E_OBJ),
            _ => return Err(trs_types::E_SYS),
        }
        (*tcb).suscnt = if force { 0 } else { (*tcb).suscnt - 1 };
        if (*tcb).suscnt == 0 {
            if (*tcb).state == TS_SUSPEND {
                knl_make_ready(tcb);
            } else {
                (*tcb).state = TS_WAIT;
            }
        }
        Ok(E_OK)
    })
}

#[cfg(any(use_func_tk_slp_tsk, use_func_tk_wup_tsk))]
static SLEEP: WSPEC = WSPEC {
    tskwait: TTW_SLP,
    chg_pri_hook: None,
    rel_wai_hook: None,
};

#[cfg(use_func_tk_slp_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_slp_tsk(tmout: TMO) -> ER {
    check::code(sleep(tmout))
}

#[cfg(use_func_tk_slp_tsk)]
unsafe fn sleep(tmout: TMO) -> Result<ER, ER> {
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let tcb: *mut TCB = *knl_ctxtsk.get();
        if (*tcb).wupcnt > 0 {
            (*tcb).wupcnt -= 1;
            return;
        }
        wercd.write_volatile(trs_types::E_TMOUT);
        if tmout != TMO_POL {
            (*tcb).wspec = &SLEEP;
            (*tcb).wid = 0;
            (*tcb).wercd = wercd;
            knl_make_wait(tmout, TA_NULL);
            queue::init(&raw mut (*tcb).tskque);
        }
    });
    Ok(ptr::read_volatile(wercd))
}

#[cfg(use_func_tk_wup_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_wup_tsk(tskid: ID) -> ER {
    check::code(wake(tskid))
}

#[cfg(use_func_tk_wup_tsk)]
unsafe fn wake(tskid: ID) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if !alive(tcb) {
            return Err(wrong_state(tcb));
        }
        if (*tcb).state & TS_WAIT != 0 && ptr::eq((*tcb).wspec, &SLEEP) {
            knl_wait_release_ok(tcb);
        } else if (*tcb).wupcnt == INT::MAX {
            return Err(trs_types::E_QOVR);
        } else {
            (*tcb).wupcnt += 1;
        }
        Ok(E_OK)
    })
}

/// Take back the wakeups not yet used, and say how many there were.
#[cfg(use_func_tk_can_wup)]
#[no_mangle]
pub unsafe extern "C" fn tk_can_wup(tskid: ID) -> INT {
    check::code(cancel_wakeups(tskid))
}

#[cfg(use_func_tk_can_wup)]
unsafe fn cancel_wakeups(tskid: ID) -> Result<INT, ER> {
    check::task_id_or_self(tskid)?;
    critical_section(|| {
        let tcb = crate::task_manage::tcb_or_self(tskid);
        match (*tcb).state {
            TS_NONEXIST => Err(trs_types::E_NOEXS),
            trs_types::TS_DORMANT => Err(trs_types::E_OBJ),
            _ => Ok(core::mem::replace(&mut (*tcb).wupcnt, 0)),
        }
    })
}

#[cfg(use_func_tk_dly_tsk)]
static DELAY: WSPEC = WSPEC {
    tskwait: TTW_DLY,
    chg_pri_hook: None,
    rel_wai_hook: None,
};

#[cfg(use_func_tk_dly_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_dly_tsk(dlytim: RELTIM) -> ER {
    check::code(delay(dlytim))
}

#[cfg(use_func_tk_dly_tsk)]
unsafe fn delay(dlytim: RELTIM) -> Result<ER, ER> {
    check::par(dlytim <= 0x7FFF_FFFF)?;
    check::dispatch()?;

    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    if dlytim > 0 {
        critical_section(|| {
            let tcb: *mut TCB = *knl_ctxtsk.get();
            (*tcb).wspec = &DELAY;
            (*tcb).wid = 0;
            (*tcb).wercd = wercd;
            knl_make_wait_reltim(dlytim, TA_NULL);
            queue::init(&raw mut (*tcb).tskque);
        });
    }
    Ok(ptr::read_volatile(wercd))
}
