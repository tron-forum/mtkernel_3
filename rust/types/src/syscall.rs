//! System call constants and packets.
//!
//! Mirrors `include/tk/syscall.h`. `tests/abi/abi.py` checks every item here against C.

use core::ffi::c_void;

use crate::*;

/// Its own task specify
pub const TSK_SELF: ID = 0;
/// Specify priority at task startup
pub const TPRI_INI: PRI = 0;
/// Specify highest priority during running
pub const TPRI_RUN: PRI = 0;
/// Program by assembler
pub const TA_ASM: ATR = 0x00000000;
/// Program by high level programming language
pub const TA_HLNG: ATR = 0x00000001;
/// Specify user buffer
pub const TA_USERBUF: ATR = 0x00000020;
/// Use object name
pub const TA_DSNAME: ATR = 0x00000040;
/// Extended attributes
pub const TA_EXTEND: ATR = 0xFFFF0000;
/// Protection level 0
pub const TA_RNG0: ATR = 0x00000000;
/// Protection level 1
pub const TA_RNG1: ATR = 0x00000100;
/// Protection level 2
pub const TA_RNG2: ATR = 0x00000200;
/// Protection level 3
pub const TA_RNG3: ATR = 0x00000300;
/// Use coprocessor (ID=0)
pub const TA_COP0: ATR = 0x00001000;
/// Use coprocessor (ID=1)
pub const TA_COP1: ATR = 0x00002000;
/// Use coprocessor (ID=2)
pub const TA_COP2: ATR = 0x00004000;
/// Use coprocessor (ID=3)
pub const TA_COP3: ATR = 0x00008000;
/// RUN
pub const TTS_RUN: UINT = 0x00000001;
/// READY
pub const TTS_RDY: UINT = 0x00000002;
/// WAIT
pub const TTS_WAI: UINT = 0x00000004;
/// SUSPEND
pub const TTS_SUS: UINT = 0x00000008;
/// WAIT-SUSPEND
pub const TTS_WAS: UINT = 0x0000000c;
/// DORMANT
pub const TTS_DMT: UINT = 0x00000010;
/// Wait disable rejection state
pub const TTS_NODISWAI: UINT = 0x00000080;
/// Wait caused by wakeup wait
pub const TTW_SLP: UW = 0x00000001;
/// Wait caused by task delay
pub const TTW_DLY: UW = 0x00000002;
/// Semaphore wait
pub const TTW_SEM: UW = 0x00000004;
/// Event flag wait
pub const TTW_FLG: UW = 0x00000008;
/// Mail box wait
pub const TTW_MBX: UW = 0x00000040;
/// Mutex wait
pub const TTW_MTX: UW = 0x00000080;
/// Message buffer send wait
pub const TTW_SMBF: UW = 0x00000100;
/// Message buffer receive wait
pub const TTW_RMBF: UW = 0x00000200;
/// Rendezvous call wait
pub const TTW_CAL: UW = 0x00000400;
/// Rendezvous accept wait
pub const TTW_ACP: UW = 0x00000800;
/// Rendezvous end wait
pub const TTW_RDV: UW = 0x00001000;
/// Fixed size memory pool wait
pub const TTW_MPF: UW = 0x00002000;
/// Variable size memory pool wait
pub const TTW_MPL: UW = 0x00004000;
/// Manage wait task by FIFO
pub const TA_TFIFO: ATR = 0x00000000;
/// Manage wait task by priority order
pub const TA_TPRI: ATR = 0x00000001;
/// Give priority to task at head of wait queue
pub const TA_FIRST: ATR = 0x00000000;
/// Give priority to task whose request counts is less
pub const TA_CNT: ATR = 0x00000002;
/// Priority inherited protocol
pub const TA_INHERIT: ATR = 0x00000002;
/// Upper limit priority protocol
pub const TA_CEILING: ATR = 0x00000003;
/// Disable multiple tasks wait
pub const TA_WSGL: ATR = 0x00000000;
/// Enable multiple tasks wait
pub const TA_WMUL: ATR = 0x00000008;
/// AND wait
pub const TWF_ANDW: UINT = 0x00000000;
/// OR wait
pub const TWF_ORW: UINT = 0x00000001;
/// All clear specify
pub const TWF_CLR: UINT = 0x00000010;
/// Only condition bit clear specify
pub const TWF_BITCLR: UINT = 0x00000020;
/// Manage messages by FIFO
pub const TA_MFIFO: ATR = 0x00000000;
/// Manage messages by priority order
pub const TA_MPRI: ATR = 0x00000002;
/// Cycle handler startup
pub const TA_STA: ATR = 0x00000002;
/// Save cycle handler phase
pub const TA_PHS: ATR = 0x00000004;
/// Cycle handler is not operating
pub const TCYC_STP: UINT = 0x00;
/// Cycle handler is operating
pub const TCYC_STA: UINT = 0x01;
/// Alarm handler is not operating
pub const TALM_STP: UINT = 0x00;
/// Alarm handler is operating
pub const TALM_STA: UINT = 0x01;
/// During execution of task part(context)
pub const TSS_TSK: UINT = 0x00;
/// During dispatch disable
pub const TSS_DDSP: UINT = 0x01;
/// During Interrupt disable
pub const TSS_DINT: UINT = 0x02;
/// During execution of task independent part
pub const TSS_INDP: UINT = 0x04;
/// During execution of semi-task part
pub const TSS_QTSK: UINT = 0x08;
/// Transit to suspend state
pub const TPW_DOSUSPEND: UINT = 1;
/// Power-saving mode switch disable
pub const TPW_DISLOWPOW: UINT = 2;
/// Power-saving mode switch enable
pub const TPW_ENALOWPOW: UINT = 3;
/// Device name length
pub const L_DEVNM: usize = 8;
/// P: Write protected
pub const TD_PROTECT: UINT = 0x8000;
/// R: Media remove enabled
pub const TD_REMOVABLE: UINT = 0x4000;
/// K: Device/media type
pub const TD_DEVKIND: UINT = 0x00ff;
/// Device type
pub const TD_DEVTYPE: UINT = 0x00f0;
/// Undefined/Unknown
pub const TDK_UNDEF: ATR = 0x0000;
/// Disk device
pub const TDK_DISK: ATR = 0x0010;
/// Other disks
pub const TDK_DISK_UNDEF: ATR = 0x0010;
/// RAM disk (Use main memory)
pub const TDK_DISK_RAM: ATR = 0x0011;
/// ROM disk (Use main memory)
pub const TDK_DISK_ROM: ATR = 0x0012;
/// Flash ROM, other silicon disks
pub const TDK_DISK_FLA: ATR = 0x0013;
/// Floppy disk
pub const TDK_DISK_FD: ATR = 0x0014;
/// Hard disk
pub const TDK_DISK_HD: ATR = 0x0015;
/// CD-ROM
pub const TDK_DISK_CDROM: ATR = 0x0016;
/// Read only
pub const TD_READ: UINT = 0x0001;
/// Write only
pub const TD_WRITE: UINT = 0x0002;
/// Read and write
pub const TD_UPDATE: UINT = 0x0003;
/// Exclusive
pub const TD_EXCL: UINT = 0x0100;
/// Exclusive write
pub const TD_WEXCL: UINT = 0x0200;
/// Exclusive read
pub const TD_REXCL: UINT = 0x0400;
/// Media eject
pub const TD_EJECT: UINT = 0x0001;
/// Suspend
pub const TD_SUSPEND: UINT = 0x0001;
/// Disable suspend
pub const TD_DISSUS: UINT = 0x0002;
/// Enable suspend
pub const TD_ENASUS: UINT = 0x0003;
/// Get suspend disable request count
pub const TD_CHECK: UINT = 0x0004;
/// Specify forced suspend
pub const TD_FORCE: UINT = 0x8000;
pub const TDN_EVENT: W = -1;
/// R-:Disk information
pub const TDN_DISKINFO: W = -2;
/// R-:Display device specification
pub const TDN_DISPSPEC: W = -3;
/// R-:PC card information
pub const TDN_PCMCIAINFO: W = -4;
/// Every time open/close
pub const TDA_OPENREQ: ATR = 0x0001;
/// Read request
pub const TDC_READ: INT = 1;
/// Write request
pub const TDC_WRITE: INT = 2;
/// Suspend
pub const TDV_SUSPEND: INT = -1;
/// Resume
pub const TDV_RESUME: INT = -2;
/// PC card event (Refer card manager)
pub const TDV_CARDEVT: INT = 1;
/// USB event     (Refer USB manager)
pub const TDV_USBEVT: INT = 2;
pub const TDE_unknown: TDEvtTyp = 0;
pub const TDE_MOUNT: TDEvtTyp = 0x01;
pub const TDE_EJECT: TDEvtTyp = 0x02;
pub const TDE_ILLMOUNT: TDEvtTyp = 0x03;
pub const TDE_ILLEJECT: TDEvtTyp = 0x04;
pub const TDE_REMOUNT: TDEvtTyp = 0x05;
pub const TDE_CARDBATLOW: TDEvtTyp = 0x06;
pub const TDE_CARDBATFAIL: TDEvtTyp = 0x07;
pub const TDE_REQEJECT: TDEvtTyp = 0x08;
pub const TDE_PDBUT: TDEvtTyp = 0x11;
pub const TDE_PDMOVE: TDEvtTyp = 0x12;
pub const TDE_PDSTATE: TDEvtTyp = 0x13;
pub const TDE_PDEXT: TDEvtTyp = 0x14;
pub const TDE_KEYDOWN: TDEvtTyp = 0x21;
pub const TDE_KEYUP: TDEvtTyp = 0x22;
pub const TDE_KEYMETA: TDEvtTyp = 0x23;
pub const TDE_POWEROFF: TDEvtTyp = 0x31;
pub const TDE_POWERLOW: TDEvtTyp = 0x32;
pub const TDE_POWERFAIL: TDEvtTyp = 0x33;
pub const TDE_POWERSUS: TDEvtTyp = 0x34;
pub const TDE_POWERUPTM: TDEvtTyp = 0x35;
pub const TDE_CKPWON: TDEvtTyp = 0x41;
/// No special attributes indicated
pub const TA_NULL: ATR = 0;
/// Polling
pub const TMO_POL: TMO = 0;
/// Permanent wait
pub const TMO_FEVR: TMO = -1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CTSK {
    pub exinf: *mut c_void,
    pub tskatr: ATR,
    pub task: FP,
    pub itskpri: PRI,
    pub stksz: SZ,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    pub bufptr: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RTSK {
    pub exinf: *mut c_void,
    pub tskpri: PRI,
    pub tskbpri: PRI,
    pub tskstat: UINT,
    pub tskwait: UW,
    pub wid: ID,
    pub wupcnt: INT,
    pub suscnt: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CSEM {
    pub exinf: *mut c_void,
    pub sematr: ATR,
    pub isemcnt: INT,
    pub maxsem: INT,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSEM {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub semcnt: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMTX {
    pub exinf: *mut c_void,
    pub mtxatr: ATR,
    pub ceilpri: PRI,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMTX {
    pub exinf: *mut c_void,
    pub htsk: ID,
    pub wtsk: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CFLG {
    pub exinf: *mut c_void,
    pub flgatr: ATR,
    pub iflgptn: UINT,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RFLG {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub flgptn: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMBX {
    pub exinf: *mut c_void,
    pub mbxatr: ATR,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_MSG {
    pub msgque: [*mut c_void; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_MSG_PRI {
    pub msgque: T_MSG,
    pub msgpri: PRI,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMBX {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub pk_msg: *mut T_MSG,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMBF {
    pub exinf: *mut c_void,
    pub mbfatr: ATR,
    pub bufsz: SZ,
    pub maxmsz: INT,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    pub bufptr: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMBF {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub stsk: ID,
    pub msgsz: INT,
    pub frbufsz: SZ,
    pub maxmsz: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CPOR {
    pub exinf: *mut c_void,
    pub poratr: ATR,
    pub maxcmsz: INT,
    pub maxrmsz: INT,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RPOR {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub atsk: ID,
    pub maxcmsz: INT,
    pub maxrmsz: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DINT {
    pub intatr: ATR,
    pub inthdr: FP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMPL {
    pub exinf: *mut c_void,
    pub mplatr: ATR,
    pub mplsz: SZ,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    pub bufptr: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMPL {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub frsz: SZ,
    pub maxsz: SZ,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CMPF {
    pub exinf: *mut c_void,
    pub mpfatr: ATR,
    pub mpfcnt: SZ,
    pub blfsz: SZ,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
    pub bufptr: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RMPF {
    pub exinf: *mut c_void,
    pub wtsk: ID,
    pub frbcnt: SZ,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CCYC {
    pub exinf: *mut c_void,
    pub cycatr: ATR,
    pub cychdr: FP,
    pub cyctim: RELTIM,
    pub cycphs: RELTIM,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RCYC {
    pub exinf: *mut c_void,
    pub lfttim: RELTIM,
    pub cycstat: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_CALM {
    pub exinf: *mut c_void,
    pub almatr: ATR,
    pub almhdr: FP,
    #[cfg(use_object_name)]
    pub dsname: [UB; OBJECT_NAME_LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RALM {
    pub exinf: *mut c_void,
    pub lfttim: RELTIM,
    pub almstat: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RVER {
    pub maker: UH,
    pub prid: UH,
    pub spver: UH,
    pub prver: UH,
    pub prno: [UH; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSYS {
    pub sysstat: UINT,
    pub runtskid: ID,
    pub schedtskid: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DSSY {
    pub ssyatr: ATR,
    pub ssypri: PRI,
    pub svchdr: FP,
    pub breakfn: FP,
    pub eventfn: FP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RSSY {
    pub ssypri: PRI,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_RDEV {
    pub devatr: ATR,
    pub blksz: W,
    pub nsub: INT,
    pub subno: INT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_LDEV {
    pub devatr: ATR,
    pub blksz: W,
    pub nsub: INT,
    pub devnm: [UB; L_DEVNM],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVEVT {
    pub evttyp: TDEvtTyp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVEVT_ID {
    pub evttyp: TDEvtTyp,
    pub devid: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DDEV {
    pub exinf: *mut c_void,
    pub drvatr: ATR,
    pub devatr: ATR,
    pub nsub: INT,
    pub blksz: W,
    pub openfn: FP,
    pub closefn: FP,
    pub execfn: FP,
    pub waitfn: FP,
    pub abortfn: FP,
    pub eventfn: FP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_IDEV {
    pub evtmbfid: ID,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct T_DEVREQ {
    pub next: *mut T_DEVREQ,
    pub exinf: *mut c_void,
    pub devid: ID,
    /// C bit fields `cmd:4` (signed) and `abort:1`
    pub cmd_abort: UINT,
    pub start: W,
    pub size: W,
    pub buf: *mut c_void,
    pub asize: W,
    pub error: ER,
}

impl T_DEVREQ {
    /// The request command, `TDC_*` or a driver's own.
    pub fn cmd(&self) -> INT {
        ((self.cmd_abort << 28) as INT) >> 28
    }
    pub fn set_cmd(&mut self, cmd: INT) {
        self.cmd_abort = self.cmd_abort & !0xf | (cmd as UINT & 0xf);
    }
    /// True while an abort request is running.
    pub fn abort(&self) -> bool {
        self.cmd_abort & 0x10 != 0
    }
    pub fn set_abort(&mut self, abort: bool) {
        self.cmd_abort = self.cmd_abort & !0x10 | ((abort as UINT) << 4);
    }
}
