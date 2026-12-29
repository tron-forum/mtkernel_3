//! Device registration (was `kernel/tkernel/device.c`). Opening and using
//! devices is in `deviceio`.
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid,
//! and a device's functions are those its driver gave to `tk_def_dev`.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]
// The C names, which the remaining C code uses
#![allow(non_upper_case_globals, non_snake_case)]

use core::mem::MaybeUninit;
use core::ptr;
use trs_types::{
    CNF_MAX_REGDEV, ER, E_BUSY, E_ID, E_LIMIT, E_NOEXS, E_NOSPT, E_OK, E_PAR, ID, INT, L_DEVNM,
    QUEUE, T_DDEV, T_IDEV, T_LDEV, T_RDEV,
};

use crate::check;
use crate::cpu::{interrupts_disabled, KernelCell};
use crate::queue;
use crate::task::knl_ctxtsk;

const MAX_REGDEV: usize = CNF_MAX_REGDEV as usize;
/// The most subunits a device may have.
const MAX_UNIT: INT = 255;

/// The lock of `lib/libtk/fastmlock.c` (`FastMLock`).
#[repr(C)]
struct FastMLock {
    flg: trs_types::UINT,
    wai: INT,
    id: ID,
    name: *const u8,
}

extern "C" {
    fn CreateMLock(lock: *mut FastMLock, name: *const u8) -> ER;
    fn DeleteMLock(lock: *mut FastMLock) -> ER;
    fn MLock(lock: *mut FastMLock, no: INT) -> ER;
    fn MUnlock(lock: *mut FastMLock, no: INT) -> ER;
}

static LOCK: KernelCell<MaybeUninit<FastMLock>> = KernelCell::new(MaybeUninit::zeroed());

fn lock() -> *mut FastMLock {
    LOCK.get().cast()
}

/// Run `f` with the device manager's tables locked (`LockDM`).
pub(crate) unsafe fn locked<R>(f: impl FnOnce() -> R) -> R {
    MLock(lock(), 0);
    let result = f();
    MUnlock(lock(), 0);
    result
}

/// Run `f` with registration locked out (`LockREG`).
pub(crate) unsafe fn registration_locked<R>(f: impl FnOnce() -> R) -> R {
    MLock(lock(), 1);
    let result = f();
    MUnlock(lock(), 1);
    result
}

/// Call into a driver, which counts as running a system call's code.
pub(crate) unsafe fn in_driver<R>(f: impl FnOnce() -> R) -> R {
    interrupts_disabled(|| (**knl_ctxtsk.get()).sysmode += 1);
    let result = f();
    interrupts_disabled(|| (**knl_ctxtsk.get()).sysmode -= 1);
    result
}

/// Device control block.
#[repr(C)]
pub(crate) struct DevCB {
    q: QUEUE,
    /// Empty while the control block is free
    pub(crate) devnm: [u8; L_DEVNM + 1],
    pub(crate) ddev: T_DDEV,
    pub(crate) openq: QUEUE,
}

static TABLE: KernelCell<MaybeUninit<[DevCB; MAX_REGDEV]>> = KernelCell::new(MaybeUninit::zeroed());
static USED: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());
static FREE: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());
static DEFAULT_IDEV: KernelCell<T_IDEV> = KernelCell::new(T_IDEV { evtmbfid: 0 });

fn table() -> *mut DevCB {
    TABLE.get().cast()
}

fn used() -> *mut QUEUE {
    USED.get().cast()
}

/// The registered devices, in the order they were registered.
pub(crate) unsafe fn registered(mut f: impl FnMut(*mut DevCB)) {
    let head = used();
    let mut q = (*head).next;
    while q != head {
        f(q.cast());
        q = (*q).next;
    }
}

/// The device ID of a unit (`DEVID`). Unit 0 is the whole device.
pub(crate) unsafe fn device_id(devcb: *mut DevCB, unitno: INT) -> ID {
    let index = devcb.offset_from(table()) as INT;
    ((index + 1) << 8) + unitno
}

/// The control block and unit of a device ID that names a registered one.
unsafe fn split_id(devid: ID) -> Result<(*mut DevCB, INT), ER> {
    let number = devid >> 8;
    if !(1..=CNF_MAX_REGDEV).contains(&number) {
        return Err(E_ID);
    }
    Ok((table().add(number as usize - 1), devid & 0xff))
}

unsafe fn exists(devcb: *mut DevCB, unitno: INT) -> bool {
    (*devcb).devnm[0] != 0 && unitno <= (*devcb).ddev.nsub
}

/// The length of a C string, counting no further than `limit + 1`.
unsafe fn length(name: *const u8, limit: usize) -> usize {
    let mut n = 0;
    while n <= limit && *name.add(n) != 0 {
        n += 1;
    }
    n
}

/// Find a registered device by its physical name.
pub(crate) unsafe fn search(name: *const u8) -> Option<*mut DevCB> {
    let head = used();
    let mut q = (*head).next;
    while q != head {
        let devcb: *mut DevCB = q.cast();
        let own = (&raw const (*devcb).devnm).cast::<u8>();
        let mut i = 0;
        while *own.add(i) == *name.add(i) {
            if *own.add(i) == 0 {
                return Some(devcb);
            }
            i += 1;
        }
        q = (*q).next;
    }
    None
}

/// Split a logical name such as `hda1` into the device's name and the unit
/// number (subunit + 1, or 0 without digits). `None` if no device can have it.
pub(crate) unsafe fn physical_name(mut logical: *const u8) -> Option<([u8; L_DEVNM + 1], INT)> {
    let mut name = [0u8; L_DEVNM + 1];
    let mut n = 0;
    while *logical != 0 && !(*logical).is_ascii_digit() {
        if n == L_DEVNM {
            return None;
        }
        name[n] = *logical;
        n += 1;
        logical = logical.add(1);
    }

    let mut unitno: INT = 0;
    if *logical != 0 {
        while *logical != 0 {
            unitno = unitno
                .saturating_mul(10)
                .saturating_add(INT::from(*logical) - INT::from(b'0'));
            logical = logical.add(1);
        }
        unitno = unitno.saturating_add(1);
    }
    (unitno >= 0).then_some((name, unitno))
}

/// Write the logical name of a unit.
unsafe fn logical_name(out: *mut u8, name: &[u8; L_DEVNM + 1], unitno: INT) {
    let mut n = 0;
    while n < L_DEVNM && name[n] != 0 {
        *out.add(n) = name[n];
        n += 1;
    }
    if unitno > 0 {
        let mut digits = [0u8; 10];
        let mut first = digits.len();
        let mut number = unitno - 1;
        loop {
            first -= 1;
            digits[first] = b'0' + (number % 10) as u8;
            number /= 10;
            if number == 0 {
                break;
            }
        }
        for &digit in &digits[first..] {
            *out.add(n) = digit;
            n += 1;
        }
    }
    *out.add(n) = 0;
}

/// Register a device, change its registration, or with no `pk_ddev` remove it.
#[no_mangle]
pub unsafe extern "C" fn tk_def_dev(
    devnm: *const u8,
    pk_ddev: *const T_DDEV,
    pk_idev: *mut T_IDEV,
) -> ID {
    check::code(registration_locked(|| {
        define(devnm, pk_ddev.as_ref(), pk_idev)
    }))
}

unsafe fn define(devnm: *const u8, ddev: Option<&T_DDEV>, idev: *mut T_IDEV) -> Result<ID, ER> {
    let mut len = length(devnm, L_DEVNM);
    if len == 0 || len > L_DEVNM {
        return Err(E_PAR);
    }
    if let Some(ddev) = ddev {
        if !(0..=MAX_UNIT).contains(&ddev.nsub) {
            return Err(E_PAR);
        }
        // The names of the subunits must fit too
        len +=
            usize::from(ddev.nsub > 0) + usize::from(ddev.nsub > 10) + usize::from(ddev.nsub > 100);
        if len > L_DEVNM {
            return Err(E_PAR);
        }
    }

    locked(|| {
        let devcb = match (search(devnm), ddev) {
            (Some(devcb), _) => devcb,
            (None, None) => return Err(E_NOEXS),
            (None, Some(_)) => {
                let devcb: *mut DevCB = queue::remove_next(FREE.get().cast()).cast();
                if devcb.is_null() {
                    return Err(E_LIMIT);
                }
                // The name is shorter than the field, so it ends with zeros
                (*devcb).devnm = [0; L_DEVNM + 1];
                let name = length(devnm, L_DEVNM);
                ptr::copy_nonoverlapping(devnm, (&raw mut (*devcb).devnm).cast(), name);
                queue::init(&raw mut (*devcb).openq);
                queue::insert(&raw mut (*devcb).q, used());
                devcb
            }
        };

        match ddev {
            Some(ddev) => {
                (*devcb).ddev = *ddev;
                if !idev.is_null() {
                    *idev = *DEFAULT_IDEV.get();
                }
            }
            None => {
                if !queue::is_empty(&raw const (*devcb).openq) {
                    return Err(E_BUSY);
                }
                queue::remove(&raw mut (*devcb).q);
                queue::insert(&raw mut (*devcb).q, FREE.get().cast());
                (*devcb).devnm[0] = 0;
            }
        }
        Ok(device_id(devcb, 0))
    })
}

#[no_mangle]
pub unsafe extern "C" fn tk_ref_idv(pk_idev: *mut T_IDEV) -> ER {
    locked(|| *pk_idev = *DEFAULT_IDEV.get());
    E_OK
}

/// The logical name of a device ID.
#[no_mangle]
pub unsafe extern "C" fn tk_get_dev(devid: ID, devnm: *mut u8) -> ID {
    check::code(split_id(devid).and_then(|(devcb, unitno)| {
        locked(|| {
            if !exists(devcb, unitno) {
                return Err(E_NOEXS);
            }
            logical_name(devnm, &(*devcb).devnm, unitno);
            Ok(device_id(devcb, 0))
        })
    }))
}

unsafe fn describe(devcb: *mut DevCB, unitno: INT, packet: *mut T_RDEV) {
    if !packet.is_null() {
        (*packet).devatr = (*devcb).ddev.devatr;
        (*packet).blksz = (*devcb).ddev.blksz;
        (*packet).nsub = (*devcb).ddev.nsub;
        (*packet).subno = unitno;
    }
}

#[no_mangle]
pub unsafe extern "C" fn tk_ref_dev(devnm: *const u8, pk_rdev: *mut T_RDEV) -> ID {
    let name = physical_name(devnm);
    check::code(locked(|| {
        let (name, unitno) = name.ok_or(E_NOEXS)?;
        let devcb = search(name.as_ptr()).ok_or(E_NOEXS)?;
        if unitno > (*devcb).ddev.nsub {
            return Err(E_NOEXS);
        }
        describe(devcb, unitno, pk_rdev);
        Ok(device_id(devcb, unitno))
    }))
}

#[no_mangle]
pub unsafe extern "C" fn tk_oref_dev(dd: ID, pk_rdev: *mut T_RDEV) -> ID {
    check::code(locked(|| {
        let (devcb, unitno) = crate::deviceio::opened_unit(dd)?;
        describe(devcb, unitno, pk_rdev);
        Ok(device_id(devcb, unitno))
    }))
}

/// List the registered devices from number `start`. Returns how many there are
/// from there on.
#[no_mangle]
pub unsafe extern "C" fn tk_lst_dev(pk_ldev: *mut T_LDEV, start: INT, ndev: INT) -> INT {
    check::code(list(pk_ldev, start, ndev))
}

unsafe fn list(mut packet: *mut T_LDEV, start: INT, ndev: INT) -> Result<INT, ER> {
    if start < 0 || ndev < 0 {
        return Err(E_PAR);
    }
    let end = start.saturating_add(ndev);
    let mut n = 0;
    locked(|| {
        registered(|devcb| {
            if n >= start && n < end {
                (*packet).devatr = (*devcb).ddev.devatr;
                (*packet).blksz = (*devcb).ddev.blksz;
                (*packet).nsub = (*devcb).ddev.nsub;
                // Not terminated if the name fills the field
                ptr::copy_nonoverlapping(
                    (&raw const (*devcb).devnm).cast::<u8>(),
                    (&raw mut (*packet).devnm).cast(),
                    L_DEVNM,
                );
                packet = packet.add(1);
            }
            n += 1;
        })
    });
    if start >= n {
        return Err(E_NOEXS);
    }
    Ok(n - start)
}

/// Send an event to a device's driver.
#[no_mangle]
pub unsafe extern "C" fn tk_evt_dev(devid: ID, evttyp: INT, evtinf: *mut core::ffi::c_void) -> INT {
    check::code(send_event(devid, evttyp, evtinf))
}

unsafe fn send_event(devid: ID, evttyp: INT, evtinf: *mut core::ffi::c_void) -> Result<INT, ER> {
    let (devcb, unitno) = split_id(devid)?;
    if evttyp < 0 {
        return Err(E_PAR);
    }
    let ddev = locked(|| {
        if !exists(devcb, unitno) {
            return Err(E_NOEXS);
        }
        Ok((*devcb).ddev)
    })?;
    Ok(crate::deviceio::call_event(&ddev, evttyp, evtinf))
}

unsafe fn initialize_tables() {
    queue::init(used());
    queue::init(FREE.get().cast());
    for i in 0..MAX_REGDEV {
        let devcb = table().add(i);
        queue::insert(&raw mut (*devcb).q, FREE.get().cast());
        (*devcb).devnm[0] = 0;
    }
}

/// Create the message buffer for device events, if one is configured.
unsafe fn initialize_idev() -> ER {
    #[allow(unused_mut)]
    let mut ercd = E_OK;
    #[cfg(use_messagebuffer)]
    if trs_types::CNF_DEVT_MBFSZ0 >= 0 {
        extern "C" {
            fn tk_cre_mbf(packet: *const trs_types::T_CMBF) -> ID;
        }
        let mut packet: trs_types::T_CMBF = core::mem::zeroed();
        // The object's name for debuggers
        packet.exinf = u32::from_le_bytes(*b"DEvt") as usize as *mut _;
        packet.mbfatr = trs_types::TA_TFIFO;
        packet.bufsz = trs_types::CNF_DEVT_MBFSZ0 as trs_types::SZ;
        packet.maxmsz = trs_types::CNF_DEVT_MBFSZ1 as INT;
        ercd = tk_cre_mbf(&packet);
    }
    (*DEFAULT_IDEV.get()).evtmbfid = if ercd < E_OK { 0 } else { ercd };
    ercd
}

unsafe fn delete_idev() {
    #[cfg(use_messagebuffer)]
    if (*DEFAULT_IDEV.get()).evtmbfid > 0 {
        extern "C" {
            fn tk_del_mbf(mbfid: ID) -> ER;
        }
        tk_del_mbf((*DEFAULT_IDEV.get()).evtmbfid);
        (*DEFAULT_IDEV.get()).evtmbfid = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_initialize_devmgr() -> ER {
    let ercd = CreateMLock(lock(), c"DMLk".as_ptr().cast());
    let ercd = if ercd < E_OK {
        ercd
    } else {
        initialize_tables();
        crate::deviceio::initialize();
        initialize_idev()
    };
    if ercd < E_OK {
        knl_finish_devmgr();
        return ercd;
    }
    crate::deviceio::knl_devmgr_startup();
    E_OK
}

#[no_mangle]
pub unsafe extern "C" fn knl_finish_devmgr() -> ER {
    crate::deviceio::knl_devmgr_cleanup();
    delete_idev();
    DeleteMLock(lock());
    E_OK
}

/// What a call to a driver function that it did not provide returns.
pub(crate) const MISSING: ER = E_NOSPT;
