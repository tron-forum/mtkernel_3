//! Mutexes (was `kernel/tkernel/mutex.c`), with priority inheritance and
//! priority ceilings. Priorities here are the internal ones, from 0, where a
//! lower number is a higher priority.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.
//! The functions for the rest of the kernel take valid TCBs, with interrupts
//! disabled.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{
    ATR, CNF_MAX_MTXID, ER, E_ILUSE, E_LIMIT, E_OK, E_TMOUT, ID, INT, QUEUE, TA_CEILING,
    TA_INHERIT, TA_TFIFO, TCB, TMO, TMO_POL, TS_WAIT, TTW_MTX, T_CMTX, UB, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::{knl_change_task_priority, knl_ctxtsk};
#[cfg(any(use_func_tk_ref_mtx, use_func_td_ref_mtx))]
use crate::wait::knl_wait_tskid;
use crate::wait::{
    insert_by_priority, knl_gcb_change_priority, knl_make_wait, knl_wait_release_ok,
};

/// Mutex control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct MTXCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    mtxid: ID,
    exinf: *mut core::ffi::c_void,
    mtxatr: ATR,
    /// The priority ceiling of a `TA_CEILING` mutex
    ceilpri: UB,
    /// The task that holds it, or null
    mtxtsk: *mut TCB,
    /// The next mutex that task holds
    mtxlist: *mut MTXCB,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(MTXCB, mtxid, mtxatr);

static MUTEXES: Table<MTXCB, { CNF_MAX_MTXID as usize }> = Table::new();

/// `TA_TFIFO`, `TA_TPRI`, `TA_INHERIT` or `TA_CEILING`, which share two bits.
unsafe fn protocol(cb: *const MTXCB) -> ATR {
    (*cb).mtxatr & TA_CEILING
}

unsafe fn waited(cb: *const MTXCB) -> bool {
    !queue::is_empty(&raw const (*cb).wait_queue)
}

/// The priority of the first task waiting. There must be one.
unsafe fn head_priority(cb: *const MTXCB) -> INT {
    INT::from((*(*cb).wait_queue.next.cast::<TCB>()).priority)
}

/// The first of the mutexes a task holds. The TCB keeps it as an opaque
/// pointer.
unsafe fn held(tcb: *mut TCB) -> *mut *mut MTXCB {
    (&raw mut (*tcb).mtxlist).cast()
}

unsafe fn give(cb: *mut MTXCB, tcb: *mut TCB) {
    (*cb).mtxtsk = tcb;
    (*cb).mtxlist = *held(tcb);
    *held(tcb) = cb;
}

/// Apply the priority ceiling to the new holder.
unsafe fn raise_to_ceiling(cb: *const MTXCB, tcb: *mut TCB) {
    if protocol(cb) == TA_CEILING && (*tcb).priority > (*cb).ceilpri {
        knl_change_task_priority(tcb, INT::from((*cb).ceilpri));
    }
}

/// Pass a mutex that its holder has dropped to the first waiter, if any.
unsafe fn pass_on(cb: *mut MTXCB) {
    if waited(cb) {
        let next: *mut TCB = (*cb).wait_queue.next.cast();
        knl_wait_release_ok(next);
        give(cb, next);
        raise_to_ceiling(cb, next);
    } else {
        (*cb).mtxtsk = ptr::null_mut();
    }
}

/// Take `dropped` (which may be null) off the task's list, then set its
/// priority to the highest of its base priority and what the mutexes it still
/// holds call for.
unsafe fn release(tcb: *mut TCB, dropped: *mut MTXCB) {
    let base = INT::from((*tcb).bpriority);
    let mut priority = base;
    let mut link = held(tcb);
    while !(*link).is_null() {
        let cb = *link;
        if cb == dropped {
            *link = (*cb).mtxlist;
            continue;
        }
        match protocol(cb) {
            TA_CEILING => priority = priority.min(INT::from((*cb).ceilpri)),
            TA_INHERIT if waited(cb) => priority = priority.min(head_priority(cb)),
            _ => {}
        }
        link = &raw mut (*cb).mtxlist;
    }
    if priority != INT::from((*tcb).priority) {
        knl_change_task_priority(tcb, priority);
    }
}

/// Release every mutex of a task that is ending.
#[no_mangle]
pub unsafe extern "C" fn knl_signal_all_mutex(tcb: *mut TCB) {
    let mut cb = *held(tcb);
    while !cb.is_null() {
        // Passing it on reuses the link
        let following = (*cb).mtxlist;
        pass_on(cb);
        cb = following;
    }
}

/// The priority a task really gets when `priority` is asked for: no lower than
/// its mutexes call for. `E_ILUSE` if it is above the ceiling of a mutex that
/// the task holds or waits for.
#[no_mangle]
pub unsafe extern "C" fn knl_chg_pri_mutex(tcb: *mut TCB, priority: INT) -> INT {
    let mut needed = priority;
    // The lowest number that the ceilings allow
    let mut limit = 0;

    if (*tcb).state & TS_WAIT != 0 && (*(*tcb).wspec).tskwait & TTW_MTX != 0 {
        let cb = MUTEXES.get((*tcb).wid);
        if protocol(cb) == TA_CEILING {
            limit = limit.max(INT::from((*cb).ceilpri));
        }
    }

    let mut cb = *held(tcb);
    while !cb.is_null() {
        match protocol(cb) {
            TA_CEILING => {
                limit = limit.max(INT::from((*cb).ceilpri));
                needed = needed.min(INT::from((*cb).ceilpri));
            }
            TA_INHERIT if waited(cb) => needed = needed.min(head_priority(cb)),
            _ => {}
        }
        cb = (*cb).mtxlist;
    }

    if priority < limit {
        E_ILUSE
    } else {
        needed
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_mutex_initialize() -> ER {
    MUTEXES.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_mtx(pk_cmtx: *const T_CMTX) -> ID {
    check::code(create(&*pk_cmtx))
}

unsafe fn create(packet: &T_CMTX) -> Result<ID, ER> {
    let mut valid = TA_CEILING;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.mtxatr, valid)?;

    let ceilpri = if packet.mtxatr & TA_CEILING == TA_CEILING {
        check::par((1..=trs_types::CNF_MAX_TSKPRI).contains(&packet.ceilpri))?;
        // Task priorities start at 1
        packet.ceilpri.wrapping_sub(1) as UB
    } else {
        0
    };

    critical_section(|| {
        let (cb, mtxid) = MUTEXES.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).mtxatr = packet.mtxatr;
        (*cb).ceilpri = ceilpri;
        (*cb).mtxtsk = ptr::null_mut();
        (*cb).mtxlist = ptr::null_mut();
        #[cfg(use_object_name)]
        if packet.mtxatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(mtxid)
    })
}

#[cfg(use_func_tk_del_mtx)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_mtx(mtxid: ID) -> ER {
    check::code(check::id(mtxid, CNF_MAX_MTXID).and_then(|()| {
        critical_section(|| {
            let cb = MUTEXES.existing(mtxid)?;
            // The holder loses any priority that this mutex gave it
            if !(*cb).mtxtsk.is_null() {
                release((*cb).mtxtsk, cb);
            }
            MUTEXES.delete(cb);
            Ok(E_OK)
        })
    }))
}

/// A waiter's priority changed.
unsafe extern "C" fn priority_changed(tcb: *mut TCB, oldpri: INT) {
    let cb = MUTEXES.get((*tcb).wid);
    knl_gcb_change_priority(cb.cast(), tcb);

    if protocol(cb) == TA_INHERIT {
        let holder = (*cb).mtxtsk;
        if (*holder).priority > (*tcb).priority {
            knl_change_task_priority(holder, INT::from((*tcb).priority));
        } else if INT::from((*holder).priority) == oldpri {
            // The holder may have had its priority from this waiter
            release(holder, ptr::null_mut());
        }
    }
}

/// A waiter for a `TA_INHERIT` mutex stopped waiting.
unsafe extern "C" fn wait_released(tcb: *mut TCB) {
    let holder = (*MUTEXES.get((*tcb).wid)).mtxtsk;
    if (*holder).priority == (*tcb).priority {
        release(holder, ptr::null_mut());
    }
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_MTX,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_MTX,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: None,
};
static WAIT_INHERIT: WSPEC = WSPEC {
    tskwait: TTW_MTX,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: Some(wait_released),
};

#[no_mangle]
pub unsafe extern "C" fn tk_loc_mtx(mtxid: ID, tmout: TMO) -> ER {
    check::code(lock(mtxid, tmout))
}

unsafe fn lock(mtxid: ID, tmout: TMO) -> Result<ER, ER> {
    check::id(mtxid, CNF_MAX_MTXID)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited_for: ER = E_OK;
    let wercd = &raw mut waited_for;
    critical_section(|| {
        let cb = MUTEXES.existing(mtxid)?;
        let tcb = *knl_ctxtsk.get();
        if (*cb).mtxtsk == tcb {
            return Err(E_ILUSE); // Already locked by the caller
        }
        let protocol = protocol(cb);
        if protocol == TA_CEILING && (*tcb).bpriority < (*cb).ceilpri {
            return Err(E_ILUSE);
        }

        let holder = (*cb).mtxtsk;
        if holder.is_null() {
            give(cb, tcb);
            raise_to_ceiling(cb, tcb);
        } else {
            if tmout == TMO_POL {
                return Err(E_TMOUT);
            }
            if protocol == TA_INHERIT && (*holder).priority > (*tcb).priority {
                knl_change_task_priority(holder, INT::from((*tcb).priority));
            }
            ptr::write_volatile(wercd, E_TMOUT);
            (*tcb).wspec = match protocol {
                TA_TFIFO => &WAIT_FIFO,
                TA_INHERIT => &WAIT_INHERIT,
                _ => &WAIT_BY_PRIORITY,
            };
            (*tcb).wercd = wercd;
            (*tcb).wid = (*cb).mtxid;
            knl_make_wait(tmout, (*cb).mtxatr);
            if protocol == TA_TFIFO {
                queue::insert(&raw mut (*tcb).tskque, &raw mut (*cb).wait_queue);
            } else {
                insert_by_priority(tcb, &raw mut (*cb).wait_queue);
            }
        }
        Ok(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[no_mangle]
pub unsafe extern "C" fn tk_unl_mtx(mtxid: ID) -> ER {
    check::code(unlock(mtxid))
}

unsafe fn unlock(mtxid: ID) -> Result<ER, ER> {
    check::id(mtxid, CNF_MAX_MTXID)?;
    check::in_task()?;
    critical_section(|| {
        let cb = MUTEXES.existing(mtxid)?;
        let tcb = *knl_ctxtsk.get();
        if (*cb).mtxtsk != tcb {
            return Err(E_ILUSE); // Not locked by the caller
        }
        release(tcb, cb);
        pass_on(cb);
        Ok(E_OK)
    })
}

/// The ID of the holder, or 0.
#[cfg(any(use_func_tk_ref_mtx, use_func_td_ref_mtx))]
unsafe fn holder_id(cb: *const MTXCB) -> ID {
    if (*cb).mtxtsk.is_null() {
        0
    } else {
        (*(*cb).mtxtsk).tskid
    }
}

#[cfg(use_func_tk_ref_mtx)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_mtx(mtxid: ID, pk_rmtx: *mut trs_types::T_RMTX) -> ER {
    check::code(check::id(mtxid, CNF_MAX_MTXID).and_then(|()| {
        critical_section(|| {
            let cb = MUTEXES.existing(mtxid)?;
            (*pk_rmtx).exinf = (*cb).exinf;
            (*pk_rmtx).htsk = holder_id(cb);
            (*pk_rmtx).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
            Ok(E_OK)
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_mtx_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_mutex_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_MTXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MUTEXES.existing(id)?;
                if (*cb).mtxatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_mtx)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_mtx(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| MUTEXES.list(list, nent))
    }

    #[cfg(use_func_td_ref_mtx)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_mtx(mtxid: ID, pk_rmtx: *mut trs_types::TD_RMTX) -> ER {
        check::code(check::id(mtxid, CNF_MAX_MTXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MUTEXES.existing(mtxid)?;
                (*pk_rmtx).exinf = (*cb).exinf;
                (*pk_rmtx).htsk = holder_id(cb);
                (*pk_rmtx).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_mtx_que)]
    #[no_mangle]
    unsafe extern "C" fn td_mtx_que(mtxid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mtxid, CNF_MAX_MTXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MUTEXES.existing(mtxid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
