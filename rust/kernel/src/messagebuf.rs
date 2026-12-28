//! Message buffers (was `kernel/tkernel/messagebuf.c`). Messages of any length
//! up to the buffer's maximum are copied through a ring buffer, each behind a
//! header that holds its length. A buffer of size 0 only hands messages from a
//! sender to a receiver.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid
//! for the sizes given.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;
use core::ptr;
use trs_types::{
    ATR, CNF_MAX_MBFID, ER, E_LIMIT, E_OK, E_PAR, E_TMOUT, ID, INT, QUEUE, SZ, TA_TPRI, TA_USERBUF,
    TCB, TMO, TMO_POL, TTW_RMBF, TTW_SMBF, T_CMBF, UW, W, WINFO_RMBF, WINFO_SMBF, WSPEC,
};

use crate::check;
use crate::cpu::critical_section;
use crate::object::{assert_gcb_head, Table};
use crate::queue;
use crate::task::knl_ctxtsk;
use crate::tstdlib::knl_memcpy;
#[cfg(any(use_func_tk_ref_mbf, use_func_td_ref_mbf))]
use crate::wait::knl_wait_tskid;
use crate::wait::{
    knl_gcb_change_priority, knl_gcb_make_wait, knl_gcb_top_of_wait_queue, knl_make_wait,
    knl_wait_release_ok,
};

#[cfg(use_imalloc)]
extern "C" {
    fn knl_Imalloc(size: SZ) -> *mut c_void;
    fn knl_Ifree(ptr: *mut c_void);
}

/// The length in front of each message in the ring.
type Header = INT;
const HEADER_SIZE: W = core::mem::size_of::<Header>() as W;

/// Messages take whole headers' worth of the ring.
fn rounded(size: SZ) -> W {
    let unit = HEADER_SIZE as UW;
    ((size as UW).wrapping_add(unit - 1) & !(unit - 1)) as W
}

/// Message buffer control block. It starts as a `GCB` does.
#[repr(C)]
#[allow(clippy::upper_case_acronyms)] // The C name
struct MBFCB {
    /// The tasks waiting to send
    wait_queue: QUEUE,
    /// 0 while the control block is free
    mbfid: ID,
    exinf: *mut c_void,
    mbfatr: ATR,
    /// The tasks waiting to receive
    recv_queue: QUEUE,
    bufsz: W,
    maxmsz: INT,
    /// Bytes of the ring that are free
    frbufsz: W,
    /// Where the first message starts
    head: W,
    /// Where the next message goes
    tail: W,
    buffer: *mut u8,
    #[cfg(use_object_name)]
    name: [u8; trs_types::OBJECT_NAME_LENGTH as usize],
}

assert_gcb_head!(MBFCB, mbfid, mbfatr);

static BUFFERS: Table<MBFCB, { CNF_MAX_MBFID as usize }> = Table::new();

unsafe fn has_room(cb: *const MBFCB, size: INT) -> bool {
    (HEADER_SIZE as UW).wrapping_add(size as UW) <= (*cb).frbufsz as UW
}

unsafe fn is_empty(cb: *const MBFCB) -> bool {
    (*cb).frbufsz == (*cb).bufsz
}

unsafe fn copy(to: *mut u8, from: *const u8, size: W) {
    knl_memcpy(to.cast(), from.cast(), size as SZ);
}

/// The position `by` bytes on, wrapping at the end of the ring.
unsafe fn advance(cb: *const MBFCB, position: W, by: W) -> W {
    let next = position + by;
    if next >= (*cb).bufsz {
        0
    } else {
        next
    }
}

/// The length of the first message in the ring. There must be one.
unsafe fn first_size(cb: *const MBFCB) -> INT {
    ptr::read_unaligned((*cb).buffer.offset((*cb).head as isize).cast::<Header>())
}

/// Append a message to the ring, which has room for it.
unsafe fn store(cb: *mut MBFCB, msg: *const u8, size: INT) {
    let buffer = (*cb).buffer;
    let mut tail = (*cb).tail;
    (*cb).frbufsz -= HEADER_SIZE + rounded(size as SZ);

    ptr::write_unaligned(buffer.offset(tail as isize).cast::<Header>(), size);
    tail = advance(cb, tail, HEADER_SIZE);

    let (mut msg, mut size) = (msg, size as W);
    let room = (*cb).bufsz - tail;
    if room < size {
        copy(buffer.offset(tail as isize), msg, room);
        msg = msg.offset(room as isize);
        size -= room;
        tail = 0;
    }
    copy(buffer.offset(tail as isize), msg, size);
    (*cb).tail = advance(cb, tail, rounded(size as SZ));
}

/// Remove the first message from the ring and return its length.
unsafe fn take(cb: *mut MBFCB, msg: *mut u8) -> INT {
    let buffer = (*cb).buffer;
    let length = first_size(cb);
    (*cb).frbufsz += HEADER_SIZE + rounded(length as SZ);
    let mut head = advance(cb, (*cb).head, HEADER_SIZE);

    let (mut msg, mut size) = (msg, length as W);
    let room = (*cb).bufsz - head;
    if room < size {
        copy(msg, buffer.offset(head as isize), room);
        msg = msg.offset(room as isize);
        size -= room;
        head = 0;
    }
    copy(msg, buffer.offset(head as isize), size);
    (*cb).head = advance(cb, head, rounded(size as SZ));
    length
}

/// Store the messages of the waiting senders that now fit, in queue order.
unsafe fn wake_senders(cb: *mut MBFCB) {
    while !queue::is_empty(&raw const (*cb).wait_queue) {
        let top: *mut TCB = (*cb).wait_queue.next.cast();
        let WINFO_SMBF { msg, msgsz } = (*top).winfo.smbf;
        if !has_room(cb, msgsz) {
            break;
        }
        store(cb, msg.cast(), msgsz);
        knl_wait_release_ok(top);
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_messagebuffer_initialize() -> ER {
    BUFFERS.initialize()
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_mbf(pk_cmbf: *const T_CMBF) -> ID {
    check::code(create(&*pk_cmbf))
}

unsafe fn create(packet: &T_CMBF) -> Result<ID, ER> {
    let mut valid = TA_TPRI | TA_USERBUF;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.mbfatr, valid)?;
    check::par(packet.bufsz >= 0)?;
    check::par(packet.maxmsz > 0)?;
    let user_buffer = packet.mbfatr & TA_USERBUF != 0;
    if !cfg!(use_imalloc) {
        check::par(user_buffer)?;
    }
    let bufsz = rounded(packet.bufsz);

    let mut buffer: *mut u8 = ptr::null_mut();
    if bufsz > 0 {
        if user_buffer || !cfg!(use_imalloc) {
            if bufsz as SZ != packet.bufsz {
                return Err(E_PAR);
            }
            buffer = packet.bufptr.cast();
        } else {
            #[cfg(use_imalloc)]
            {
                buffer = knl_Imalloc(bufsz as SZ).cast();
                if buffer.is_null() {
                    return Err(trs_types::E_NOMEM);
                }
            }
        }
    }

    let created = critical_section(|| {
        let (cb, mbfid) = BUFFERS.allocate().ok_or(E_LIMIT)?;
        (*cb).exinf = packet.exinf;
        (*cb).mbfatr = packet.mbfatr;
        queue::init(&raw mut (*cb).recv_queue);
        (*cb).buffer = buffer;
        (*cb).bufsz = bufsz;
        (*cb).frbufsz = bufsz;
        (*cb).maxmsz = packet.maxmsz;
        (*cb).head = 0;
        (*cb).tail = 0;
        #[cfg(use_object_name)]
        if packet.mbfatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*cb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        Ok::<ID, ER>(mbfid)
    });

    #[cfg(use_imalloc)]
    if created.is_err() && !buffer.is_null() && !user_buffer {
        knl_Ifree(buffer.cast());
    }
    created
}

#[cfg(use_func_tk_del_mbf)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_mbf(mbfid: ID) -> ER {
    check::code(delete(mbfid))
}

#[cfg(use_func_tk_del_mbf)]
unsafe fn delete(mbfid: ID) -> Result<ER, ER> {
    check::id(mbfid, CNF_MAX_MBFID)?;
    // The buffer to free, if the kernel allocated it. Read before the control
    // block can be used again.
    let _allocated = critical_section(|| {
        let cb = BUFFERS.existing(mbfid)?;
        let allocated = if (*cb).mbfatr & TA_USERBUF == 0 {
            (*cb).buffer
        } else {
            ptr::null_mut()
        };
        crate::wait::knl_wait_delete(&raw mut (*cb).recv_queue);
        BUFFERS.delete(cb);
        Ok::<*mut u8, ER>(allocated)
    })?;

    #[cfg(use_imalloc)]
    if !_allocated.is_null() {
        knl_Ifree(_allocated.cast());
    }
    Ok(E_OK)
}

/// A waiting sender left the queue or moved in it, so another may now be at the
/// head with a message that fits.
unsafe extern "C" fn sender_released(tcb: *mut TCB) {
    wake_senders(BUFFERS.get((*tcb).wid));
}

unsafe extern "C" fn sender_priority_changed(tcb: *mut TCB, _oldpri: INT) {
    let cb = BUFFERS.get((*tcb).wid);
    knl_gcb_change_priority(cb.cast(), tcb);
    wake_senders(cb);
}

static SEND_FIFO: WSPEC = WSPEC {
    tskwait: TTW_SMBF,
    chg_pri_hook: None,
    rel_wai_hook: Some(sender_released),
};
static SEND_BY_PRIORITY: WSPEC = WSPEC {
    tskwait: TTW_SMBF,
    chg_pri_hook: Some(sender_priority_changed),
    rel_wai_hook: Some(sender_released),
};
static RECEIVE: WSPEC = WSPEC {
    tskwait: TTW_RMBF,
    chg_pri_hook: None,
    rel_wai_hook: None,
};

#[no_mangle]
pub unsafe extern "C" fn tk_snd_mbf(mbfid: ID, msg: *const c_void, msgsz: INT, tmout: TMO) -> ER {
    check::code(send(mbfid, msg, msgsz, tmout))
}

unsafe fn send(mbfid: ID, msg: *const c_void, msgsz: INT, tmout: TMO) -> Result<ER, ER> {
    check::id(mbfid, CNF_MAX_MBFID)?;
    check::par(msgsz > 0)?;
    check::timeout(tmout)?;
    // A handler may send without waiting
    if tmout != TMO_POL {
        check::dispatch()?;
    }

    // Whoever ends the wait writes the result here, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    critical_section(|| {
        let cb = BUFFERS.existing(mbfid)?;
        check::par(msgsz <= (*cb).maxmsz)?;

        if !queue::is_empty(&raw const (*cb).recv_queue) {
            // Hand it to the first waiting receiver
            let tcb: *mut TCB = (*cb).recv_queue.next.cast();
            let WINFO_RMBF { msg: to, p_msgsz } = (*tcb).winfo.rmbf;
            knl_memcpy(to, msg, msgsz as SZ);
            *p_msgsz = msgsz;
            knl_wait_release_ok(tcb);
            return Ok(());
        }

        let tcb = *knl_ctxtsk.get();
        // A handler does not queue behind the waiting tasks
        let first =
            crate::cpu::task_independent() || knl_gcb_top_of_wait_queue(cb.cast(), tcb) == tcb;
        if first && has_room(cb, msgsz) {
            store(cb, msg.cast(), msgsz);
        } else {
            if tmout == TMO_POL {
                return Err(E_TMOUT);
            }
            (*tcb).wspec = if (*cb).mbfatr & TA_TPRI != 0 {
                &SEND_BY_PRIORITY
            } else {
                &SEND_FIFO
            };
            (*tcb).wercd = wercd;
            (*tcb).winfo.smbf = WINFO_SMBF { msg, msgsz };
            knl_gcb_make_wait(cb.cast(), tmout);
        }
        Ok::<(), ER>(())
    })?;
    Ok(ptr::read_volatile(wercd))
}

#[no_mangle]
pub unsafe extern "C" fn tk_rcv_mbf(mbfid: ID, msg: *mut c_void, tmout: TMO) -> INT {
    check::code(receive(mbfid, msg, tmout))
}

/// Returns the length of the message.
unsafe fn receive(mbfid: ID, msg: *mut c_void, tmout: TMO) -> Result<INT, ER> {
    check::id(mbfid, CNF_MAX_MBFID)?;
    check::timeout(tmout)?;
    check::dispatch()?;

    // Whoever ends the wait writes these, through the TCB
    let mut waited: ER = E_OK;
    let wercd = &raw mut waited;
    let mut size: INT = 0;
    let rcvsz = &raw mut size;
    critical_section(|| {
        let cb = BUFFERS.existing(mbfid)?;
        if !is_empty(cb) {
            *rcvsz = take(cb, msg.cast());
            wake_senders(cb);
        } else if !queue::is_empty(&raw const (*cb).wait_queue) {
            // Nothing is stored, so take it straight from the first sender
            let tcb: *mut TCB = (*cb).wait_queue.next.cast();
            let WINFO_SMBF { msg: from, msgsz } = (*tcb).winfo.smbf;
            *rcvsz = msgsz;
            knl_memcpy(msg, from, msgsz as SZ);
            knl_wait_release_ok(tcb);
            wake_senders(cb);
        } else {
            *wercd = E_TMOUT;
            if tmout != TMO_POL {
                let tcb = *knl_ctxtsk.get();
                (*tcb).wspec = &RECEIVE;
                (*tcb).wid = mbfid;
                (*tcb).wercd = wercd;
                (*tcb).winfo.rmbf = WINFO_RMBF {
                    msg,
                    p_msgsz: rcvsz,
                };
                knl_make_wait(tmout, (*cb).mbfatr);
                queue::insert(&raw mut (*tcb).tskque, &raw mut (*cb).recv_queue);
            }
        }
        Ok::<(), ER>(())
    })?;
    let ercd = ptr::read_volatile(wercd);
    if ercd < E_OK {
        Err(ercd)
    } else {
        Ok(ptr::read_volatile(rcvsz))
    }
}

/// The length of the next message to be received, or 0.
#[cfg(any(use_func_tk_ref_mbf, use_func_td_ref_mbf))]
unsafe fn next_size(cb: *const MBFCB) -> INT {
    if !is_empty(cb) {
        first_size(cb)
    } else if !queue::is_empty(&raw const (*cb).wait_queue) {
        (*(*cb).wait_queue.next.cast::<TCB>()).winfo.smbf.msgsz
    } else {
        0
    }
}

#[cfg(use_func_tk_ref_mbf)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_mbf(mbfid: ID, pk_rmbf: *mut trs_types::T_RMBF) -> ER {
    check::code(check::id(mbfid, CNF_MAX_MBFID).and_then(|()| {
        critical_section(|| {
            let cb = BUFFERS.existing(mbfid)?;
            (*pk_rmbf).exinf = (*cb).exinf;
            (*pk_rmbf).wtsk = knl_wait_tskid(&raw mut (*cb).recv_queue);
            (*pk_rmbf).stsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
            (*pk_rmbf).msgsz = next_size(cb);
            (*pk_rmbf).frbufsz = (*cb).frbufsz as _;
            (*pk_rmbf).maxmsz = (*cb).maxmsz;
            Ok(E_OK)
        })
    }))
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;
    #[cfg(any(use_func_td_smbf_que, use_func_td_rmbf_que))]
    use crate::object::list_waiters;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_messagebuffer_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::id(id, CNF_MAX_MBFID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = BUFFERS.existing(id)?;
                if (*cb).mbfatr & trs_types::TA_DSNAME == 0 {
                    return Err(trs_types::E_OBJ);
                }
                *name = (&raw mut (*cb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_lst_mbf)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_mbf(list: *mut ID, nent: INT) -> INT {
        crate::cpu::interrupts_disabled(|| BUFFERS.list(list, nent))
    }

    #[cfg(use_func_td_ref_mbf)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_mbf(mbfid: ID, pk_rmbf: *mut trs_types::TD_RMBF) -> ER {
        check::code(check::id(mbfid, CNF_MAX_MBFID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = BUFFERS.existing(mbfid)?;
                (*pk_rmbf).exinf = (*cb).exinf;
                (*pk_rmbf).wtsk = knl_wait_tskid(&raw mut (*cb).recv_queue);
                (*pk_rmbf).stsk = knl_wait_tskid(&raw mut (*cb).wait_queue);
                (*pk_rmbf).msgsz = next_size(cb);
                (*pk_rmbf).frbufsz = (*cb).frbufsz;
                (*pk_rmbf).maxmsz = (*cb).maxmsz;
                Ok(E_OK)
            })
        }))
    }

    #[cfg(use_func_td_smbf_que)]
    #[no_mangle]
    unsafe extern "C" fn td_smbf_que(mbfid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mbfid, CNF_MAX_MBFID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = BUFFERS.existing(mbfid)?;
                Ok(list_waiters(&raw mut (*cb).wait_queue, list, nent))
            })
        }))
    }

    #[cfg(use_func_td_rmbf_que)]
    #[no_mangle]
    unsafe extern "C" fn td_rmbf_que(mbfid: ID, list: *mut ID, nent: INT) -> INT {
        check::code(check::id(mbfid, CNF_MAX_MBFID).and_then(|()| {
            crate::cpu::interrupts_disabled(|| {
                let cb = BUFFERS.existing(mbfid)?;
                Ok(list_waiters(&raw mut (*cb).recv_queue, list, nent))
            })
        }))
    }
}
