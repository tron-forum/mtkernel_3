//! Power management (was `kernel/tkernel/power.c`).
//!
//! # Safety
//! Only applications and the kernel call this, in privileged mode.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]
// The C name, which the dispatchers use
#![allow(non_upper_case_globals)]

use crate::cpu::KernelCell;

/// While above 0, the dispatcher does not call `low_pow()` when idle.
#[no_mangle]
pub static knl_lowpow_discnt: KernelCell<trs_types::UINT> = KernelCell::new(0);

/// The most times that low-power mode can be disabled (`LOWPOW_LIMIT`).
#[cfg(use_lowpower)]
const LOWPOW_LIMIT: trs_types::UINT = 0x7fff;

/// Suspend the system, or disable and enable the low-power mode used when idle.
#[cfg(use_lowpower)]
#[no_mangle]
pub unsafe extern "C" fn tk_set_pow(pwmode: trs_types::UINT) -> trs_types::ER {
    crate::check::code(set_power(pwmode))
}

#[cfg(use_lowpower)]
unsafe fn set_power(pwmode: trs_types::UINT) -> Result<trs_types::ER, trs_types::ER> {
    use trs_types::{E_OBJ, E_OK, E_PAR, E_QOVR, TPW_DISLOWPOW, TPW_DOSUSPEND, TPW_ENALOWPOW};

    extern "C" {
        /// Suspend until something wakes the board.
        fn off_pow();
    }

    crate::check::in_task()?;
    crate::cpu::critical_section(|| {
        let count = knl_lowpow_discnt.get();
        match pwmode {
            TPW_DOSUSPEND => off_pow(),
            TPW_DISLOWPOW if *count >= LOWPOW_LIMIT => return Err(E_QOVR),
            TPW_DISLOWPOW => *count += 1,
            TPW_ENALOWPOW if *count == 0 => return Err(E_OBJ),
            TPW_ENALOWPOW => *count -= 1,
            _ => return Err(E_PAR),
        }
        Ok(E_OK)
    })
}
