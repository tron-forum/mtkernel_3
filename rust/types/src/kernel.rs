//! Kernel structures shared between C, assembly and Rust.
//!
//! Mirrors `kernel/knlinc/kernel.h` and `kernel/tkernel/{winfo,timer}.h`. `tests/abi/abi.py` checks every item here against C.

use core::ffi::c_void;

use crate::*;

pub const DDS_ENABLE: INT = 0;
/// set with implicit process
pub const DDS_DISABLE_IMPLICIT: INT = 1;
/// set by tk_dis_dsp()
pub const DDS_DISABLE: INT = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_SEM {
    pub cnt: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_FLG {
    pub waiptn: UINT,
    pub wfmode: UINT,
    pub p_flgptn: *mut UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_MBX {
    pub ppk_msg: *mut *mut T_MSG,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_RMBF {
    pub msg: *mut c_void,
    pub p_msgsz: *mut INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_SMBF {
    pub msg: *const c_void,
    pub msgsz: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_CAL {
    pub calptn: UINT,
    pub msg: *mut c_void,
    pub cmsgsz: INT,
    pub p_rmsgsz: *mut INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_ACP {
    pub acpptn: UINT,
    pub msg: *mut c_void,
    pub p_rdvno: *mut RNO,
    pub p_cmsgsz: *mut INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_RDV {
    pub rdvno: RNO,
    pub msg: *mut c_void,
    pub maxrmsz: INT,
    pub p_rmsgsz: *mut INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_MPL {
    pub blksz: W,
    pub p_blk: *mut *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINFO_MPF {
    pub p_blf: *mut *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WSPEC {
    pub tskwait: UW,
    /// Called when a waiting task's priority changes
    pub chg_pri_hook: Option<unsafe extern "C" fn(*mut TCB, INT)>,
    /// Called when a task's wait is released
    pub rel_wai_hook: Option<unsafe extern "C" fn(*mut TCB)>,
}

/// Wait information in a task control block.
#[repr(C)]
#[derive(Clone, Copy)]
pub union WINFO {
    #[cfg(use_semaphore)]
    pub sem: WINFO_SEM,
    #[cfg(use_eventflag)]
    pub flg: WINFO_FLG,
    #[cfg(use_mailbox)]
    pub mbx: WINFO_MBX,
    #[cfg(use_messagebuffer)]
    pub rmbf: WINFO_RMBF,
    #[cfg(use_messagebuffer)]
    pub smbf: WINFO_SMBF,
    #[cfg(all(use_legacy_api, use_rendezvous))]
    pub cal: WINFO_CAL,
    #[cfg(all(use_legacy_api, use_rendezvous))]
    pub acp: WINFO_ACP,
    #[cfg(all(use_legacy_api, use_rendezvous))]
    pub rdv: WINFO_RDV,
    #[cfg(use_memorypool)]
    pub mpl: WINFO_MPL,
    #[cfg(use_fix_memorypool)]
    pub mpf: WINFO_MPF,
}

/// Doubly linked queue (`include/sys/queue.h`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QUEUE {
    pub next: *mut QUEUE,
    pub prev: *mut QUEUE,
}

/// Absolute time: the lower 32 bits of `SYSTIM`.
pub type ABSTIM = UW;
pub type CBACK = Option<unsafe extern "C" fn(*mut c_void)>;

/// Timer event block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TMEB {
    pub queue: QUEUE,
    pub time: ABSTIM,
    pub callback: CBACK,
    pub arg: *mut c_void,
}

/// Task context block, the same on both processors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTXB {
    /// System stack pointer
    pub ssp: *mut c_void,
}

/// Task control block. The C name of the type is `TCB`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TCB {
    pub tskque: QUEUE,
    pub tskid: ID,
    pub exinf: *mut c_void,
    pub tskatr: ATR,
    pub task: FP,
    pub tskctxb: CTXB,
    pub sstksz: W,
    pub isysmode: B,
    pub sysmode: H,
    pub ipriority: UB,
    pub bpriority: UB,
    pub priority: UB,
    pub state: UB,
    /// C bit fields `klockwait:1` and `klocked:1`
    pub klock: UINT,
    pub wspec: *const WSPEC,
    pub wid: ID,
    pub wupcnt: INT,
    pub suscnt: INT,
    pub wercd: *mut ER,
    pub winfo: WINFO,
    pub wtmeb: TMEB,
    pub isstack: *mut c_void,
    #[cfg(all(use_legacy_api, use_rendezvous))]
    pub wrdvno: RNO,
    #[cfg(use_mutex)]
    pub mtxlist: *mut c_void,
    #[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
    pub stime: UW,
    #[cfg(all(use_dbgspt, use_func_td_inf_tsk))]
    pub utime: UW,
    #[cfg(use_object_name)]
    pub name: [UB; OBJECT_NAME_LENGTH as usize],
}

/// Bits of `TCB::klock`.
pub const KLOCKWAIT: UINT = 1;
pub const KLOCKED: UINT = 2;

/// Task states (`kernel/tkernel/task.h`), as held in `TCB::state`.
pub const TS_NONEXIST: UB = 0;
pub const TS_READY: UB = 1;
pub const TS_WAIT: UB = 2;
pub const TS_SUSPEND: UB = 4;
pub const TS_WAITSUS: UB = 6;
pub const TS_DORMANT: UB = 8;

/// Ready queue (`kernel/tkernel/ready_queue.h`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RDYQUE {
    /// Highest priority in the queue, or the number of priorities if empty
    pub top_priority: INT,
    pub tskque: [QUEUE; CNF_MAX_TSKPRI as usize],
    /// Always null: what an empty queue reads as
    pub null: *mut TCB,
    pub bitmap: [UINT; (CNF_MAX_TSKPRI as usize).div_ceil(32)],
    /// The READY task holding a kernel lock
    pub klocktsk: *mut TCB,
}

/// The common head of the control blocks (`kernel/tkernel/wait.h`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCB {
    pub wait_queue: QUEUE,
    pub objid: ID,
    pub exinf: *mut c_void,
    pub objatr: ATR,
}

/// Kernel object lock (`kernel/tkernel/klock.h`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OBJLOCK {
    pub wtskq: QUEUE,
}
