//! Task control (was `kernel/tkernel/task.c`).
//!
//! # Safety
//! The C callers pass valid task control blocks, with interrupts disabled.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]
// The C names, which the remaining C code uses
#![allow(non_upper_case_globals)]

use core::mem::MaybeUninit;
use core::ptr;
use trs_types::{
    CNF_MAX_TSKID, DDS_ENABLE, ER, E_OK, E_SYS, INT, KLOCKED, KLOCKWAIT, QUEUE, RDYQUE, TCB,
    TS_DORMANT, TS_NONEXIST, TS_READY, TS_WAIT, UB,
};

use crate::cpu::{self, KernelCell};
use crate::{queue, ready_queue};

const NUM_TSKID: usize = CNF_MAX_TSKID as usize;

/// `DDS_*`: whether task dispatching is disabled.
#[no_mangle]
pub static knl_dispatch_disabled: KernelCell<INT> = KernelCell::new(0);

/// The task in execution.
#[no_mangle]
pub static knl_ctxtsk: KernelCell<*mut TCB> = KernelCell::new(ptr::null_mut());

/// The task that should be executing.
#[no_mangle]
pub static knl_schedtsk: KernelCell<*mut TCB> = KernelCell::new(ptr::null_mut());

#[no_mangle]
pub static knl_ready_queue: KernelCell<MaybeUninit<RDYQUE>> =
    KernelCell::new(MaybeUninit::zeroed());

#[no_mangle]
pub static knl_tcb_table: KernelCell<MaybeUninit<[TCB; NUM_TSKID]>> =
    KernelCell::new(MaybeUninit::zeroed());

/// The task control blocks that are not in use.
#[no_mangle]
pub static knl_free_tcb: KernelCell<MaybeUninit<QUEUE>> = KernelCell::new(MaybeUninit::zeroed());

pub(crate) fn ready_queue() -> *mut RDYQUE {
    knl_ready_queue.get().cast()
}

/// Set up the task state and put every TCB on the free queue.
#[no_mangle]
pub unsafe extern "C" fn knl_task_initialize() -> ER {
    if NUM_TSKID < 1 {
        return E_SYS;
    }

    *knl_ctxtsk.get() = ptr::null_mut();
    *knl_schedtsk.get() = ptr::null_mut();
    ready_queue::initialize(ready_queue());
    *knl_dispatch_disabled.get() = DDS_ENABLE;

    let free: *mut QUEUE = knl_free_tcb.get().cast();
    queue::init(free);
    let table: *mut TCB = knl_tcb_table.get().cast();
    for i in 0..NUM_TSKID {
        let tcb = table.add(i);
        // Task IDs start at 1
        let tskid = i as INT + 1;
        (*tcb).tskid = tskid;
        (*tcb).state = TS_NONEXIST;
        #[cfg(all(use_legacy_api, use_rendezvous))]
        {
            (*tcb).wrdvno = tskid as _;
        }
        queue::insert(&raw mut (*tcb).tskque, free);
    }
    E_OK
}

/// Reset a task to DORMANT, ready to be started.
#[no_mangle]
pub unsafe extern "C" fn knl_make_dormant(tcb: *mut TCB) {
    (*tcb).state = TS_DORMANT;
    (*tcb).bpriority = (*tcb).ipriority;
    (*tcb).priority = (*tcb).ipriority;
    (*tcb).sysmode = (*tcb).isysmode.into();
    (*tcb).wupcnt = 0;
    (*tcb).suscnt = 0;
    (*tcb).klock &= !(KLOCKWAIT | KLOCKED);
    #[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
    {
        (*tcb).stime = 0;
        (*tcb).utime = 0;
    }
    (*tcb).wercd = ptr::null_mut();
    #[cfg(use_mutex)]
    {
        (*tcb).mtxlist = ptr::null_mut();
    }
    cpu::setup_context(tcb);
}

/// Make the task READY, and the one to run if its priority is the highest.
#[no_mangle]
pub unsafe extern "C" fn knl_make_ready(tcb: *mut TCB) {
    (*tcb).state = TS_READY;
    if ready_queue::insert(ready_queue(), tcb) {
        *knl_schedtsk.get() = tcb;
    }
}

/// Take a READY task out of the ready queue. The caller sets its new state.
#[no_mangle]
pub unsafe extern "C" fn knl_make_non_ready(tcb: *mut TCB) {
    ready_queue::delete(ready_queue(), tcb);
    if *knl_schedtsk.get() == tcb {
        *knl_schedtsk.get() = ready_queue::top(ready_queue());
    }
}

unsafe fn reschedule() {
    *knl_schedtsk.get() = ready_queue::top(ready_queue());
}

#[no_mangle]
pub unsafe extern "C" fn knl_change_task_priority(tcb: *mut TCB, priority: INT) {
    if (*tcb).state == TS_READY {
        // The queue is found by the priority, so take the task out first
        ready_queue::delete(ready_queue(), tcb);
        (*tcb).priority = priority as UB;
        ready_queue::insert(ready_queue(), tcb);
        reschedule();
    } else {
        let old = INT::from((*tcb).priority);
        (*tcb).priority = priority as UB;
        if (*tcb).state & TS_WAIT != 0 {
            if let Some(hook) = (*(*tcb).wspec).chg_pri_hook {
                hook(tcb, old);
            }
        }
    }
}

/// Move the first task of `priority` behind the others of that priority.
#[no_mangle]
pub unsafe extern "C" fn knl_rotate_ready_queue(priority: INT) {
    ready_queue::rotate(ready_queue(), priority);
    reschedule();
}

/// The same, for the priority of the task to run.
#[no_mangle]
pub unsafe extern "C" fn knl_rotate_ready_queue_run() {
    if !(*knl_schedtsk.get()).is_null() {
        let priority = (*ready_queue()).top_priority;
        ready_queue::rotate(ready_queue(), priority);
        reschedule();
    }
}

/// Debugger support: list the tasks that are ready at `pri`.
#[cfg(all(use_dbgspt, use_func_td_rdy_que))]
#[no_mangle]
pub unsafe extern "C" fn td_rdy_que(
    pri: trs_types::PRI,
    list: *mut trs_types::ID,
    nent: INT,
) -> INT {
    #[cfg(chk_par)]
    if !(1..=trs_types::CNF_MAX_TSKPRI).contains(&pri) {
        return trs_types::E_PAR;
    }
    cpu::interrupts_disabled(|| {
        let head = &raw mut (*ready_queue()).tskque[(pri - 1) as usize];
        let mut q = (*head).next;
        let mut n = 0;
        while q != head {
            if n < nent {
                *list.add(n as usize) = (*q.cast::<TCB>()).tskid;
            }
            n += 1;
            q = (*q).next;
        }
        n
    })
}
