//! Mailboxes (was `kernel/tkernel/mailbox.c`). A message is passed by address:
//! the kernel links it through its first word and never copies it.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid. A
//! sent message belongs to the mailbox until it is received.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{
    ATR, CNF_MAX_MBXID, ER, E_LIMIT, E_OK, E_PAR, ID, INT, QUEUE, TA_MPRI, TA_TPRI, TCB, TMO,
    TTW_MBX, T_CMBX, T_MSG, T_MSG_PRI, WINFO_MBX, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::knl_ctxtsk;
#[cfg(any(use_func_tk_ref_mbx, use_func_td_ref_mbx))]
use crate::wait::knl_wait_tskid;
use crate::wait::{knl_gcb_change_priority, knl_gcb_make_wait, knl_wait_release_ok};

/// Mailbox control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct MBXCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    mbxid: ID,
    exinf: *mut core::ffi::c_void,
    mbxatr: ATR,
    /// Its link is the first queued message, or null
    mq_head: T_MSG,
    /// The last message of a FIFO queue, while it is not empty
    mq_tail: *mut T_MSG,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(MBXCB, mbxid, mbxatr);

static MAILBOXES: Table<MBXCB, { CNF_MAX_MBXID as usize }> = Table::new();

/// The message linked after `msg`.
unsafe fn next(msg: *mut T_MSG) -> *mut T_MSG {
    (*msg).msgque[0].cast()
}

unsafe fn set_next(msg: *mut T_MSG, to: *mut T_MSG) {
    (*msg).msgque[0] = to.cast();
}

unsafe fn first(cb: *mut MBXCB) -> *mut T_MSG {
    next(&raw mut (*cb).mq_head)
}

/// Queue behind the messages of the same priority or higher.
unsafe fn insert_by_priority(msg: *mut T_MSG_PRI, head: *mut T_MSG) {
    let mut before = head;
    let mut after = next(before);
    while !after.is_null() && (*after.cast::<T_MSG_PRI>()).msgpri <= (*msg).msgpri {
        before = after;
        after = next(before);
    }
    set_next(msg.cast(), after);
    set_next(before, msg.cast());
}

#[no_mangle]
pub unsafe extern "C" fn knl_mailbox_initialize() -> ER {
    MAILBOXES.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_mbx(pk_cmbx: *const T_CMBX) -> ID {
    check::code(create(&*pk_cmbx))
}

unsafe fn create(packet: &T_CMBX) -> Result<ID, ER> {
    let mut valid = TA_MPRI | TA_TPRI;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.mbxatr, valid)?;

    critical_section(|| {
        let (cb, mbxid) = MAILBOXES.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).mbxatr = packet.mbxatr;
        set_next(&raw mut (*cb).mq_head, ptr::null_mut());
        #[cfg(use_object_name)]
        if packet.mbxatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(mbxid)
    })
}

#[cfg(use_func_tk_del_mbx)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_mbx(mbxid: ID) -> ER {
    check::code(check::id(mbxid, CNF_MAX_MBXID).and_then(|()| {
        critical_section(|| {
            MAILBOXES.delete(MAILBOXES.existing(mbxid)?);
            Ok(E_OK)
        })
    }))
}

#[no_mangle]
pub unsafe extern "C" fn tk_snd_mbx(mbxid: ID, pk_msg: *mut T_MSG) -> ER {
    check::code(send(mbxid, pk_msg))
}

unsafe fn send(mbxid: ID, msg: *mut T_MSG) -> Result<ER, ER> {
    check::id(mbxid, CNF_MAX_MBXID)?;
    critical_section(|| {
        let cb = MAILBOXES.existing(mbxid)?;
        let by_priority = (*cb).mbxatr & TA_MPRI != 0;
        // Checked even without CHK_PAR
        if by_priority && (*msg.cast::<T_MSG_PRI>()).msgpri <= 0 {
            return Err(E_PAR);
        }

        if !queue::is_empty(&raw const (*cb).wait_queue) {
            // Hand it to the first waiting task
            let tcb: *mut TCB = (*cb).wait_queue.next.cast();
            *(*tcb).winfo.mbx.ppk_msg = msg;
            knl_wait_release_ok(tcb);
        } else if by_priority {
            insert_by_priority(msg.cast(), &raw mut (*cb).mq_head);
        } else {
            set_next(msg, ptr::null_mut());
            if first(cb).is_null() {
                set_next(&raw mut (*cb).mq_head, msg);
            } else {
                set_next((*cb).mq_tail, msg);
            }
            (*cb).mq_tail = msg;
        }
        Ok(E_OK)
    })
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, _oldpri: INT) {
    knl_gcb_change_priority(MAILBOXES.get((*tcb).wid).cast(), tcb);
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_MBX,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_MBX,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: None,
};

#[no_mangle]
pub unsafe extern "C" fn tk_rcv_mbx(mbxid: ID, ppk_msg: *mut *mut T_MSG, tmout: TMO) -> ER {
    check::code(receive(mbxid, ppk_msg, tmout))
}

unsafe fn receive(mbxid: ID, ppk_msg: *mut *mut T_MSG, tmout: TMO) -> Result<ER, ER> {
    check::id(mbxid, CNF_MAX_MBXID)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let cb = MAILBOXES.existing(mbxid)?;
        let msg = first(cb);
        if !msg.is_null() {
            *ppk_msg = msg;
            set_next(&raw mut (*cb).mq_head, next(msg));
        } else {
            let tcb = *knl_ctxtsk.get();
            (*tcb).wspec = if (*cb).mbxatr & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.mbx = WINFO_MBX { ppk_msg };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok::<(), ER>(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[cfg(use_func_tk_ref_mbx)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_mbx(mbxid: ID, pk_rmbx: *mut trs_types::T_RMBX) -> ER {
    check::code(check::id(mbxid, CNF_MAX_MBXID).and_then(|()| {
        critical_section(|| {
            let cb = MAILBOXES.existing(mbxid)?;
            (*pk_rmbx).exinf = (*cb).exinf;
            (*pk_rmbx).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
            (*pk_rmbx).pk_msg = first(cb);
            Ok(E_OK)
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_mbx_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_mailbox_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_MBXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MAILBOXES.existing(id)?;
                if (*cb).mbxatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_mbx)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_mbx(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| MAILBOXES.list(list, nent))
    }

    #[cfg(use_func_td_ref_mbx)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_mbx(mbxid: ID, pk_rmbx: *mut trs_types::TD_RMBX) -> ER {
        check::code(check::id(mbxid, CNF_MAX_MBXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MAILBOXES.existing(mbxid)?;
                (*pk_rmbx).exinf = (*cb).exinf;
                (*pk_rmbx).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rmbx).pk_msg = first(cb);
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_mbx_que)]
    #[no_mangle]
    unsafe extern "C" fn td_mbx_que(mbxid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mbxid, CNF_MAX_MBXID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = MAILBOXES.existing(mbxid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
