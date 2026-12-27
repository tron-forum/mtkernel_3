//! Basic data types.
//!
//! Mirrors `include/tk/typedef.h`. `tests/abi/abi.py` checks them against C.

pub type B = i8;
pub type H = i16;
pub type W = i32;
pub type D = i64;
pub type UB = u8;
pub type UH = u16;
pub type UW = u32;
pub type UD = u64;
pub type VB = i8;
pub type VH = i16;
pub type VW = i32;
pub type VD = i64;

/// `int` is 32 bits on every target.
pub type INT = i32;
pub type UINT = u32;

pub type SZ = W;
pub type ID = INT;
pub type MSEC = W;
pub type FP = Option<unsafe extern "C" fn()>;
pub type FUNCP = Option<unsafe extern "C" fn() -> INT>;
pub type BOOL = UINT;
pub type FN = INT;
pub type RNO = INT;
pub type ATR = UW;
pub type ER = INT;
pub type PRI = INT;
pub type TMO = W;
pub type RELTIM = UW;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

/// System time.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SYSTIM {
    /// Upper 32 bits
    pub hi: W,
    /// Lower 32 bits
    pub lo: UW,
}

/// System time as one number.
pub type SYSTIM_U = D;

/// The C `enum` of device event types. The Arm bare-metal ABI gives an enum
/// the smallest size that holds it; the RISC-V one makes it an `int`.
#[cfg(target_arch = "arm")]
pub type TDEvtTyp = u8;
#[cfg(not(target_arch = "arm"))]
pub type TDEvtTyp = u32;
