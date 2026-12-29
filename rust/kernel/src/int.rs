//! Interrupt handler management (was `kernel/tkernel/int.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, FP, INT, T_DINT, UINT};

/// Number of interrupt vectors (`include/sys/.../sysdef.h`).
#[cfg(all(not(use_static_ivt), target_arch = "arm"))]
const N_INTVEC: UINT = 82;
#[cfg(all(not(use_static_ivt), target_arch = "riscv32"))]
const N_INTVEC: UINT = 77;

extern "C" {
    #[cfg(not(use_static_ivt))]
    fn knl_define_inthdr(intno: INT, intatr: trs_types::ATR, inthdr: FP) -> ER;
    fn knl_return_inthdr();
}

#[cfg(use_static_ivt)]
#[no_mangle]
pub unsafe extern "C" fn tk_def_int(_intno: UINT, _pk_dint: *const T_DINT) -> ER {
    trs_types::E_NOSPT
}

/// Define the handler of an interrupt, or with a null packet remove it.
#[cfg(not(use_static_ivt))]
#[no_mangle]
pub unsafe extern "C" fn tk_def_int(intno: UINT, pk_dint: *const T_DINT) -> ER {
    crate::check::code(define(intno, pk_dint.as_ref()))
}

#[cfg(not(use_static_ivt))]
unsafe fn define(intno: UINT, packet: Option<&T_DINT>) -> Result<ER, ER> {
    use crate::check;

    check::par(intno < N_INTVEC)?;
    let (intatr, inthdr) = match packet {
        Some(packet) => {
            check::attributes(packet.intatr, trs_types::TA_HLNG | trs_types::TA_ASM)?;
            (packet.intatr, packet.inthdr)
        }
        None => (0, None),
    };
    Ok(crate::cpu::critical_section(|| {
        knl_define_inthdr(intno as INT, intatr, inthdr)
    }))
}

#[no_mangle]
pub unsafe extern "C" fn tk_ret_int() {
    knl_return_inthdr();
}
