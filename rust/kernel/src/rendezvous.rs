//! Rendezvous ports (was `kernel/tkernel/rendezvous.c`), part of the legacy
//! API. A task calls a port and waits until another accepts the call and
//! replies. The two sides are matched by their bit patterns.
//!
//! A caller keeps one wait from the call to the reply: `cal` until it is
//! accepted, then `rdv`. The kernel rewrites its wait information in place.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid
//! for the sizes given.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr;
use trs_types::{
    ATR, CNF_MAX_PORID, CNF_MAX_TSKID, ER, E_LIMIT, E_OBJ, E_OK, E_TMOUT, ID, INT, QUEUE, RNO, SZ,
    TA_TPRI, TCB, TMO, TMO_FEVR, TMO_POL, TS_WAIT, TTW_ACP, TTW_CAL, TTW_RDV, T_CPOR, UINT,
    WINFO_ACP, WINFO_CAL, WINFO_RDV, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::{knl_ctxtsk, knl_tcb_table};
use crate::tstdlib::knl_memcpy;
#[cfg(any(use_func_tk_ref_por, use_func_td_ref_por))]
use crate::wait::knl_wait_tskid;
use crate::wait::{
    cancel, insert_by_priority, knl_gcb_change_priority, knl_gcb_make_wait, knl_make_wait,
    knl_wait_release_ok, wait_forever,
};

/// Port control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct PORCB {
    /// The callers waiting to be accepted
    wait_queue: QUEUE,
    /// 0 while the control block is free
    porid: ID,
    exinf: *mut c_void,
    poratr: ATR,
    /// The tasks waiting to accept
    accept_queue: QUEUE,
    maxcmsz: INT,
    maxrmsz: INT,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(PORCB, porid, poratr);

static PORTS: Table<PORCB, { CNF_MAX_PORID as usize }> = Table::new();

/// A rendezvous number is the caller's task ID with a count above it.
const COUNT_SHIFT: u32 = RNO::BITS / 2;

unsafe fn new_number(caller: *mut TCB) -> RNO {
    let number = (*caller).wrdvno;
    (*caller).wrdvno = number.wrapping_add(1 << COUNT_SHIFT);
    number
}

/// The task a rendezvous number belongs to. Checked even without `CHK_ID`.
unsafe fn caller_of(rdvno: RNO) -> Result<*mut TCB, ER> {
    let tskid = (rdvno as UINT & ((1 << COUNT_SHIFT) - 1)) as ID;
    if !(1..=CNF_MAX_TSKID).contains(&tskid) {
        return Err(E_OBJ);
    }
    Ok(knl_tcb_table.get().cast::<TCB>().add(tskid as usize - 1))
}

/// Whether the task is still waiting for the reply to this rendezvous.
unsafe fn awaits_reply(caller: *mut TCB, rdvno: RNO) -> bool {
    (*caller).state & TS_WAIT != 0
        && ptr::eq((*caller).wspec, &WAIT_REPLY)
        && rdvno == (*caller).winfo.rdv.rdvno
}

unsafe fn copy(to: *mut c_void, from: *const c_void, size: INT) {
    if size > 0 {
        knl_memcpy(to, from, size as SZ);
    }
}

/// The first task on the queue for which `matches` holds, or null.
unsafe fn find(head: *mut QUEUE, matches: impl Fn(*mut TCB) -> bool) -> *mut TCB {
    let mut q = (*head).next;
    while q != head {
        if matches(q.cast()) {
            return q.cast();
        }
        q = (*q).next;
    }
    ptr::null_mut()
}

unsafe fn find_acceptor(cb: *mut PORCB, calptn: UINT) -> *mut TCB {
    find(&raw mut (*cb).accept_queue, |tcb| unsafe {
        calptn & (*tcb).winfo.acp.acpptn != 0
    })
}

/// Give a waiting acceptor the call, and end its wait.
unsafe fn accept(tcb: *mut TCB, rdvno: RNO, msg: *const c_void, cmsgsz: INT) {
    let WINFO_ACP {
        msg: to,
        p_rdvno,
        p_cmsgsz,
        ..
    } = (*tcb).winfo.acp;
    copy(to, msg, cmsgsz);
    *p_rdvno = rdvno;
    *p_cmsgsz = cmsgsz;
    knl_wait_release_ok(tcb);
}

fn calls_by_priority(atr: ATR) -> &'static WSPEC {
    if atr & TA_TPRI != 0 {
        &CALL_BY_PRIORITY
    } else {
        &CALL_FIFO
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_rendezvous_initialize() -> ER {
    PORTS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_por(pk_cpor: *const T_CPOR) -> ID {
    check::code(create(&*pk_cpor))
}

unsafe fn create(packet: &T_CPOR) -> Result<ID, ER> {
    let mut valid = TA_TPRI;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.poratr, valid)?;
    check::par(packet.maxcmsz >= 0)?;
    check::par(packet.maxrmsz >= 0)?;
    check::in_task()?;

    critical_section(|| {
        let (cb, porid) = PORTS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).poratr = packet.poratr;
        queue::init(&raw mut (*cb).accept_queue);
        (*cb).maxcmsz = packet.maxcmsz;
        (*cb).maxrmsz = packet.maxrmsz;
        #[cfg(use_object_name)]
        if packet.poratr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(porid)
    })
}

#[cfg(use_func_tk_del_por)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_por(porid: ID) -> ER {
    check::code(delete(porid))
}

#[cfg(use_func_tk_del_por)]
unsafe fn delete(porid: ID) -> Result<ER, ER> {
    check::id(porid, CNF_MAX_PORID)?;
    check::in_task()?;
    critical_section(|| {
        let cb = PORTS.existing(porid)?;
        // Callers first: the order decides who runs first
        crate::wait::knl_wait_delete(&raw mut (*cb).wait_queue);
        crate::wait::knl_wait_delete(&raw mut (*cb).accept_queue);
        PORTS.delete(cb);
        Ok(E_OK)
    })
}

unsafe extern "C" fn caller_priority_changed(tcb: *mut TCB, _oldpri: INT) {
    knl_gcb_change_priority(PORTS.get((*tcb).wid).cast(), tcb);
}

static CALL_FIFO: WSPEC = WSPEC {
    tskwait: TTW_CAL,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static CALL_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_CAL,
    chg_pri_hook: Some(caller_priority_changed),
    rel_wai_hook: None,
};
static WAIT_REPLY: WSPEC = WSPEC {
    tskwait: TTW_RDV,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static WAIT_ACCEPT: WSPEC = WSPEC {
    tskwait: TTW_ACP,
    chg_pri_hook: None,
    rel_wai_hook: None,
};

#[no_mangle]
pub unsafe extern "C" fn tk_cal_por(
    porid: ID,
    calptn: UINT,
    msg: *mut c_void,
    cmsgsz: INT,
    tmout: TMO,
) -> INT {
    check::code(call(porid, calptn, msg, cmsgsz, tmout))
}

/// Returns the length of the reply.
unsafe fn call(
    porid: ID,
    calptn: UINT,
    msg: *mut c_void,
    cmsgsz: INT,
    tmout: TMO,
) -> Result<INT, ER> {
    check::id(porid, CNF_MAX_PORID)?;
    check::par(calptn != 0)?;
    check::par(cmsgsz >= 0)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes these, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    let mut size: INT = 0;
    let rmsgsz = &raw mut size;
    critical_section(|| {
        let cb = PORTS.existing(porid)?;
        check::par(cmsgsz <= (*cb).maxcmsz)?;

        let tcb = *knl_ctxtsk.get();
        let acceptor = find_acceptor(cb, calptn);
        if !acceptor.is_null() {
            let rdvno = new_number(tcb);
            accept(acceptor, rdvno, msg, cmsgsz);

            // The call is accepted, so only the reply is left to wait for,
            // with no time limit
            *wercd = E_TMOUT;
            (*tcb).wspec = &WAIT_REPLY;
            (*tcb).wid = 0;
            (*tcb).wercd = wercd;
            (*tcb).winfo.rdv = WINFO_RDV {
                rdvno,
                msg,
                maxrmsz: (*cb).maxrmsz,
                p_rmsgsz: rmsgsz,
            };
            knl_make_wait(TMO_FEVR, (*cb).poratr);
            queue::init(&raw mut (*tcb).tskque);
        } else {
            (*tcb).wspec = calls_by_priority((*cb).poratr);
            (*tcb).wercd = wercd;
            (*tcb).winfo.cal = WINFO_CAL {
                calptn,
                msg,
                cmsgsz,
                p_rmsgsz: rmsgsz,
            };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok::<(), ER>(())
    })?;
    let ercd = ptr::read_volatile(wercd);
    if ercd < E_OK {
        Err(ercd)
    } else {
        Ok(ptr::read_volatile(rmsgsz))
    }
}

#[no_mangle]
pub unsafe extern "C" fn tk_acp_por(
    porid: ID,
    acpptn: UINT,
    p_rdvno: *mut RNO,
    msg: *mut c_void,
    tmout: TMO,
) -> INT {
    check::code(accept_call(porid, acpptn, p_rdvno, msg, tmout))
}

/// Returns the length of the call message.
unsafe fn accept_call(
    porid: ID,
    acpptn: UINT,
    p_rdvno: *mut RNO,
    msg: *mut c_void,
    tmout: TMO,
) -> Result<INT, ER> {
    check::id(porid, CNF_MAX_PORID)?;
    check::par(acpptn != 0)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes these, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    let mut size: INT = 0;
    let cmsgsz = &raw mut size;
    critical_section(|| {
        let cb = PORTS.existing(porid)?;
        let caller = find(&raw mut (*cb).wait_queue, |tcb| unsafe {
            acpptn & (*tcb).winfo.cal.calptn != 0
        });

        if !caller.is_null() {
            let rdvno = new_number(caller);
            *p_rdvno = rdvno;
            // Read all of `cal` before `rdv` overwrites it
            let call = (*caller).winfo.cal;
            *cmsgsz = call.cmsgsz;
            copy(msg, call.msg, call.cmsgsz);

            // The caller now waits for the reply, with no time limit
            cancel(caller);
            (*caller).wspec = &WAIT_REPLY;
            (*caller).wid = 0;
            (*caller).winfo.rdv = WINFO_RDV {
                rdvno,
                msg: call.msg,
                maxrmsz: (*cb).maxrmsz,
                p_rmsgsz: call.p_rmsgsz,
            };
            wait_forever(caller);
            queue::init(&raw mut (*caller).tskque);
        } else {
            *wercd = E_TMOUT;
            if tmout != TMO_POL {
                let tcb = *knl_ctxtsk.get();
                (*tcb).wspec = &WAIT_ACCEPT;
                (*tcb).wid = porid;
                (*tcb).wercd = wercd;
                (*tcb).winfo.acp = WINFO_ACP {
                    acpptn,
                    msg,
                    p_rdvno,
                    p_cmsgsz: cmsgsz,
                };
                knl_make_wait(tmout, (*cb).poratr);
                queue::insert(&raw mut (*tcb).tskque, &raw mut (*cb).accept_queue);
            }
        }
        Ok::<(), ER>(())
    })?;
    let ercd = ptr::read_volatile(wercd);
    if ercd < E_OK {
        Err(ercd)
    } else {
        Ok(ptr::read_volatile(cmsgsz))
    }
}

/// Pass an accepted call on to another port, as if the caller had called it.
#[cfg(use_func_tk_fwd_por)]
#[no_mangle]
pub unsafe extern "C" fn tk_fwd_por(
    porid: ID,
    calptn: UINT,
    rdvno: RNO,
    msg: *const c_void,
    cmsgsz: INT,
) -> ER {
    check::code(forward(porid, calptn, rdvno, msg, cmsgsz))
}

#[cfg(use_func_tk_fwd_por)]
unsafe fn forward(
    porid: ID,
    calptn: UINT,
    rdvno: RNO,
    msg: *const c_void,
    cmsgsz: INT,
) -> Result<ER, ER> {
    check::id(porid, CNF_MAX_PORID)?;
    check::par(calptn != 0)?;
    let caller = caller_of(rdvno)?;
    check::par(cmsgsz >= 0)?;
    check::in_task()?;

    critical_section(|| {
        let cb = PORTS.existing(porid)?;
        check::par(cmsgsz <= (*cb).maxcmsz)?;
        if !awaits_reply(caller, rdvno) {
            return Err(E_OBJ);
        }
        // The caller's reply buffer must be large enough for the new port
        let reply = (*caller).winfo.rdv;
        if (*cb).maxrmsz > reply.maxrmsz {
            return Err(E_OBJ);
        }
        check::par(cmsgsz <= reply.maxrmsz)?;

        let acceptor = find_acceptor(cb, calptn);
        if !acceptor.is_null() {
            let new_rdvno = new_number(caller);
            accept(acceptor, new_rdvno, msg, cmsgsz);
            (*caller).winfo.rdv = WINFO_RDV {
                rdvno: new_rdvno,
                maxrmsz: (*cb).maxrmsz,
                ..reply
            };
        } else {
            // Back to waiting to be accepted. The reply buffer holds the
            // message until then.
            (*caller).wspec = calls_by_priority((*cb).poratr);
            (*caller).wid = porid;
            (*caller).winfo.cal = WINFO_CAL {
                calptn,
                msg: reply.msg,
                cmsgsz,
                p_rmsgsz: reply.p_rmsgsz,
            };
            wait_forever(caller);
            if (*cb).poratr & TA_TPRI != 0 {
                insert_by_priority(caller, &raw mut (*cb).wait_queue);
            } else {
                queue::insert(&raw mut (*caller).tskque, &raw mut (*cb).wait_queue);
            }
            copy(reply.msg, msg, cmsgsz);
        }
        Ok(E_OK)
    })
}

#[no_mangle]
pub unsafe extern "C" fn tk_rpl_rdv(rdvno: RNO, msg: *const c_void, rmsgsz: INT) -> ER {
    check::code(reply(rdvno, msg, rmsgsz))
}

unsafe fn reply(rdvno: RNO, msg: *const c_void, rmsgsz: INT) -> Result<ER, ER> {
    let caller = caller_of(rdvno)?;
    check::par(rmsgsz >= 0)?;
    check::in_task()?;

    critical_section(|| {
        if !awaits_reply(caller, rdvno) {
            return Err(E_OBJ);
        }
        let wait = (*caller).winfo.rdv;
        check::par(rmsgsz <= wait.maxrmsz)?;
        copy(wait.msg, msg, rmsgsz);
        *wait.p_rmsgsz = rmsgsz;
        knl_wait_release_ok(caller);
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_ref_por)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_por(porid: ID, pk_rpor: *mut trs_types::T_RPOR) -> ER {
    check::code(check::id(porid, CNF_MAX_PORID).and_then(|()| {
        critical_section(|| {
            let cb = PORTS.existing(porid)?;
            (*pk_rpor).exinf = (*cb).exinf;
            (*pk_rpor).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
            (*pk_rpor).atsk = knl_wait_tskid(&raw mut (*cb).accept_queue);
            (*pk_rpor).maxcmsz = (*cb).maxcmsz;
            (*pk_rpor).maxrmsz = (*cb).maxrmsz;
            Ok(E_OK)
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(any(use_func_td_cal_que, use_func_td_acp_que))]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_rendezvous_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_PORID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = PORTS.existing(id)?;
                if (*cb).poratr & trs_types::TA_DSNAME == 0 {
                    return Err(E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_por)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_por(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| PORTS.list(list, nent))
    }

    #[cfg(use_func_td_ref_por)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_por(porid: ID, pk_rpor: *mut trs_types::TD_RPOR) -> ER {
        check::code(check::id(porid, CNF_MAX_PORID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = PORTS.existing(porid)?;
                (*pk_rpor).exinf = (*cb).exinf;
                (*pk_rpor).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rpor).atsk = knl_wait_tskid(&raw mut (*cb).accept_queue);
                (*pk_rpor).maxcmsz = (*cb).maxcmsz;
                (*pk_rpor).maxrmsz = (*cb).maxrmsz;
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_cal_que)]
    #[no_mangle]
    unsafe extern "C" fn td_cal_que(porid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(porid, CNF_MAX_PORID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = PORTS.existing(porid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }

    #[cfg(use_func_td_acp_que)]
    #[no_mangle]
    unsafe extern "C" fn td_acp_que(porid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(porid, CNF_MAX_PORID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = PORTS.existing(porid)?;
                Ok(list_waiters(&raw mut (*cb).accept_queue, list, nent))
            })
        }))
    }
}
