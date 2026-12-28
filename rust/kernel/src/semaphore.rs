//! Semaphores (was `kernel/tkernel/semaphore.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]
// The C names, which the remaining C code uses
#![allow(non_upper_case_globals)]

use core::ptr;
use trs_types::{
    ATR, CNF_MAX_SEMID, ER, E_LIMIT, E_OK, E_PAR, E_QOVR, ID, INT, QUEUE, TA_CNT, TA_TPRI, TCB,
    TMO, TTW_SEM, T_CSEM, WINFO_SEM, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::task::knl_ctxtsk;
#[cfg(any(use_func_tk_ref_sem, use_func_td_ref_sem))]
use crate::wait::knl_wait_tskid;
use crate::wait::{
    knl_gcb_change_priority, knl_gcb_make_wait, knl_gcb_top_of_wait_queue, knl_wait_release_ok,
};

const NUM_SEMID: usize = CNF_MAX_SEMID as usize;

/// Semaphore control block. It starts as a `GCB` does, for the common wait
/// routines.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct SEMCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    semid: ID,
    exinf: *mut core::ffi::c_void,
    sematr: ATR,
    semcnt: INT,
    maxsem: INT,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(SEMCB, semid, sematr);

static SEMAPHORES: Table<SEMCB, NUM_SEMID> = Table::new();

#[no_mangle]
pub unsafe extern "C" fn knl_semaphore_initialize() -> ER {
    SEMAPHORES.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_sem(pk_csem: *const T_CSEM) -> ID {
    check::code(create(&*pk_csem))
}

unsafe fn create(packet: &T_CSEM) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_CNT;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.sematr, valid)?;
    check::par(packet.isemcnt >= 0)?;
    check::par(packet.maxsem > 0)?;
    check::par(packet.maxsem >= packet.isemcnt)?;

    critical_section(|| {
        let (cb, semid) = SEMAPHORES.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).sematr = packet.sematr;
        (*cb).semcnt = packet.isemcnt;
        (*cb).maxsem = packet.maxsem;
        #[cfg(use_object_name)]
        if packet.sematr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(semid)
    })
}

#[cfg(use_func_tk_del_sem)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_sem(semid: ID) -> ER {
    check::code(delete(semid))
}

#[cfg(use_func_tk_del_sem)]
unsafe fn delete(semid: ID) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    critical_section(|| {
        SEMAPHORES.delete(SEMAPHORES.existing(semid)?);
        Ok(E_OK)
    })
}

#[no_mangle]
pub unsafe extern "C" fn tk_sig_sem(semid: ID, cnt: INT) -> ER {
    check::code(signal(semid, cnt))
}

unsafe fn signal(semid: ID, cnt: INT) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    check::par(cnt > 0)?;
    critical_section(|| {
        let cb = SEMAPHORES.existing(semid)?;
        if cnt > (*cb).maxsem.wrapping_sub((*cb).semcnt) {
            return Err(E_QOVR);
        }
        (*cb).semcnt = (*cb).semcnt.wrapping_add(cnt);

        // Release the waiters that can now be satisfied
        let head = &raw mut (*cb).wait_queue;
        let mut q = (*head).next;
        while q != head {
            let tcb: *mut TCB = q.cast();
            q = (*q).next;
            let wanted = (*tcb).winfo.sem.cnt;
            if (*cb).semcnt < wanted {
                // Without TA_CNT, nobody overtakes the first waiter
                if (*cb).sematr & TA_CNT == 0 {
                    break;
                }
                continue;
            }
            knl_wait_release_ok(tcb);
            (*cb).semcnt -= wanted;
            if (*cb).semcnt <= 0 {
                break;
            }
        }
        Ok(E_OK)
    })
}

/// A waiter's priority changed (`oldpri >= 0`) or a waiter left.
unsafe fn reallocate(tcb: *mut TCB, oldpri: INT) {
    let cb = SEMAPHORES.get((*tcb).wid);
    if oldpri >= 0 {
        knl_gcb_change_priority(cb.cast(), tcb);
    }
    if (*cb).sematr & TA_CNT != 0 {
        return;
    }
    // Serve the queue from its head for as long as the count lasts
    let head = &raw mut (*cb).wait_queue;
    let mut q = (*head).next;
    while q != head {
        let top: *mut TCB = q.cast();
        q = (*q).next;
        let wanted = (*top).winfo.sem.cnt;
        if (*cb).semcnt < wanted {
            break;
        }
        knl_wait_release_ok(top);
        (*cb).semcnt -= wanted;
    }
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, oldpri: INT) {
    reallocate(tcb, oldpri);
}

unsafe extern "C" fn wait_released(tcb: *mut TCB) {
    reallocate(tcb, -1);
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_SEM,
    chg_pri_hook: None,
    rel_wai_hook: Some(wait_released),
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_SEM,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: Some(wait_released),
};

#[no_mangle]
pub unsafe extern "C" fn tk_wai_sem(semid: ID, cnt: INT, tmout: TMO) -> ER {
    check::code(acquire(semid, cnt, tmout))
}

unsafe fn acquire(semid: ID, cnt: INT, tmout: TMO) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    check::par(cnt > 0)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let cb = SEMAPHORES.existing(semid)?;
        if cfg!(chk_par) && cnt > (*cb).maxsem {
            return Err(E_PAR);
        }
        let tcb = *knl_ctxtsk.get();
        let first = (*cb).sematr & TA_CNT != 0 || knl_gcb_top_of_wait_queue(cb.cast(), tcb) == tcb;
        if first && (*cb).semcnt >= cnt {
            (*cb).semcnt -= cnt;
        } else {
            (*tcb).wspec = if (*cb).sematr & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.sem = WINFO_SEM { cnt };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[cfg(use_func_tk_ref_sem)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_sem(semid: ID, pk_rsem: *mut trs_types::T_RSEM) -> ER {
    check::code(refer(semid, pk_rsem))
}

#[cfg(use_func_tk_ref_sem)]
unsafe fn refer(semid: ID, packet: *mut trs_types::T_RSEM) -> Result<ER, ER> {
    check::id(semid, CNF_MAX_SEMID)?;
    critical_section(|| {
        let cb = SEMAPHORES.existing(semid)?;
        (*packet).exinf = (*cb).exinf;
        (*packet).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
        (*packet).semcnt = (*cb).semcnt;
        Ok(E_OK)
    })
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_sem_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_semaphore_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_SEMID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = SEMAPHORES.existing(id)?;
                if (*cb).sematr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    /// The IDs of the semaphores that exist.
    #[cfg(use_func_td_lst_sem)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_sem(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| SEMAPHORES.list(list, nent))
    }

    #[cfg(use_func_td_ref_sem)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_sem(semid: ID, pk_rsem: *mut trs_types::TD_RSEM) -> ER {
        check::code(check::id(semid, CNF_MAX_SEMID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = SEMAPHORES.existing(semid)?;
                (*pk_rsem).exinf = (*cb).exinf;
                (*pk_rsem).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rsem).semcnt = (*cb).semcnt;
                Ok(E_OK)
            })
        }))
    }

    /// The IDs of the tasks waiting for a semaphore, in queue order.
    #[cfg(use_func_td_sem_que)]
    #[no_mangle]
    unsafe extern "C" fn td_sem_que(semid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(semid, CNF_MAX_SEMID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = SEMAPHORES.existing(semid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
