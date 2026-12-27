//! Bit strings (was `kernel/tstdlib/bitop.c`). The kernel uses them for the
//! ready queue's bitmap when there are more than 32 priorities.
//!
//! # Safety
//! `base` must point to a bit string that holds every bit the call reaches.
//! Negative offsets and widths are rejected.

use core::ffi::c_void;
use trs_types::W;

/// Bit `offset` within its byte.
fn mask(offset: u32) -> u8 {
    if cfg!(target_endian = "big") {
        0x80 >> (offset & 7)
    } else {
        0x01 << (offset & 7)
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_bitset(base: *mut c_void, offset: W) {
    if offset >= 0 {
        *base.cast::<u8>().add(offset as usize / 8) |= mask(offset as u32);
    }
}

#[no_mangle]
pub unsafe extern "C" fn knl_bitclr(base: *mut c_void, offset: W) {
    if offset >= 0 {
        *base.cast::<u8>().add(offset as usize / 8) &= !mask(offset as u32);
    }
}

/// How far from `offset` the first set bit is, or -1 if none of the `width`
/// bits from there is set.
///
/// The C version looped forever when the first byte had bits set only before
/// `offset`; this one carries on with the next byte.
#[no_mangle]
pub unsafe extern "C" fn knl_bitsearch1(base: *const c_void, offset: W, width: W) -> W {
    if offset < 0 || width < 0 {
        return -1;
    }
    let (start, width) = (offset as u32, width as u32);
    let mut position = 0;
    while position < width {
        let bit = start + position;
        let byte = *base.cast::<u8>().add(bit as usize / 8);
        if byte == 0 {
            position += 8 - (bit & 7);
        } else if byte & mask(bit) != 0 {
            return position as W;
        } else {
            position += 1;
        }
    }
    -1
}
