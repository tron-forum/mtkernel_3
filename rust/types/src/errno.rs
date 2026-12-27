//! Error codes.
//!
//! Mirrors `include/tk/errno.h`. `tests/abi/abi.py` checks every item here against C.

use crate::ER;

/// Completed successfully
pub const E_OK: ER = 0;
/// System error
pub const E_SYS: ER = -5;
/// Coprocessor disable
pub const E_NOCOP: ER = -6;
/// Unsupported function
pub const E_NOSPT: ER = -9;
/// Reserved function code number
pub const E_RSFN: ER = -10;
/// Reserved attribute
pub const E_RSATR: ER = -11;
/// Parameter error
pub const E_PAR: ER = -17;
/// Incorrect ID number
pub const E_ID: ER = -18;
/// Context error
pub const E_CTX: ER = -25;
/// Inaccessible memory/access violation
pub const E_MACV: ER = -26;
/// Object access violation
pub const E_OACV: ER = -27;
/// Incorrect system call use
pub const E_ILUSE: ER = -28;
/// Insufficient memory
pub const E_NOMEM: ER = -33;
/// Exceed system limits
pub const E_LIMIT: ER = -34;
/// Incorrect object state
pub const E_OBJ: ER = -41;
/// Object does not exist
pub const E_NOEXS: ER = -42;
/// Queuing overflow
pub const E_QOVR: ER = -43;
/// Forcibly release wait state
pub const E_RLWAI: ER = -49;
/// Polling fail/time out
pub const E_TMOUT: ER = -50;
/// Waited object was deleted
pub const E_DLT: ER = -51;
/// Release wait caused by wait disable
pub const E_DISWAI: ER = -52;
/// Output/input error
pub const E_IO: ER = -57;
/// No media
pub const E_NOMDA: ER = -58;
/// Busy state
pub const E_BUSY: ER = -65;
/// Aborted
pub const E_ABORT: ER = -66;
/// Write protected
pub const E_RONLY: ER = -67;
