//! Task management (was `kernel/tkernel/task_manage.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::mem::MaybeUninit;
use trs_types::{
    ATR, ER, E_LIMIT, E_NOEXS, E_OBJ, E_OK, ID, INT, PRI, QUEUE, TA_COPS, TA_EXTEND, TA_HLNG,
    TA_RNG3, TA_USERBUF, TCB, TPRI_INI, TPRI_RUN, TS_DORMANT, TS_NONEXIST, TS_READY, TS_SUSPEND,
    TS_WAIT, TTS_RUN, T_CTSK, W,
};

use crate::check;
use crate::cpu::{self, critical_section};
use crate::queue;
use crate::task::{
    knl_change_task_priority, knl_ctxtsk, knl_free_tcb, knl_make_dormant, knl_make_non_ready,
    knl_make_ready, knl_rotate_ready_queue, knl_rotate_ready_queue_run, knl_tcb_table,
};

#[cfg(target_arch = "arm")]
mod sizes {
    /// The smallest stack a task may have (`include/sys/.../sysdef.h`).
    pub const MIN_SYS_STACK_SIZE: i32 = 128;
    /// Added to the stack size a task asks for.
    pub const DEFAULT_SYS_STKSZ: i32 = 128;
    /// What the first stack frame of a task takes: 17 words.
    pub const DORMANT_STACK_SIZE: usize = 17 * 4;
}
#[cfg(target_arch = "riscv32")]
mod sizes {
    /// The smallest stack a task may have (`include/sys/.../sysdef.h`).
    pub const MIN_SYS_STACK_SIZE: i32 = 512;
    /// Added to the stack size a task asks for.
    pub const DEFAULT_SYS_STKSZ: i32 = 512;
    /// What the first stack frame of a task takes: 32 words.
    pub const DORMANT_STACK_SIZE: usize = 32 * 4;
}
use sizes::*;

/// The control block of a task ID that has been checked.
pub(crate) unsafe fn tcb(tskid: ID) -> *mut TCB {
    knl_tcb_table.get().cast::<TCB>().add((tskid - 1) as usize)
}

/// The same, where `TSK_SELF` means the caller.
pub(crate) unsafe fn tcb_or_self(tskid: ID) -> *mut TCB {
    if tskid == trs_types::TSK_SELF {
        *knl_ctxtsk.get()
    } else {
        tcb(tskid)
    }
}

/// READY, waiting or suspended: started and not yet ended.
pub(crate) unsafe fn alive(tcb: *mut TCB) -> bool {
    (*tcb).state & (TS_READY | TS_WAIT | TS_SUSPEND) != 0
}

/// The error of a call that needs a task in another state.
pub(crate) unsafe fn wrong_state(tcb: *mut TCB) -> ER {
    if (*tcb).state == TS_NONEXIST {
        E_NOEXS
    } else {
        E_OBJ
    }
}

#[no_mangle]
pub unsafe extern "C" fn tk_cre_tsk(pk_ctsk: *const T_CTSK) -> ID {
    check::code(create(&*pk_ctsk))
}

unsafe fn create(packet: &T_CTSK) -> Result<ID, ER> {
    let mut valid: ATR = TA_HLNG | TA_RNG3 | TA_USERBUF | TA_COPS | TA_EXTEND;
    if cfg!(use_object_name) {
        valid |= trs_types::TA_DSNAME;
    }
    check::attributes(packet.tskatr, valid)?;
    let user_stack = packet.tskatr & TA_USERBUF != 0;
    #[cfg(not(use_imalloc))]
    check::par(user_stack)?;
    check::par(packet.stksz >= 0)?;
    check::priority(packet.itskpri)?;

    let (sstksz, stack): (W, *mut u8) = if user_stack {
        check::par(packet.stksz as W >= MIN_SYS_STACK_SIZE)?;
        (packet.stksz as W, packet.bufptr.cast())
    } else {
        #[cfg(use_imalloc)]
        {
            // A size too large to round up turns negative, which is refused
            let size = (packet.stksz as W)
                .wrapping_add(DEFAULT_SYS_STKSZ)
                .wrapping_add(7)
                & !7;
            let stack = crate::memory::knl_Imalloc(size as trs_types::SZ);
            if stack.is_null() {
                return Err(trs_types::E_NOMEM);
            }
            (size, stack.cast())
        }
        #[cfg(not(use_imalloc))]
        (0, core::ptr::null_mut())
    };

    let result = critical_section(|| {
        let free: *mut QUEUE = knl_free_tcb.get().cast();
        if queue::is_empty(free) {
            return Err(E_LIMIT);
        }
        let tcb: *mut TCB = (*free).next.cast();
        queue::remove(&raw mut (*tcb).tskque);

        (*tcb).exinf = packet.exinf;
        (*tcb).tskatr = packet.tskatr;
        (*tcb).task = packet.task;
        (*tcb).ipriority = (packet.itskpri - 1) as u8;
        (*tcb).sstksz = sstksz;
        #[cfg(use_object_name)]
        if packet.tskatr & trs_types::TA_DSNAME != 0 {
            crate::tstdlib::knl_strncpy(
                (&raw mut (*tcb).name).cast(),
                (&raw const packet.dsname).cast(),
                trs_types::OBJECT_NAME_LENGTH,
            );
        }
        (*tcb).isstack = stack.wrapping_offset(sstksz as isize).cast();
        (*tcb).isysmode = 1;
        (*tcb).sysmode = 1;
        knl_make_dormant(tcb);
        Ok((*tcb).tskid)
    });

    #[cfg(use_imalloc)]
    if result.is_err() && !user_stack {
        crate::memory::knl_Ifree(stack.cast());
    }
    result
}

/// Free a DORMANT task's stack and control block.
#[cfg(any(use_func_tk_del_tsk, use_func_tk_exd_tsk))]
unsafe fn destroy(tcb: *mut TCB) {
    #[cfg(use_imalloc)]
    if (*tcb).tskatr & TA_USERBUF == 0 {
        let stack = (*tcb)
            .isstack
            .cast::<u8>()
            .wrapping_offset(-((*tcb).sstksz as isize));
        crate::memory::knl_Ifree(stack.cast());
    }
    queue::insert(&raw mut (*tcb).tskque, knl_free_tcb.get().cast());
    (*tcb).state = TS_NONEXIST;
}

#[cfg(use_func_tk_del_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_del_tsk(tskid: ID) -> ER {
    check::code(delete(tskid))
}

#[cfg(use_func_tk_del_tsk)]
unsafe fn delete(tskid: ID) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if (*tcb).state != TS_DORMANT {
            return Err(wrong_state(tcb));
        }
        destroy(tcb);
        Ok(E_OK)
    })
}

#[no_mangle]
pub unsafe extern "C" fn tk_sta_tsk(tskid: ID, stacd: INT) -> ER {
    check::code(start(tskid, stacd))
}

unsafe fn start(tskid: ID, stacd: INT) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if (*tcb).state != TS_DORMANT {
            return Err(wrong_state(tcb));
        }
        cpu::setup_stacd(tcb, stacd);
        knl_make_ready(tcb);
        Ok(E_OK)
    })
}

/// End a task that is alive. The caller makes it DORMANT or deletes it.
#[cfg(any(use_func_tk_ext_tsk, use_func_tk_exd_tsk, use_func_tk_ter_tsk))]
unsafe fn terminate(tcb: *mut TCB) {
    if (*tcb).state == TS_READY {
        knl_make_non_ready(tcb);
    } else if (*tcb).state & TS_WAIT != 0 {
        crate::wait::cancel(tcb);
        if let Some(hook) = (*(*tcb).wspec).rel_wai_hook {
            hook(tcb);
        }
    }
    #[cfg(use_mutex)]
    crate::mutex::knl_signal_all_mutex(tcb);
    cpu::cleanup_context(tcb);
}

/// `SYSTEM_MESSAGE`: report a misuse that cannot be returned to the caller.
#[cfg(any(use_func_tk_ext_tsk, use_func_tk_exd_tsk))]
unsafe fn system_message(_message: &core::ffi::CStr) {
    #[cfg(all(use_system_message, use_tmonitor))]
    {
        extern "C" {
            fn tm_putstring(buff: *const u8) -> INT;
        }
        tm_putstring(_message.as_ptr().cast());
    }
}

#[cfg(any(use_func_tk_ext_tsk, use_func_tk_exd_tsk))]
extern "C" {
    /// Start the scheduled task. It does not come back.
    fn knl_force_dispatch();
}

// The two calls that end the caller make its new first stack frame, or free
// its stack, while running on that stack. The first frame goes at the very top,
// so they reserve that much and do the work in a function further down.

#[cfg(use_func_tk_ext_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_ext_tsk() -> ! {
    let reserved = MaybeUninit::<[u8; DORMANT_STACK_SIZE]>::uninit();
    core::hint::black_box(&reserved);
    exit()
}

#[cfg(use_func_tk_ext_tsk)]
#[inline(never)]
unsafe fn exit() -> ! {
    if cfg!(chk_ctx2) && cpu::task_independent() {
        system_message(c"tk_ext_tsk was called in the task independent\n");
        // There is no task to end and nowhere to return to
        loop {
            core::hint::spin_loop();
        }
    }
    if cfg!(chk_ctx1) && cpu::dispatch_disabled() {
        system_message(c"tk_ext_tsk was called in the dispatch disabled\n");
    }

    disint();
    let tcb = *knl_ctxtsk.get();
    terminate(tcb);
    knl_make_dormant(tcb);
    knl_force_dispatch();
    unreachable_after_dispatch()
}

#[cfg(use_func_tk_exd_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_exd_tsk() {
    let reserved = MaybeUninit::<[u8; DORMANT_STACK_SIZE]>::uninit();
    core::hint::black_box(&reserved);
    exit_and_delete();
}

#[cfg(use_func_tk_exd_tsk)]
#[inline(never)]
unsafe fn exit_and_delete() {
    if cfg!(chk_ctx2) && cpu::task_independent() {
        system_message(c"tk_exd_tsk was called in the task independent\n");
        return;
    }
    if cfg!(chk_ctx1) && cpu::dispatch_disabled() {
        system_message(c"tk_exd_tsk was called in the dispatch disabled\n");
    }

    disint();
    let tcb = *knl_ctxtsk.get();
    terminate(tcb);
    destroy(tcb);
    knl_force_dispatch();
    unreachable_after_dispatch()
}

#[cfg(any(use_func_tk_ext_tsk, use_func_tk_exd_tsk))]
unsafe fn disint() {
    extern "C" {
        fn disint() -> trs_types::UINT;
    }
    disint();
}

/// `knl_force_dispatch` does not return; if it did, stop here.
#[cfg(any(use_func_tk_ext_tsk, use_func_tk_exd_tsk))]
fn unreachable_after_dispatch() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(use_func_tk_ter_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_ter_tsk(tskid: ID) -> ER {
    check::code(terminate_other(tskid))
}

#[cfg(use_func_tk_ter_tsk)]
unsafe fn terminate_other(tskid: ID) -> Result<ER, ER> {
    check::task_id(tskid)?;
    check::not_self(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if !alive(tcb) {
            return Err(wrong_state(tcb));
        }
        // A task holding a kernel lock cannot be ended
        if (*tcb).klock & trs_types::KLOCKED != 0 {
            return Err(E_OBJ);
        }
        terminate(tcb);
        knl_make_dormant(tcb);
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_chg_pri)]
#[no_mangle]
pub unsafe extern "C" fn tk_chg_pri(tskid: ID, tskpri: PRI) -> ER {
    check::code(change_priority(tskid, tskpri))
}

#[cfg(use_func_tk_chg_pri)]
unsafe fn change_priority(tskid: ID, tskpri: PRI) -> Result<ER, ER> {
    check::task_id_or_self(tskid)?;
    if tskpri != TPRI_INI {
        check::priority(tskpri)?;
    }
    critical_section(|| {
        let tcb = tcb_or_self(tskid);
        if (*tcb).state == TS_NONEXIST {
            return Err(E_NOEXS);
        }
        #[allow(unused_mut)]
        let mut priority = if tskpri == TPRI_INI {
            INT::from((*tcb).ipriority)
        } else {
            tskpri - 1
        };
        // A mutex the task holds may keep it at a higher priority than asked
        #[cfg(use_mutex)]
        {
            let effective = crate::mutex::knl_chg_pri_mutex(tcb, priority);
            if effective < E_OK {
                return Err(effective);
            }
            (*tcb).bpriority = priority as u8;
            priority = effective;
        }
        #[cfg(not(use_mutex))]
        {
            (*tcb).bpriority = priority as u8;
        }
        knl_change_task_priority(tcb, priority);
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_rot_rdq)]
#[no_mangle]
pub unsafe extern "C" fn tk_rot_rdq(tskpri: PRI) -> ER {
    check::code(rotate(tskpri))
}

#[cfg(use_func_tk_rot_rdq)]
unsafe fn rotate(tskpri: PRI) -> Result<ER, ER> {
    if tskpri != TPRI_RUN {
        check::priority(tskpri)?;
    }
    critical_section(|| {
        if tskpri != TPRI_RUN {
            knl_rotate_ready_queue(tskpri - 1);
        } else if cpu::task_independent() {
            knl_rotate_ready_queue_run();
        } else {
            knl_rotate_ready_queue(INT::from((**knl_ctxtsk.get()).priority));
        }
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_get_tid)]
#[no_mangle]
pub unsafe extern "C" fn tk_get_tid() -> ID {
    let tcb = *knl_ctxtsk.get();
    if tcb.is_null() {
        0
    } else {
        (*tcb).tskid
    }
}

/// `TTS_*`: the state of an existing task as the API gives it.
#[cfg(any(use_func_tk_ref_tsk, all(use_dbgspt, use_func_td_ref_tsk)))]
unsafe fn api_state(tcb: *mut TCB) -> trs_types::UINT {
    if (*tcb).state == TS_READY && tcb == *knl_ctxtsk.get() {
        TTS_RUN
    } else {
        trs_types::UINT::from((*tcb).state) << 1
    }
}

#[cfg(use_func_tk_ref_tsk)]
#[no_mangle]
pub unsafe extern "C" fn tk_ref_tsk(tskid: ID, pk_rtsk: *mut trs_types::T_RTSK) -> ER {
    check::code(refer(tskid, pk_rtsk))
}

#[cfg(use_func_tk_ref_tsk)]
unsafe fn refer(tskid: ID, packet: *mut trs_types::T_RTSK) -> Result<ER, ER> {
    check::task_id_or_self(tskid)?;
    packet.write_bytes(0, 1);
    critical_section(|| {
        let tcb = tcb_or_self(tskid);
        if (*tcb).state == TS_NONEXIST {
            return Err(E_NOEXS);
        }
        (*packet).tskstat = api_state(tcb);
        if (*tcb).state & TS_WAIT != 0 {
            (*packet).tskwait = (*(*tcb).wspec).tskwait;
            (*packet).wid = (*tcb).wid;
        }
        (*packet).exinf = (*tcb).exinf;
        (*packet).tskpri = PRI::from((*tcb).priority) + 1;
        (*packet).tskbpri = PRI::from((*tcb).bpriority) + 1;
        (*packet).wupcnt = (*tcb).wupcnt;
        (*packet).suscnt = (*tcb).suscnt;
        Ok(E_OK)
    })
}

#[cfg(use_func_tk_rel_wai)]
#[no_mangle]
pub unsafe extern "C" fn tk_rel_wai(tskid: ID) -> ER {
    check::code(release_wait(tskid))
}

#[cfg(use_func_tk_rel_wai)]
unsafe fn release_wait(tskid: ID) -> Result<ER, ER> {
    check::task_id(tskid)?;
    critical_section(|| {
        let tcb = tcb(tskid);
        if (*tcb).state & TS_WAIT == 0 {
            return Err(wrong_state(tcb));
        }
        crate::wait::knl_wait_release_ng(tcb, trs_types::E_RLWAI);
        Ok(E_OK)
    })
}

/// Debugger support.
#[cfg(use_dbgspt)]
mod debug {
    use super::*;

    #[cfg(use_object_name)]
    #[no_mangle]
    unsafe extern "C" fn knl_task_getname(id: ID, name: *mut *mut u8) -> ER {
        check::code(check::task_id_or_self(id).and_then(|()| {
            cpu::interrupts_disabled(|| {
                let tcb = tcb_or_self(id);
                if (*tcb).state == TS_NONEXIST {
                    return Err(E_NOEXS);
                }
                if (*tcb).tskatr & trs_types::TA_DSNAME == 0 {
                    return Err(E_OBJ);
                }
                *name = (&raw mut (*tcb).name).cast();
                Ok(E_OK)
            })
        }))
    }

    /// The IDs of the tasks that exist.
    #[cfg(use_func_td_lst_tsk)]
    #[no_mangle]
    unsafe extern "C" fn td_lst_tsk(list: *mut ID, nent: INT) -> INT {
        cpu::interrupts_disabled(|| {
            let mut n = 0;
            for tskid in 1..=trs_types::CNF_MAX_TSKID {
                if (*tcb(tskid)).state == TS_NONEXIST {
                    continue;
                }
                if n < nent {
                    *list.add(n as usize) = tskid;
                }
                n += 1;
            }
            n
        })
    }

    #[cfg(use_func_td_ref_tsk)]
    #[no_mangle]
    unsafe extern "C" fn td_ref_tsk(tskid: ID, packet: *mut trs_types::TD_RTSK) -> ER {
        check::code(check::task_id_or_self(tskid).and_then(|()| {
            packet.write_bytes(0, 1);
            cpu::interrupts_disabled(|| {
                let tcb = tcb_or_self(tskid);
                if (*tcb).state == TS_NONEXIST {
                    return Err(E_NOEXS);
                }
                (*packet).tskstat = api_state(tcb);
                if (*tcb).state & TS_WAIT != 0 {
                    (*packet).tskwait = (*(*tcb).wspec).tskwait;
                    (*packet).wid = (*tcb).wid;
                }
                (*packet).exinf = (*tcb).exinf;
                (*packet).tskpri = PRI::from((*tcb).priority) + 1;
                (*packet).tskbpri = PRI::from((*tcb).bpriority) + 1;
                (*packet).wupcnt = (*tcb).wupcnt;
                (*packet).suscnt = (*tcb).suscnt;
                (*packet).task = (*tcb).task;
                (*packet).stksz = (*tcb).sstksz;
                (*packet).istack = (*tcb).isstack;
                Ok(E_OK)
            })
        }))
    }

    /// How long a task has run, and optionally start counting again.
    #[cfg(use_func_td_inf_tsk)]
    #[no_mangle]
    unsafe extern "C" fn td_inf_tsk(
        tskid: ID,
        pk_itsk: *mut trs_types::TD_ITSK,
        clr: trs_types::BOOL,
    ) -> ER {
        check::code(check::task_id_or_self(tskid).and_then(|()| {
            cpu::interrupts_disabled(|| {
                let tcb = tcb_or_self(tskid);
                if (*tcb).state == TS_NONEXIST {
                    return Err(E_NOEXS);
                }
                (*pk_itsk).stime = (*tcb).stime;
                (*pk_itsk).utime = (*tcb).utime;
                if clr != 0 {
                    (*tcb).stime = 0;
                    (*tcb).utime = 0;
                }
                Ok(E_OK)
            })
        }))
    }
}
