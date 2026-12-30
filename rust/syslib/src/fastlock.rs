//! A lock that costs a system call only when it is contended (was
//! `fastlock.c`): a count of users, and a semaphore for those who must wait.

use trs_kernel::cpu::interrupts_disabled;
use trs_types::{FastLock, ER, E_OK, ID, INT, TA_TPRI, TMO, TMO_FEVR, T_CSEM, UB};

extern "C" {
    fn tk_cre_sem(csem: *const T_CSEM) -> ID;
    fn tk_del_sem(semid: ID) -> ER;
    fn tk_sig_sem(semid: ID, cnt: INT) -> ER;
    fn tk_wai_sem(semid: ID, cnt: INT, tmout: TMO) -> ER;
}

#[no_mangle]
unsafe extern "C" fn Lock(lock: *mut FastLock) {
    // The count is -1 when free, so only the first user finds 0 here
    let users = interrupts_disabled(|| {
        (*lock).cnt += 1;
        (*lock).cnt
    });
    if users > 0 {
        tk_wai_sem((*lock).id, 1, TMO_FEVR);
    }
}

#[no_mangle]
unsafe extern "C" fn Unlock(lock: *mut FastLock) {
    let users = interrupts_disabled(|| {
        let users = (*lock).cnt;
        (*lock).cnt -= 1;
        users
    });
    if users > 0 {
        tk_sig_sem((*lock).id, 1);
    }
}

#[no_mangle]
unsafe extern "C" fn CreateLock(lock: *mut FastLock, name: *const UB) -> ER {
    let mut csem: T_CSEM = core::mem::zeroed();
    csem.exinf = crate::object_name(b"FLOC");
    csem.sematr = TA_TPRI;
    csem.isemcnt = 0;
    csem.maxsem = 1;

    let id = tk_cre_sem(&csem);
    if id < E_OK {
        return id;
    }
    (*lock).id = id;
    (*lock).cnt = -1;
    (*lock).name = name;
    E_OK
}

#[no_mangle]
unsafe extern "C" fn DeleteLock(lock: *mut FastLock) {
    if (*lock).id > 0 {
        tk_del_sem((*lock).id);
    }
    (*lock).id = 0;
}
