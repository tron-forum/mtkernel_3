//! Device input and output (was `kernel/tkernel/deviceio.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid,
//! and a device's functions are those its driver gave to `tk_def_dev`.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]
// The C names, which the remaining C code uses
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use core::mem::{offset_of, MaybeUninit};
use core::ptr;
use trs_types::{
    CNF_MAX_OPNDEV, CNF_MAX_REQDEV, ER, E_BUSY, E_ID, E_LIMIT, E_NOEXS, E_OACV, E_OBJ, E_OK, E_PAR,
    E_QOVR, E_SYS, FP, ID, INT, QUEUE, SZ, TA_FIRST, TA_TFIFO, TDA_OPENREQ, TDC_READ, TDC_WRITE,
    TDK_DISK, TDV_RESUME, TDV_SUSPEND, TD_CHECK, TD_DEVTYPE, TD_DISSUS, TD_EJECT, TD_ENASUS,
    TD_EXCL, TD_FORCE, TD_READ, TD_REXCL, TD_SUSPEND, TD_UPDATE, TD_WEXCL, TD_WRITE, TMO, TMO_FEVR,
    T_CSEM, T_DDEV, T_DEVREQ, UINT, W,
};

use crate::check;
use crate::cpu::KernelCell;
use crate::device::{
    device_id, in_driver, locked, physical_name, registered, registration_locked, search, DevCB,
    MISSING,
};
use crate::queue;

const MAX_OPNDEV: usize = CNF_MAX_OPNDEV as usize;
const MAX_REQDEV: usize = CNF_MAX_REQDEV as usize;

extern "C" {
    fn tk_cre_sem(packet: *const T_CSEM) -> ID;
    fn tk_del_sem(semid: ID) -> ER;
    fn tk_sig_sem(semid: ID, cnt: INT) -> ER;
    fn tk_wai_sem(semid: ID, cnt: INT, tmout: TMO) -> ER;
    fn tk_get_tid() -> ID;
}

// The driver's functions (`OPNFN` and the rest in `sysmgr.h`)
type OpenFn = unsafe extern "C" fn(ID, UINT, *mut c_void) -> ER;
type CloseFn = unsafe extern "C" fn(ID, UINT, *mut c_void) -> ER;
type ExecFn = unsafe extern "C" fn(*mut T_DEVREQ, TMO, *mut c_void) -> ER;
type WaitFn = unsafe extern "C" fn(*mut T_DEVREQ, INT, TMO, *mut c_void) -> INT;
type AbortFn = unsafe extern "C" fn(ID, *mut T_DEVREQ, INT, *mut c_void) -> ER;
type EventFn = unsafe extern "C" fn(INT, *mut c_void, *mut c_void) -> INT;

/// Give a function of `T_DDEV` its real type, which must be `F`.
unsafe fn typed<F: Copy>(function: FP) -> Option<F> {
    const { assert!(size_of::<F>() == size_of::<unsafe extern "C" fn()>()) };
    function.map(|f| core::mem::transmute_copy(&f))
}

pub(crate) unsafe fn call_event(ddev: &T_DDEV, evttyp: INT, evtinf: *mut c_void) -> INT {
    match typed::<EventFn>(ddev.eventfn) {
        Some(eventfn) => in_driver(|| eventfn(evttyp, evtinf, ddev.exinf)),
        None => MISSING,
    }
}

unsafe fn call_wait(ddev: &T_DDEV, devreq: *mut T_DEVREQ, nreq: INT, tmout: TMO) -> INT {
    match typed::<WaitFn>(ddev.waitfn) {
        Some(waitfn) => in_driver(|| waitfn(devreq, nreq, tmout, ddev.exinf)),
        None => MISSING,
    }
}

unsafe fn call_abort(ddev: &T_DDEV, tskid: ID, devreq: *mut T_DEVREQ, nreq: INT) {
    if let Some(abortfn) = typed::<AbortFn>(ddev.abortfn) {
        in_driver(|| abortfn(tskid, devreq, nreq, ddev.exinf));
    }
}

/// Open device control block. The device descriptor is its number.
#[repr(C)]
struct OpnCB {
    /// In the device's queue of opens, or the free queue
    q: QUEUE,
    /// In the queue of the resource control block
    resq: QUEUE,
    /// 0 unless the descriptor may be used
    resid: ID,
    devcb: *mut DevCB,
    unitno: INT,
    omode: UINT,
    requestq: QUEUE,
    /// How many tasks wait for a single request
    waitone: u16,
    /// The requests being waited for all at once
    waireqlst: *mut T_DEVREQ,
    nwaireq: INT,
    /// The task closing the device, while it aborts the requests
    abort_tskid: ID,
    abort_cnt: INT,
    abort_semid: ID,
}

/// Request control block.
#[repr(C)]
struct ReqCB {
    q: QUEUE,
    /// Null while free
    opncb: *mut OpnCB,
    /// The task executing or waiting for the request, or 0
    tskid: ID,
    req: T_DEVREQ,
}

/// What the device manager keeps for the owner of the open devices. There is
/// one, for the whole system.
#[repr(C)]
pub struct ResCB {
    openq: QUEUE,
    dissus: INT,
}

static OPENS: KernelCell<MaybeUninit<[OpnCB; MAX_OPNDEV]>> = KernelCell::new(MaybeUninit::zeroed());
static FREE_OPENS: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());
static REQUESTS: KernelCell<MaybeUninit<[ReqCB; MAX_REQDEV]>> =
    KernelCell::new(MaybeUninit::zeroed());
static FREE_REQUESTS: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());

#[no_mangle]
pub static knl_resource_control_block: KernelCell<MaybeUninit<ResCB>> =
    KernelCell::new(MaybeUninit::zeroed());

/// How many times suspending is disabled.
#[no_mangle]
pub static knl_DisSusCnt: KernelCell<INT> = KernelCell::new(0);

fn opens() -> *mut OpnCB {
    OPENS.get().cast()
}

fn requests() -> *mut ReqCB {
    REQUESTS.get().cast()
}

fn resources() -> *mut ResCB {
    knl_resource_control_block.get().cast()
}

unsafe fn descriptor(opncb: *mut OpnCB) -> ID {
    opncb.offset_from(opens()) as ID + 1
}

unsafe fn request_id(reqcb: *mut ReqCB) -> ID {
    reqcb.offset_from(requests()) as ID + 1
}

unsafe fn request_of(devreq: *mut T_DEVREQ) -> *mut ReqCB {
    devreq.byte_sub(offset_of!(ReqCB, req)).cast()
}

pub(crate) unsafe fn initialize() {
    queue::init(FREE_OPENS.get().cast());
    for i in 0..MAX_OPNDEV {
        let opncb = opens().add(i);
        (*opncb).resid = 0;
        queue::insert(&raw mut (*opncb).q, FREE_OPENS.get().cast());
    }
    queue::init(FREE_REQUESTS.get().cast());
    for i in 0..MAX_REQDEV {
        let reqcb = requests().add(i);
        (*reqcb).opncb = ptr::null_mut();
        queue::insert(&raw mut (*reqcb).q, FREE_REQUESTS.get().cast());
    }
}

/// The resource control block, set up if the manager has not started.
#[no_mangle]
pub unsafe extern "C" fn knl_GetResCB() -> *mut ResCB {
    locked(|| {
        if (*resources()).openq.next.is_null() {
            queue::init(&raw mut (*resources()).openq);
        }
    });
    resources()
}

/// The open device of a descriptor that allows `mode` (0 for any). The tables
/// must be locked.
unsafe fn check_descriptor(dd: ID, mode: UINT) -> Result<*mut OpnCB, ER> {
    if !(1..=CNF_MAX_OPNDEV).contains(&dd) {
        return Err(E_ID);
    }
    let opncb = opens().add(dd as usize - 1);
    if (*opncb).resid == 0 {
        return Err(E_ID);
    }
    if mode != 0 && (*opncb).omode & mode == 0 {
        return Err(E_OACV);
    }
    Ok(opncb)
}

/// The device and unit that a descriptor has open.
pub(crate) unsafe fn opened_unit(dd: ID) -> Result<(*mut DevCB, INT), ER> {
    check_descriptor(dd, 0).map(|opncb| ((*opncb).devcb, (*opncb).unitno))
}

/// Take an open device out of use. `free` returns it to the free queue.
unsafe fn delete_open(opncb: *mut OpnCB, free: bool) {
    queue::remove(&raw mut (*opncb).q);
    queue::remove(&raw mut (*opncb).resq);
    if free {
        queue::insert(&raw mut (*opncb).q, FREE_OPENS.get().cast());
    }
    (*opncb).resid = 0;
}

unsafe fn delete_request(reqcb: *mut ReqCB) {
    queue::remove(&raw mut (*reqcb).q);
    queue::insert(&raw mut (*reqcb).q, FREE_REQUESTS.get().cast());
    (*reqcb).opncb = ptr::null_mut();
}

unsafe fn is_open(devcb: *mut DevCB, unitno: INT) -> bool {
    let head = &raw mut (*devcb).openq;
    let mut q = (*head).next;
    while q != head {
        if (*q.cast::<OpnCB>()).unitno == unitno {
            return true;
        }
        q = (*q).next;
    }
    false
}

/// Refuse an open that conflicts with the sharing modes of the others.
unsafe fn check_open_mode(devcb: *mut DevCB, unitno: INT, omode: UINT) -> Result<(), ER> {
    if omode & TD_UPDATE == 0 {
        return Err(E_PAR);
    }

    // What the other opens of this unit do, and what they keep others from
    let (mut read, mut write, mut no_read, mut no_write) = (false, false, false, false);
    let head = &raw mut (*devcb).openq;
    let mut q = (*head).next;
    while q != head {
        let other: *mut OpnCB = q.cast();
        // Unit 0 is the whole device, so it overlaps every unit
        if unitno == 0 || (*other).unitno == 0 || (*other).unitno == unitno {
            let mode = (*other).omode;
            read |= mode & TD_READ != 0;
            write |= mode & TD_WRITE != 0;
            no_read |= mode & (TD_EXCL | TD_REXCL) != 0;
            no_write |= mode & (TD_EXCL | TD_WEXCL) != 0;
        }
        q = (*q).next;
    }

    if (omode & (TD_EXCL | TD_REXCL) != 0 && read)
        || (omode & (TD_EXCL | TD_WEXCL) != 0 && write)
        || (omode & TD_READ != 0 && no_read)
        || (omode & TD_WRITE != 0 && no_write)
    {
        return Err(E_BUSY);
    }
    Ok(())
}

#[no_mangle]
pub unsafe extern "C" fn tk_opn_dev(devnm: *const u8, omode: UINT) -> ID {
    check::code(open(devnm, omode))
}

unsafe fn open(devnm: *const u8, omode: UINT) -> Result<ID, ER> {
    let name = physical_name(devnm);
    let rescb = knl_GetResCB();

    let (opncb, openfn, exinf, devid) = locked(|| {
        let (name, unitno) = name.ok_or(E_NOEXS)?;
        let devcb = search(name.as_ptr()).ok_or(E_NOEXS)?;
        if unitno > (*devcb).ddev.nsub {
            return Err(E_NOEXS);
        }
        check_open_mode(devcb, unitno, omode)?;

        // The driver hears of further opens only if it asked to
        let openfn = if is_open(devcb, unitno) && (*devcb).ddev.drvatr & TDA_OPENREQ == 0 {
            None
        } else {
            typed::<OpenFn>((*devcb).ddev.openfn)
        };

        let opncb: *mut OpnCB = queue::remove_next(FREE_OPENS.get().cast()).cast();
        if opncb.is_null() {
            return Err(E_LIMIT);
        }
        queue::insert(&raw mut (*opncb).q, &raw mut (*devcb).openq);
        queue::insert(&raw mut (*opncb).resq, &raw mut (*rescb).openq);
        (*opncb).devcb = devcb;
        (*opncb).unitno = unitno;
        (*opncb).omode = omode;
        queue::init(&raw mut (*opncb).requestq);
        (*opncb).waitone = 0;
        (*opncb).nwaireq = 0;
        (*opncb).abort_tskid = 0;
        (*opncb).resid = 0;

        // Signalled when the last aborted request is done with
        let mut packet: T_CSEM = core::mem::zeroed();
        packet.sematr = TA_TFIFO | TA_FIRST;
        packet.maxsem = 1;
        let semid = tk_cre_sem(&packet);
        if semid < E_OK {
            delete_open(opncb, true);
            return Err(E_SYS);
        }
        (*opncb).abort_semid = semid;

        Ok((opncb, openfn, (*devcb).ddev.exinf, device_id(devcb, unitno)))
    })?;

    if let Some(openfn) = openfn {
        let ercd = in_driver(|| openfn(devid, omode, exinf));
        if ercd < E_OK {
            locked(|| {
                tk_del_sem((*opncb).abort_semid);
                delete_open(opncb, true);
            });
            return Err(ercd);
        }
    }

    locked(|| (*opncb).resid = 1);
    Ok(descriptor(opncb))
}

/// Abort what is in progress on an open device, and drop its requests.
unsafe fn abort_requests(opncb: *mut OpnCB) {
    let ddev = locked(|| {
        let ddev = (*(*opncb).devcb).ddev;
        (*opncb).abort_tskid = tk_get_tid();
        (*opncb).abort_cnt = 0;

        if (*opncb).nwaireq > 0 {
            // One task waits for them all
            let first = (*opncb).waireqlst;
            call_abort(&ddev, (*request_of(first)).tskid, first, (*opncb).nwaireq);
            (*opncb).abort_cnt += 1;
        } else {
            let head = &raw mut (*opncb).requestq;
            let mut q = (*head).next;
            while q != head {
                let reqcb: *mut ReqCB = q.cast();
                if (*reqcb).tskid != 0 {
                    (*reqcb).req.set_abort(true);
                    call_abort(&ddev, (*reqcb).tskid, &raw mut (*reqcb).req, 1);
                    (*opncb).abort_cnt += 1;
                }
                q = (*q).next;
            }
        }
        ddev
    });

    // The tasks that were aborted signal as they leave the driver
    if (*opncb).abort_cnt > 0 {
        tk_wai_sem((*opncb).abort_semid, 1, TMO_FEVR);
    }
    (*opncb).abort_tskid = 0;

    loop {
        let reqcb = locked(|| {
            if queue::is_empty(&raw const (*opncb).requestq) {
                return None;
            }
            let reqcb: *mut ReqCB = (*opncb).requestq.next.cast();
            (*reqcb).req.set_abort(true);
            Some(reqcb)
        });
        let Some(reqcb) = reqcb else { break };
        call_wait(&ddev, &raw mut (*reqcb).req, 1, TMO_FEVR);
        locked(|| delete_request(reqcb));
    }
}

/// Close a descriptor that can no longer be used by the application.
unsafe fn close(opncb: *mut OpnCB, mut option: UINT) -> ER {
    abort_requests(opncb);

    let (closefn, devid, exinf) = locked(|| {
        let devcb = (*opncb).devcb;
        let unitno = (*opncb).unitno;
        let mut closefn = typed::<CloseFn>((*devcb).ddev.closefn);

        tk_del_sem((*opncb).abort_semid);
        delete_open(opncb, false);

        // Others still have it open
        if is_open(devcb, unitno) {
            option &= !TD_EJECT;
            if (*devcb).ddev.drvatr & TDA_OPENREQ == 0 {
                closefn = None;
            }
        }
        (closefn, device_id(devcb, unitno), (*devcb).ddev.exinf)
    });

    let ercd = match closefn {
        Some(closefn) => in_driver(|| closefn(devid, option, exinf)),
        None => E_OK,
    };
    locked(|| queue::insert(&raw mut (*opncb).q, FREE_OPENS.get().cast()));
    ercd
}

#[no_mangle]
pub unsafe extern "C" fn tk_cls_dev(dd: ID, option: UINT) -> ER {
    let opncb = locked(|| {
        check_descriptor(dd, 0).inspect(|&opncb| {
            // Nobody else may use it from now on
            (*opncb).resid = 0;
        })
    });
    match opncb {
        Ok(opncb) => close(opncb, option),
        Err(ercd) => ercd,
    }
}

/// Hand a read or write request to the driver. Returns the request's ID.
unsafe fn request(
    dd: ID,
    start: W,
    buf: *mut c_void,
    size: SZ,
    tmout: TMO,
    cmd: INT,
) -> Result<ID, ER> {
    let (opncb, reqcb, ddev) = locked(|| {
        // Attribute data (negative `start`) may be used in any open mode
        let mode = if (-0x7fff_ffff..=-0x0001_0000).contains(&start) {
            0
        } else if cmd == TDC_READ {
            TD_READ
        } else {
            TD_WRITE
        };
        let opncb = check_descriptor(dd, mode)?;
        let devcb = (*opncb).devcb;

        let reqcb: *mut ReqCB = queue::remove_next(FREE_REQUESTS.get().cast()).cast();
        if reqcb.is_null() {
            return Err(E_LIMIT);
        }
        queue::insert(&raw mut (*reqcb).q, &raw mut (*opncb).requestq);
        (*reqcb).opncb = opncb;

        let mut req: T_DEVREQ = core::mem::zeroed();
        req.devid = device_id(devcb, (*opncb).unitno);
        req.set_cmd(cmd);
        req.start = start;
        req.size = size;
        req.buf = buf;
        (*reqcb).req = req;
        (*reqcb).tskid = tk_get_tid();
        Ok((opncb, reqcb, (*devcb).ddev))
    })?;

    let ercd = match typed::<ExecFn>(ddev.execfn) {
        Some(execfn) => in_driver(|| execfn(&raw mut (*reqcb).req, tmout, ddev.exinf)),
        None => MISSING,
    };

    locked(|| {
        (*reqcb).tskid = 0;
        leave_abort(opncb);
        if ercd < E_OK {
            delete_request(reqcb);
            return Err(ercd);
        }
        Ok(request_id(reqcb))
    })
}

/// Tell a closing task that one more task has left the driver.
unsafe fn leave_abort(opncb: *mut OpnCB) {
    if (*opncb).abort_tskid > 0 {
        (*opncb).abort_cnt -= 1;
        if (*opncb).abort_cnt == 0 {
            tk_sig_sem((*opncb).abort_semid, 1);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn tk_rea_dev(
    dd: ID,
    start: W,
    buf: *mut c_void,
    size: SZ,
    tmout: TMO,
) -> ID {
    check::code(request(dd, start, buf, size, tmout, TDC_READ))
}

#[no_mangle]
pub unsafe extern "C" fn tk_wri_dev(
    dd: ID,
    start: W,
    buf: *const c_void,
    size: SZ,
    tmout: TMO,
) -> ID {
    check::code(request(dd, start, buf.cast_mut(), size, tmout, TDC_WRITE))
}

/// Make a request and wait for it, returning its result.
unsafe fn request_and_wait(
    dd: ID,
    start: W,
    buf: *mut c_void,
    size: SZ,
    asize: *mut SZ,
    cmd: INT,
) -> Result<ER, ER> {
    let reqid = request(dd, start, buf, size, TMO_FEVR, cmd)?;
    let mut ioercd: ER = E_OK;
    wait(dd, reqid, asize, &raw mut ioercd, TMO_FEVR)?;
    Ok(ioercd)
}

#[no_mangle]
pub unsafe extern "C" fn tk_srea_dev(
    dd: ID,
    start: W,
    buf: *mut c_void,
    size: SZ,
    asize: *mut SZ,
) -> ER {
    check::code(request_and_wait(dd, start, buf, size, asize, TDC_READ))
}

#[no_mangle]
pub unsafe extern "C" fn tk_swri_dev(
    dd: ID,
    start: W,
    buf: *const c_void,
    size: SZ,
    asize: *mut SZ,
) -> ER {
    let buf = buf.cast_mut();
    check::code(request_and_wait(dd, start, buf, size, asize, TDC_WRITE))
}

/// Wait for one request, or with `reqid` 0 for any of the descriptor's.
#[no_mangle]
pub unsafe extern "C" fn tk_wai_dev(
    dd: ID,
    reqid: ID,
    asize: *mut SZ,
    ioer: *mut ER,
    tmout: TMO,
) -> ID {
    check::code(wait(dd, reqid, asize, ioer, tmout))
}

unsafe fn wait(dd: ID, reqid: ID, asize: *mut SZ, ioer: *mut ER, tmout: TMO) -> Result<ID, ER> {
    let tskid = tk_get_tid();

    let (opncb, ddev, devreq, nreq) = locked(|| {
        let opncb = check_descriptor(dd, 0)?;
        let ddev = (*(*opncb).devcb).ddev;

        if reqid == 0 {
            if (*opncb).nwaireq > 0 || (*opncb).waitone > 0 {
                return Err(E_OBJ);
            }
            let head = &raw mut (*opncb).requestq;
            if queue::is_empty(head) {
                return Err(E_NOEXS);
            }
            // Chain every request into one list for the driver
            let first: *mut T_DEVREQ = &raw mut (*(*head).next.cast::<ReqCB>()).req;
            let mut last: *mut T_DEVREQ = ptr::null_mut();
            let mut nreq = 0;
            let mut q = (*head).next;
            while q != head {
                let reqcb: *mut ReqCB = q.cast();
                (*reqcb).tskid = tskid;
                if !last.is_null() {
                    (*last).next = &raw mut (*reqcb).req;
                }
                last = &raw mut (*reqcb).req;
                nreq += 1;
                q = (*q).next;
            }
            (*last).next = ptr::null_mut();
            (*opncb).waireqlst = first;
            (*opncb).nwaireq = nreq;
            Ok((opncb, ddev, first, nreq))
        } else {
            if !(1..=CNF_MAX_REQDEV).contains(&reqid) {
                return Err(E_ID);
            }
            let reqcb = requests().add(reqid as usize - 1);
            if (*reqcb).opncb != opncb {
                return Err(E_ID);
            }
            if (*opncb).nwaireq > 0 || (*reqcb).tskid > 0 {
                return Err(E_OBJ);
            }
            (*reqcb).tskid = tskid;
            (*reqcb).req.next = ptr::null_mut();
            (*opncb).waitone += 1;
            Ok((opncb, ddev, &raw mut (*reqcb).req, 1))
        }
    })?;

    // The driver returns which of the requests has completed
    let mut reqno = call_wait(&ddev, devreq, nreq, tmout);
    let mut ercd = E_OK;
    if reqno < E_OK {
        ercd = reqno;
    }
    if reqno >= nreq {
        ercd = E_SYS;
    }

    locked(|| {
        if reqid == 0 {
            (*opncb).nwaireq = 0;
        } else {
            (*opncb).waitone -= 1;
        }
        leave_abort(opncb);

        let mut done: *mut ReqCB = ptr::null_mut();
        let mut next = devreq;
        while !next.is_null() {
            let reqcb = request_of(next);
            if reqno == 0 {
                done = reqcb;
                *asize = (*next).asize;
                *ioer = (*next).error;
            }
            reqno = reqno.wrapping_sub(1);
            (*reqcb).tskid = 0;
            next = (*next).next;
        }

        if ercd < E_OK {
            return Err(ercd);
        }
        let reqid = request_id(done);
        delete_request(done);
        Ok(reqid)
    })
}

/// Send `TDV_SUSPEND` or `TDV_RESUME` to the disks, or to the other devices.
unsafe fn send_to_all(evttyp: INT, disks: bool) -> ER {
    let mut ercd = E_OK;
    registered(|devcb| {
        let ddev = (*devcb).ddev;
        if (ddev.devatr & TD_DEVTYPE == TDK_DISK) == disks {
            ercd = call_event(&ddev, evttyp, ptr::null_mut());
        }
    });
    ercd
}

unsafe fn suspend_devices() -> ER {
    registration_locked(|| {
        send_to_all(TDV_SUSPEND, false);
        send_to_all(TDV_SUSPEND, true);
        // Let requests that hold the tables finish
        locked(|| {});
        send_to_all(TDV_RESUME, true);
        send_to_all(TDV_RESUME, false)
    })
}

/// Suspend the devices, or disable and enable doing so.
#[no_mangle]
pub unsafe extern "C" fn tk_sus_dev(mode: UINT) -> INT {
    check::code(suspend(mode))
}

unsafe fn suspend(mode: UINT) -> Result<INT, ER> {
    let rescb = knl_GetResCB();
    let count = knl_DisSusCnt.get();

    let suspending = locked(|| {
        match mode & 0xf {
            TD_SUSPEND => {
                if *count > 0 && mode & TD_FORCE == 0 {
                    return Err(E_BUSY);
                }
                return Ok(true);
            }
            TD_DISSUS => {
                if *count == INT::MAX {
                    return Err(E_QOVR);
                }
                *count += 1;
                (*rescb).dissus += 1;
            }
            TD_ENASUS => {
                if (*rescb).dissus > 0 {
                    (*rescb).dissus -= 1;
                    *count -= 1;
                }
            }
            TD_CHECK => {}
            _ => return Err(E_PAR),
        }
        Ok(false)
    })?;

    if suspending {
        let ercd = suspend_devices();
        if ercd < E_OK {
            return Err(ercd);
        }
    }
    Ok(*count)
}

#[no_mangle]
pub unsafe extern "C" fn knl_devmgr_startup() {
    locked(|| {
        queue::init(&raw mut (*resources()).openq);
        (*resources()).dissus = 0;
    });
}

/// Close every device still open and drop the suspend locks.
#[no_mangle]
pub unsafe extern "C" fn knl_devmgr_cleanup() {
    if (*resources()).openq.next.is_null() {
        return;
    }
    locked(|| {
        *knl_DisSusCnt.get() -= (*resources()).dissus;
        (*resources()).dissus = 0;
    });
    loop {
        let opncb = locked(|| {
            let head = &raw mut (*resources()).openq;
            if queue::is_empty(head) {
                return None;
            }
            let opncb: *mut OpnCB = (*head).next.byte_sub(offset_of!(OpnCB, resq)).cast();
            (*opncb).resid = 0;
            Some(opncb)
        });
        let Some(opncb) = opncb else { break };
        close(opncb, 0);
    }
}
