//! Event flags (was `kernel/tkernel/eventflag.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ptr;
use trs_types::{
    ATR, CNF_MAX_FLGID, ER, E_LIMIT, E_OBJ, E_OK, ID, INT, QUEUE, TA_TPRI, TA_WMUL, TCB, TMO,
    TTW_FLG, TWF_BITCLR, TWF_CLR, TWF_ORW, T_CFLG, UINT, WINFO_FLG, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::knl_ctxtsk;
#[cfg(any(use_func_tk_ref_flg, use_func_td_ref_flg))]
use crate::wait::knl_wait_tskid;
use crate::wait::{knl_gcb_change_priority, knl_gcb_make_wait, knl_wait_release_ok};

/// Event flag control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct FLGCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    flgid: ID,
    exinf: *mut core::ffi::c_void,
    flgatr: ATR,
    flgptn: UINT,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(FLGCB, flgid, flgatr);

static FLAGS: Table<FLGCB, { CNF_MAX_FLGID as usize }> = Table::new();

/// Whether the pattern ends a wait for `waiptn`: any of its bits with
/// `TWF_ORW`, otherwise all of them.
fn satisfied(flgptn: UINT, waiptn: UINT, wfmode: UINT) -> bool {
    if wfmode & TWF_ORW != 0 {
        flgptn & waiptn != 0
    } else {
        flgptn & waiptn == waiptn
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_eventflag_initialize() -> ER {
    FLAGS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_flg(pk_cflg: *const T_CFLG) -> ID {
    check::code(create(&*pk_cflg))
}

unsafe fn create(packet: &T_CFLG) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_WMUL;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.flgatr, valid)?;

    critical_section(|| {
        let (cb, flgid) = FLAGS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).flgatr = packet.flgatr;
        (*cb).flgptn = packet.iflgptn;
        #[cfg(use_object_name)]
        if packet.flgatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok(flgid)
    })
}

#[cfg(use_func_tk_del_flg)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_flg(flgid: ID) -> ER {
    check::code(check::id(flgid, CNF_MAX_FLGID).and_then(|()| {
        critical_section(|| {
            FLAGS.delete(FLAGS.existing(flgid)?);
            Ok(E_OK)
        })
    }))
}

#[no_mangle]
pub unsafe extern "C" fn tk_set_flg(flgid: ID, setptn: UINT) -> ER {
    check::code(set(flgid, setptn))
}

unsafe fn set(flgid: ID, setptn: UINT) -> Result<ER, ER> {
    check::id(flgid, CNF_MAX_FLGID)?;
    critical_section(|| {
        let cb = FLAGS.existing(flgid)?;
        (*cb).flgptn |= setptn;

        // Release, in queue order, the waiters that are now satisfied
        let head = &raw mut (*cb).wait_queue;
        let mut q = (*head).next;
        while q != head {
            let tcb: *mut TCB = q.cast();
            q = (*q).next;
            let WINFO_FLG {
                waiptn,
                wfmode,
                p_flgptn,
            } = (*tcb).winfo.flg;
            if !satisfied((*cb).flgptn, waiptn, wfmode) {
                continue;
            }
            *p_flgptn = (*cb).flgptn;
            knl_wait_release_ok(tcb);

            // Clearing changes what the tasks behind can see
            if wfmode & TWF_BITCLR != 0 {
                (*cb).flgptn &= !waiptn;
                if (*cb).flgptn == 0 {
                    break;
                }
            }
            if wfmode & TWF_CLR != 0 {
                (*cb).flgptn = 0;
                break;
            }
        }
        Ok(E_OK)
    })
}

/// Keep only the bits that are set in `clrptn`.
#[no_mangle]
pub unsafe extern "C" fn tk_clr_flg(flgid: ID, clrptn: UINT) -> ER {
    check::code(check::id(flgid, CNF_MAX_FLGID).and_then(|()| {
        critical_section(|| {
            let cb = FLAGS.existing(flgid)?;
            (*cb).flgptn &= clrptn;
            Ok(E_OK)
        })
    }))
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, _oldpri: INT) {
    knl_gcb_change_priority(FLAGS.get((*tcb).wid).cast(), tcb);
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_FLG,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_FLG,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: None,
};

#[no_mangle]
pub unsafe extern "C" fn tk_wai_flg(
    flgid: ID,
    waiptn: UINT,
    wfmode: UINT,
    p_flgptn: *mut UINT,
    tmout: TMO,
) -> ER {
    check::code(wait(flgid, waiptn, wfmode, p_flgptn, tmout))
}

unsafe fn wait(
    flgid: ID,
    waiptn: UINT,
    wfmode: UINT,
    p_flgptn: *mut UINT,
    tmout: TMO,
) -> Result<ER, ER> {
    check::id(flgid, CNF_MAX_FLGID)?;
    check::par(waiptn != 0)?;
    check::par(wfmode & !(TWF_ORW | TWF_CLR | TWF_BITCLR) == 0)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let cb = FLAGS.existing(flgid)?;
        if (*cb).flgatr & TA_WMUL == 0 && !queue::is_empty(&raw const (*cb).wait_queue) {
            return Err(E_OBJ);
        }
        if satisfied((*cb).flgptn, waiptn, wfmode) {
            *p_flgptn = (*cb).flgptn;
            if wfmode & TWF_BITCLR != 0 {
                (*cb).flgptn &= !waiptn;
            }
            if wfmode & TWF_CLR != 0 {
                (*cb).flgptn = 0;
            }
        } else {
            let tcb = *knl_ctxtsk.get();
            (*tcb).wspec = if (*cb).flgatr & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.flg = WINFO_FLG {
                waiptn,
                wfmode,
                p_flgptn,
            };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[cfg(use_func_tk_ref_flg)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_flg(flgid: ID, pk_rflg: *mut trs_types::T_RFLG) -> ER {
    check::code(check::id(flgid, CNF_MAX_FLGID).and_then(|()| {
        critical_section(|| {
            let cb = FLAGS.existing(flgid)?;
            (*pk_rflg).exinf = (*cb).exinf;
            (*pk_rflg).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
            (*pk_rflg).flgptn = (*cb).flgptn;
            Ok(E_OK)
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_flg_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_eventflag_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_FLGID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = FLAGS.existing(id)?;
                if (*cb).flgatr & trs_types::TA_DSNAME == 0 {
                    return Err(E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_flg)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_flg(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| FLAGS.list(list, nent))
    }

    #[cfg(use_func_td_ref_flg)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_flg(flgid: ID, pk_rflg: *mut trs_types::TD_RFLG) -> ER {
        check::code(check::id(flgid, CNF_MAX_FLGID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = FLAGS.existing(flgid)?;
                (*pk_rflg).exinf = (*cb).exinf;
                (*pk_rflg).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rflg).flgptn = (*cb).flgptn;
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_flg_que)]
    #[no_mangle]
    unsafe extern "C" fn td_flg_que(flgid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(flgid, CNF_MAX_FLGID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = FLAGS.existing(flgid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
