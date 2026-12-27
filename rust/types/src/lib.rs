//! What C and Rust must agree on: types, error codes, constants, structure
//! layouts and the configuration. The names are the C names.

#![no_std]
// The names are those of the C headers and the specification
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

#[cfg(feature = "abi-check")]
mod abi_check {
    // The generated table names this crate as other crates would
    use crate as trs_types;
    include!(env!("TRS_ABI_RS"));
}
mod arch;
mod dbgspt;
mod errno;
mod kernel;
mod primitive;
mod syscall;
mod syslib;

/// The options of `config/config.h` and `config/config_func.h`. Numbers are
/// constants here; `USE_*` and `CHK_*` switches are also `cfg` flags.
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

pub use arch::*;
pub use config::*;
pub use dbgspt::*;
pub use errno::*;
pub use kernel::*;
pub use primitive::*;
pub use syscall::*;
pub use syslib::*;
