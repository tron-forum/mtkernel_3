//! Fixed-size memory pools (was `kernel/tkernel/mempfix.c`). Blocks are handed
//! out from the unused end of the pool, then from a list of returned ones.
//!
//! These calls hold the pool's object lock, so that they run with interrupts
//! enabled. Interrupts are disabled only to touch the wait queue.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.
//! A pool's memory belongs to the pool until it is deleted.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr;
use trs_types::{
    ATR, CNF_MAX_MPFID, ER, E_LIMIT, E_OK, E_PAR, ID, INT, OBJLOCK, QUEUE, SZ, TA_RNG3, TA_TPRI,
    TA_USERBUF, TCB, TMO, TTW_MPF, T_CMPF, UW, W, WINFO_MPF, WSPEC,
};

use crate::check;
use crate::cpu::{critical_section, interrupts_disabled};
use crate::klock::{knl_LockOBJ, knl_UnlockOBJ};
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::knl_ctxtsk;
#[cfg(any(use_func_tk_ref_mpf, use_func_td_ref_mpf))]
use crate::wait::knl_wait_tskid;
use crate::wait::{knl_gcb_change_priority, knl_gcb_make_wait, knl_wait_release_ok};

/// A returned block, on the free list.
#[repr(C)]
struct Block {
    next: *mut Block,
}

/// Fixed-size pool control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct MPFCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free or being set up
    mpfid: ID,
    exinf: *mut c_void,
    mpfatr: ATR,
    /// Number of blocks
    mpfcnt: W,
    /// Size of each
    blfsz: W,
    /// Size of the pool
    mpfsz: W,
    /// Number of free blocks
    frbcnt: W,
    mempool: *mut u8,
    /// The start of the part never handed out
    unused: *mut u8,
    freelist: *mut Block,
    lock: OBJLOCK,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(MPFCB, mpfid, mpfatr);

static POOLS: Table<MPFCB, { CNF_MAX_MPFID as usize }> = Table::new();

/// Run `f` on a pool that exists, holding its lock.
unsafe fn locked<R>(mpfid: ID, f: impl FnOnce(*mut MPFCB) -> Result<R, ER>) -> Result<R, ER> {
    let cb = POOLS.get(mpfid);
    knl_LockOBJ(&raw mut (*cb).lock);
    let result = POOLS.existing(mpfid).and_then(f);
    knl_UnlockOBJ(&raw mut (*cb).lock);
    result
}

#[no_mangle]
pub unsafe extern "C" fn knl_fix_memorypool_initialize() -> ER {
    for mpfid in 1..=CNF_MAX_MPFID {
        // A null link marks a free lock
        (*POOLS.get(mpfid)).lock.wtskq.next = ptr::null_mut();
    }
    POOLS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_mpf(pk_cmpf: *const T_CMPF) -> ID {
    check::code(create(&*pk_cmpf))
}

unsafe fn create(packet: &T_CMPF) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_RNG3 | TA_USERBUF;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.mpfatr, valid)?;
    check::par(packet.mpfcnt > 0)?;
    check::par(packet.blfsz > 0)?;
    let user_buffer = packet.mpfatr & TA_USERBUF != 0;
    if !cfg!(use_imalloc) {
        check::par(user_buffer)?;
    }
    check::dispatch()?;
    // A free block holds a link
    let unit = core::mem::size_of::<Block>() as UW;
    let blfsz = ((packet.blfsz as UW).wrapping_add(unit - 1) & !(unit - 1)) as W;
    let mpfsz = blfsz.wrapping_mul(packet.mpfcnt as W);

    let mempool: *mut u8 = if user_buffer || !cfg!(use_imalloc) {
        if blfsz as SZ != packet.blfsz {
            return Err(E_PAR);
        }
        packet.bufptr.cast()
    } else {
        #[cfg(use_imalloc)]
        {
            let memory = crate::memory::knl_Imalloc(mpfsz as SZ);
            if memory.is_null() {
                return Err(trs_types::E_NOMEM);
            }
            memory.cast()
        }
        #[cfg(not(use_imalloc))]
        {
            ptr::null_mut()
        }
    };

    let allocated = interrupts_disabled(|| {
        let allocated = POOLS.allocate();
        if let Some((cb, _)) = allocated {
            // Not to be found until it is set up
            (*cb).mpfid = 0;
        }
        allocated
    });
    let Some((cb, mpfid)) = allocated else {
        #[cfg(use_imalloc)]
        if !user_buffer {
            crate::memory::knl_Ifree(mempool.cast());
        }
        return Err(E_LIMIT);
    };

    knl_LockOBJ(&raw mut (*cb).lock);
    (*cb).exinf = packet.exinf;
    (*cb).mpfatr = packet.mpfatr;
    (*cb).mpfcnt = packet.mpfcnt as W;
    (*cb).frbcnt = packet.mpfcnt as W;
    (*cb).blfsz = blfsz;
    (*cb).mpfsz = mpfsz;
    (*cb).unused = mempool;
    (*cb).mempool = mempool;
    (*cb).freelist = ptr::null_mut();
    #[cfg(use_object_name)]
    if packet.mpfatr & trs_types::TA_DSNAME != 0 {
        crate::tstdlib::knl_strncpy(
            (&raw mut (*cb).name).cast(),
            (&raw const packet.dsname).cast(),
            trs_types::OBJECT_NAME_LENGTH,
        );
    }
    (*cb).mpfid = mpfid;
    knl_UnlockOBJ(&raw mut (*cb).lock);
    Ok(mpfid)
}

#[cfg(use_func_tk_del_mpf)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_mpf(mpfid: ID) -> ER {
    check::code(delete(mpfid))
}

#[cfg(use_func_tk_del_mpf)]
unsafe fn delete(mpfid: ID) -> Result<ER, ER> {
    check::id(mpfid, CNF_MAX_MPFID)?;
    check::dispatch()?;
    let (_mempool, _attributes) = locked(mpfid, |cb| {
        let pool = ((*cb).mempool, (*cb).mpfatr);
        interrupts_disabled(|| POOLS.delete(cb));
        Ok(pool)
    })?;

    #[cfg(use_imalloc)]
    if !_mempool.is_null() && _attributes & TA_USERBUF == 0 {
        crate::memory::knl_Ifree(_mempool.cast());
    }
    Ok(E_OK)
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, _oldpri: INT) {
    knl_gcb_change_priority(POOLS.get((*tcb).wid).cast(), tcb);
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_MPF,
    chg_pri_hook: None,
    rel_wai_hook: None,
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_MPF,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: None,
};

#[no_mangle]
pub unsafe extern "C" fn tk_get_mpf(mpfid: ID, p_blf: *mut *mut c_void, tmout: TMO) -> ER {
    check::code(get(mpfid, p_blf, tmout))
}

unsafe fn get(mpfid: ID, p_blf: *mut *mut c_void, tmout: TMO) -> Result<ER, ER> {
    check::id(mpfid, CNF_MAX_MPFID)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    let cb = POOLS.get(mpfid);
    knl_LockOBJ(&raw mut (*cb).lock);
    if (*cb).mpfid == 0 {
        knl_UnlockOBJ(&raw mut (*cb).lock);
        return Err(trs_types::E_NOEXS);
    }

    if (*cb).frbcnt > 0 {
        let free = (*cb).freelist;
        if !free.is_null() {
            (*cb).freelist = (*free).next;
            *p_blf = free.cast();
        } else {
            *p_blf = (*cb).unused.cast();
            (*cb).unused = (*cb).unused.offset((*cb).blfsz as isize);
        }
        (*cb).frbcnt -= 1;
        knl_UnlockOBJ(&raw mut (*cb).lock);
    } else {
        // Start waiting before anyone else can use the pool
        critical_section(|| {
            let tcb = *knl_ctxtsk.get();
            (*tcb).wspec = if (*cb).mpfatr & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.mpf = WINFO_MPF { p_blf };
            knl_gcb_make_wait(cb.cast(), tmout);
            knl_UnlockOBJ(&raw mut (*cb).lock);
        });
    }
    Ok(ptr::read_volatile(wercd))
}

#[no_mangle]
pub unsafe extern "C" fn tk_rel_mpf(mpfid: ID, blf: *mut c_void) -> ER {
    check::code(release(mpfid, blf))
}

unsafe fn release(mpfid: ID, block: *mut c_void) -> Result<ER, ER> {
    check::id(mpfid, CNF_MAX_MPFID)?;
    check::dispatch()?;
    locked(mpfid, |cb| {
        // It must be the start of one of the pool's blocks
        let offset = (block as usize).wrapping_sub((*cb).mempool as usize);
        check::par(offset < (*cb).mpfsz as usize && offset.is_multiple_of((*cb).blfsz as usize))?;

        let handed_over = interrupts_disabled(|| {
            if queue::is_empty(&raw const (*cb).wait_queue) {
                return false;
            }
            let tcb: *mut TCB = (*cb).wait_queue.next.cast();
            *(*tcb).winfo.mpf.p_blf = block;
            knl_wait_release_ok(tcb);
            true
        });
        if !handed_over {
            let free: *mut Block = block.cast();
            (*free).next = (*cb).freelist;
            (*cb).freelist = free;
            (*cb).frbcnt += 1;
        }
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_ref_mpf)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_mpf(mpfid: ID, pk_rmpf: *mut trs_types::T_RMPF) -> ER {
    check::code(
        check::id(mpfid, CNF_MAX_MPFID)
            .and_then(|()| check::dispatch())
            .and_then(|()| {
                locked(mpfid, |cb| {
                    (*pk_rmpf).wtsk =
                        interrupts_disabled(|| knl_wait_tskid(&raw mut (*cb).wait_queue));
                    (*pk_rmpf).exinf = (*cb).exinf;
                    (*pk_rmpf).frbcnt = (*cb).frbcnt as SZ;
                    Ok(E_OK)
                })
            }),
    )
}

/// A pool's object lock, for the white-box tests.
#[no_mangle]
pub unsafe extern "C" fn knl_mpf_objlock(mpfid: ID) -> *mut OBJLOCK {
    &raw mut (*POOLS.get(mpfid)).lock
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_mpf_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_fix_memorypool_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_MPFID).and_then(|()| {
            interrupts_disabled(|| {
                let cb = POOLS.existing(id)?;
                if (*cb).mpfatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_mpf)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_mpf(list: *mut ID, nent: INT) -> INT {
        interrupts_disabled(|| POOLS.list(list, nent))
    }

    #[cfg(use_func_td_ref_mpf)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_mpf(mpfid: ID, pk_rmpf: *mut trs_types::TD_RMPF) -> ER {
        check::code(check::id(mpfid, CNF_MAX_MPFID).and_then(|()| {
            interrupts_disabled(|| {
                let cb = POOLS.existing(mpfid)?;
                // A null link marks a free lock
                if !(*cb).lock.wtskq.next.is_null() {
                    return Err(trs_types::E_CTX);
                }
                (*pk_rmpf).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rmpf).exinf = (*cb).exinf;
                (*pk_rmpf).frbcnt = (*cb).frbcnt;
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_mpf_que)]
    #[no_mangle]
    unsafe extern "C" fn td_mpf_que(mpfid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mpfid, CNF_MAX_MPFID).and_then(|()| {
            interrupts_disabled(|| {
                let cb = POOLS.existing(mpfid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
