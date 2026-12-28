//! The kernel's standard library.

// The safety rules are the same for every function, so each module states them
#![allow(clippy::missing_safety_doc)]

mod bitop;
mod string;

pub use bitop::*;
pub use string::*;
