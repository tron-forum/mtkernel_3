//! Up to 32 locks in one object (was `fastmlock.c`): a bit for each, and an
//! event flag for those who must wait.

use trs_kernel::cpu::interrupts_disabled;
use trs_types::{
    FastMLock, ER, E_OK, E_PAR, ID, INT, TA_TPRI, TA_WMUL, TMO, TMO_FEVR, TWF_BITCLR, TWF_ORW,
    T_CFLG, UB, UINT,
};

extern "C" {
    fn tk_cre_flg(cflg: *const T_CFLG) -> ID;
    fn tk_del_flg(flgid: ID) -> ER;
    fn tk_set_flg(flgid: ID, setptn: UINT) -> ER;
    fn tk_wai_flg(flgid: ID, waiptn: UINT, wfmode: UINT, flgptn: *mut UINT, tmout: TMO) -> ER;
}

fn bit(no: INT) -> UINT {
    (1 as UINT).wrapping_shl(no as u32)
}

#[no_mangle]
unsafe extern "C" fn MLockTmo(lock: *mut FastMLock, no: INT, tmo: TMO) -> ER {
    let pattern = bit(no);
    interrupts_disabled(|| (*lock).wai += 1);

    let result = loop {
        let held = interrupts_disabled(|| {
            let held = (*lock).flg & pattern != 0;
            (*lock).flg |= pattern;
            held
        });
        if !held {
            break E_OK;
        }

        let mut flags: UINT = 0;
        let error = tk_wai_flg((*lock).id, pattern, TWF_ORW | TWF_BITCLR, &mut flags, tmo);
        if error < E_OK {
            break error;
        }
    };

    interrupts_disabled(|| (*lock).wai -= 1);
    result
}

#[no_mangle]
unsafe extern "C" fn MLock(lock: *mut FastMLock, no: INT) -> ER {
    MLockTmo(lock, no, TMO_FEVR)
}

#[no_mangle]
unsafe extern "C" fn MUnlock(lock: *mut FastMLock, no: INT) -> ER {
    let pattern = bit(no);
    interrupts_disabled(|| (*lock).flg &= !pattern);
    if core::ptr::addr_of!((*lock).wai).read_volatile() == 0 {
        E_OK
    } else {
        tk_set_flg((*lock).id, pattern)
    }
}

#[no_mangle]
unsafe extern "C" fn CreateMLock(lock: *mut FastMLock, name: *const UB) -> ER {
    let mut cflg: T_CFLG = core::mem::zeroed();
    cflg.exinf = crate::object_name(b"MLOC");
    cflg.flgatr = TA_TPRI | TA_WMUL;
    cflg.iflgptn = 0;

    let id = tk_cre_flg(&cflg);
    (*lock).id = id;
    if id < E_OK {
        return id;
    }
    (*lock).wai = 0;
    (*lock).flg = 0;
    (*lock).name = name;
    E_OK
}

#[no_mangle]
unsafe extern "C" fn DeleteMLock(lock: *mut FastMLock) -> ER {
    if (*lock).id <= 0 {
        return E_PAR;
    }
    let error = tk_del_flg((*lock).id);
    if error < E_OK {
        return error;
    }
    (*lock).id = 0;
    E_OK
}
