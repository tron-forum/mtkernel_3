//! Variable-size memory pools (was `kernel/tkernel/mempool.c`).
//!
//! A pool is an arena like the kernel's own (see `memory`), except that the
//! headers of its first area and of the end of the list are in the control
//! block. So a pool's memory starts with data, not with a header.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.
//! A pool's memory belongs to the pool until it is deleted.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr;
use trs_types::{
    ATR, CNF_MAX_MPLID, ER, E_LIMIT, E_OK, E_PAR, ID, INT, QUEUE, SZ, TA_RNG3, TA_TPRI, TA_USERBUF,
    TCB, TMO, TTW_MPL, T_CMPL, W, WINFO_MPL, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::memory::{self, Arena};
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::knl_ctxtsk;
#[cfg(any(use_func_tk_ref_mpl, use_func_td_ref_mpl))]
use crate::wait::knl_wait_tskid;
use crate::wait::{
    knl_gcb_change_priority, knl_gcb_make_wait, knl_gcb_top_of_wait_queue, knl_wait_release_ok,
};

/// Memory pool control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct MPLCB {
    wait_queue: QUEUE,
    /// 0 while the control block is free
    mplid: ID,
    exinf: *mut c_void,
    mplatr: ATR,
    arena: Arena,
    /// The header that ends the list of areas
    end: QUEUE,
    mempool: *mut u8,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(MPLCB, mplid, mplatr);

static POOLS: Table<MPLCB, { CNF_MAX_MPLID as usize }> = Table::new();

/// The header of the first area.
unsafe fn first_area(cb: *mut MPLCB) -> *mut QUEUE {
    &raw mut (*cb).arena.areas
}

/// Where an area's memory starts.
unsafe fn data(cb: *mut MPLCB, area: *mut QUEUE) -> *mut QUEUE {
    if area == first_area(cb) {
        (*cb).mempool.cast()
    } else {
        area.add(1)
    }
}

/// Mark an area free and list it.
unsafe fn free_area(cb: *mut MPLCB, area: *mut QUEUE) {
    let last = (*area).next == &raw mut (*cb).end;
    if area != first_area(cb) && !last {
        memory::free_area(&raw mut (*cb).arena, area);
        return;
    }
    let start = data(cb, area);
    let end = if last {
        (*cb).mempool.offset((*cb).arena.size as isize).cast()
    } else {
        (*area).next
    };
    memory::clear_in_use(area);
    memory::list_free(&raw mut (*cb).arena, start, memory::distance(start, end));
}

/// The size of the largest free area.
unsafe fn largest_free(cb: *mut MPLCB) -> W {
    if queue::is_empty(&raw const (*cb).arena.free) {
        0
    } else {
        memory::free_size((*cb).arena.free.prev)
    }
}

/// Allocate `size` bytes, or return null.
unsafe fn get_block(cb: *mut MPLCB, size: W) -> *mut c_void {
    let entry = memory::search(&raw mut (*cb).arena, size);
    if entry == &raw mut (*cb).arena.free {
        return ptr::null_mut();
    }
    memory::unlist_free(entry);
    let area = if entry.cast::<u8>() == (*cb).mempool {
        first_area(cb)
    } else {
        entry.sub(1)
    };
    if memory::free_size(entry) - size >= memory::MIN_SPLIT {
        let rest = entry.cast::<u8>().add(size as usize).cast::<QUEUE>();
        memory::insert_area(area, rest);
        free_area(cb, rest);
    }
    memory::set_in_use(area);
    entry.cast()
}

/// Free a block and merge it with its free neighbours.
unsafe fn release_block(cb: *mut MPLCB, block: *mut c_void) -> Result<(), ER> {
    let mut area = if block.cast::<u8>() == (*cb).mempool {
        first_area(cb)
    } else {
        block.cast::<QUEUE>().sub(1)
    };
    check::par(memory::in_use(area))?;
    memory::clear_in_use(area);

    if !memory::in_use((*area).next) {
        memory::unlist_free((*area).next.add(1));
        memory::remove_area((*area).next);
    }
    if !memory::in_use((*area).prev) {
        area = (*area).prev;
        memory::unlist_free(data(cb, area));
        memory::remove_area((*area).next);
    }
    free_area(cb, area);
    Ok(())
}

/// Give blocks to the waiting tasks, in queue order, while they fit.
unsafe fn wake(cb: *mut MPLCB) {
    while !queue::is_empty(&raw const (*cb).wait_queue) {
        let top: *mut TCB = (*cb).wait_queue.next.cast();
        let WINFO_MPL { blksz, p_blk } = (*top).winfo.mpl;
        if blksz > largest_free(cb) {
            break;
        }
        *p_blk = get_block(cb, blksz);
        knl_wait_release_ok(top);
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_memorypool_initialize() -> ER {
    POOLS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_mpl(pk_cmpl: *const T_CMPL) -> ID {
    check::code(create(&*pk_cmpl))
}

unsafe fn create(packet: &T_CMPL) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_RNG3 | TA_USERBUF;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.mplatr, valid)?;
    check::par(packet.mplsz > 0 && packet.mplsz as W <= memory::MAX_ALLOCATE)?;
    let user_buffer = packet.mplatr & TA_USERBUF != 0;
    if !cfg!(use_imalloc) {
        check::par(user_buffer)?;
    }
    check::dispatch()?;
    let mplsz = memory::round_size(packet.mplsz as W);

    let mempool: *mut u8 = if user_buffer || !cfg!(use_imalloc) {
        if mplsz as SZ != packet.mplsz {
            return Err(E_PAR);
        }
        packet.bufptr.cast()
    } else {
        #[cfg(use_imalloc)]
        {
            let memory = memory::knl_Imalloc(mplsz as SZ);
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

    let created = critical_section(|| {
        let (cb, mplid) = POOLS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).mplatr = packet.mplatr;
        (*cb).arena.size = mplsz;
        #[cfg(use_object_name)]
        if packet.mplatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        (*cb).mempool = mempool;

        // One free area
        queue::init(first_area(cb));
        queue::init(&raw mut (*cb).arena.free);
        memory::insert_area(first_area(cb), &raw mut (*cb).end);
        memory::set_in_use(&raw mut (*cb).end);
        free_area(cb, first_area(cb));
        Ok::<ID, ER>(mplid)
    });

    #[cfg(use_imalloc)]
    if created.is_err() && !user_buffer {
        memory::knl_Ifree(mempool.cast());
    }
    created
}

#[cfg(use_func_tk_del_mpl)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_mpl(mplid: ID) -> ER {
    check::code(delete(mplid))
}

#[cfg(use_func_tk_del_mpl)]
unsafe fn delete(mplid: ID) -> Result<ER, ER> {
    check::id(mplid, CNF_MAX_MPLID)?;
    check::dispatch()?;
    let (_mempool, _attributes) = critical_section(|| {
        let cb = POOLS.existing(mplid)?;
        let pool = ((*cb).mempool, (*cb).mplatr);
        POOLS.delete(cb);
        Ok::<_, ER>(pool)
    })?;

    #[cfg(use_imalloc)]
    if _attributes & TA_USERBUF == 0 {
        memory::knl_Ifree(_mempool.cast());
    }
    Ok(E_OK)
}

/// A waiter left the queue or moved in it, so the one now at the head may fit.
unsafe extern "C" fn wait_released(tcb: *mut TCB) {
    wake(POOLS.get((*tcb).wid));
}

unsafe extern "C" fn priority_changed(tcb: *mut TCB, _oldpri: INT) {
    let cb = POOLS.get((*tcb).wid);
    knl_gcb_change_priority(cb.cast(), tcb);
    wake(cb);
}

static WAIT_FIFO: WSPEC = WSPEC {
    tskwait: TTW_MPL,
    chg_pri_hook: None,
    rel_wai_hook: Some(wait_released),
};
static WAIT_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_MPL,
    chg_pri_hook: Some(priority_changed),
    rel_wai_hook: Some(wait_released),
};

#[no_mangle]
pub unsafe extern "C" fn tk_get_mpl(
    mplid: ID,
    blksz: SZ,
    p_blk: *mut *mut c_void,
    tmout: TMO,
) -> ER {
    check::code(get(mplid, blksz, p_blk, tmout))
}

unsafe fn get(mplid: ID, blksz: SZ, p_blk: *mut *mut c_void, tmout: TMO) -> Result<ER, ER> {
    check::id(mplid, CNF_MAX_MPLID)?;
    check::par(blksz > 0 && blksz as W <= memory::MAX_ALLOCATE)?;
    check::timeout(tmout)?;
    check::dispatch()?;
    let size = memory::round_size(blksz as W);

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let cb = POOLS.existing(mplid)?;
        check::par(size <= (*cb).arena.size)?;

        let tcb = *knl_ctxtsk.get();
        // Only if no task would be ahead of the caller in the queue
        let block = if knl_gcb_top_of_wait_queue(cb.cast(), tcb) == tcb {
            get_block(cb, size)
        } else {
            ptr::null_mut()
        };
        if !block.is_null() {
            *p_blk = block;
        } else {
            (*tcb).wspec = if (*cb).mplatr & TA_TPRI != 0 {
                &WAIT_BY_PRIORITY
            } else {
                &WAIT_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.mpl = WINFO_MPL { blksz: size, p_blk };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok::<(), ER>(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[no_mangle]
pub unsafe extern "C" fn tk_rel_mpl(mplid: ID, blk: *mut c_void) -> ER {
    check::code(release(mplid, blk))
}

unsafe fn release(mplid: ID, block: *mut c_void) -> Result<ER, ER> {
    check::id(mplid, CNF_MAX_MPLID)?;
    check::dispatch()?;
    critical_section(|| {
        let cb = POOLS.existing(mplid)?;
        let start = (*cb).mempool as usize;
        check::par((start..=start + (*cb).arena.size as usize).contains(&(block as usize)))?;
        release_block(cb, block)?;
        wake(cb);
        Ok(E_OK)
    })
}

/// The total free size and the largest free area.
#[cfg(any(use_func_tk_ref_mpl, use_func_td_ref_mpl))]
unsafe fn free_sizes(cb: *mut MPLCB) -> (W, W) {
    let head = &raw mut (*cb).arena.free;
    let mut total = 0;
    let mut entry = (*head).next;
    while entry != head {
        let size = memory::free_size(entry);
        total += size;
        // The others of this size
        let mut slot = (*entry.add(1)).next;
        while !slot.is_null() {
            total += size;
            slot = (*slot).next;
        }
        entry = (*entry).next;
    }
    (total, largest_free(cb))
}

#[cfg(use_func_tk_ref_mpl)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_mpl(mplid: ID, pk_rmpl: *mut trs_types::T_RMPL) -> ER {
    check::code(
        check::id(mplid, CNF_MAX_MPLID)
            .and_then(|()| check::dispatch())
            .and_then(|()| {
                critical_section(|| {
                    let cb = POOLS.existing(mplid)?;
                    (*pk_rmpl).exinf = (*cb).exinf;
                    (*pk_rmpl).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                    let (total, largest) = free_sizes(cb);
                    (*pk_rmpl).frsz = total as SZ;
                    (*pk_rmpl).maxsz = largest as SZ;
                    Ok(E_OK)
                })
            }),
    )
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(use_func_td_mpl_que)]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_memorypool_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_MPLID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = POOLS.existing(id)?;
                if (*cb).mplatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_mpl)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_mpl(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| POOLS.list(list, nent))
    }

    #[cfg(use_func_td_ref_mpl)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_mpl(mplid: ID, pk_rmpl: *mut trs_types::TD_RMPL) -> ER {
        check::code(check::id(mplid, CNF_MAX_MPLID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = POOLS.existing(mplid)?;
                (*pk_rmpl).exinf = (*cb).exinf;
                (*pk_rmpl).wtsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                let (total, largest) = free_sizes(cb);
                (*pk_rmpl).frsz = total;
                (*pk_rmpl).maxsz = largest;
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_mpl_que)]
    #[no_mangle]
    unsafe extern "C" fn td_mpl_que(mplid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mplid, CNF_MAX_MPLID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = POOLS.existing(mplid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }
}
