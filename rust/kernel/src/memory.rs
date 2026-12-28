//! The memory allocator (was `kernel/tkernel/memory.c`): the kernel's own
//! (`knl_Imalloc`), and the parts that variable-size memory pools share.
//!
//! An arena is divided into areas, each starting with a `QUEUE` header that
//! links the areas in address order. The low bit of its back link marks an
//! area in use. A free area's first two `QUEUE`-sized slots link it into the
//! free list, which is ordered by size:
//!
//! - slot 0 is on the list if the area is the first of its size, and has a
//!   null `next` if it is not;
//! - slot 1 chains the other areas of that size. In the first one, its `prev`
//!   holds the size.
//!
//! # Safety
//! Pointers must be into a well-formed arena, with interrupts disabled. A
//! pointer given to `knl_Ifree` must come from the allocator and be in use.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::mem::size_of;
use trs_types::{QUEUE, UW, W};

use crate::queue;

/// The unit that sizes are rounded to.
const UNIT: W = size_of::<QUEUE>() as W;
/// The smallest area that can be free: it needs the two slots.
const MIN_FRAGMENT: W = 2 * UNIT;
/// The smallest remainder worth splitting off: a header and the two slots.
pub(crate) const MIN_SPLIT: W = MIN_FRAGMENT + UNIT;
/// The largest request.
pub(crate) const MAX_ALLOCATE: W = W::MAX & !(UNIT - 1);
const IN_USE: usize = 1;

/// An allocator's control data (`IMACB`).
#[repr(C)]
pub(crate) struct Arena {
    /// Size in bytes
    pub size: W,
    /// All areas, in address order
    pub areas: QUEUE,
    /// Free areas, smallest first
    pub free: QUEUE,
}

/// Round a request up to what can be allocated.
pub(crate) fn round_size(size: W) -> W {
    let unit = UNIT as UW;
    ((size.max(MIN_FRAGMENT) as UW).wrapping_add(unit - 1) & !(unit - 1)) as W
}

pub(crate) unsafe fn in_use(area: *const QUEUE) -> bool {
    (*area).prev as usize & IN_USE != 0
}

pub(crate) unsafe fn set_in_use(area: *mut QUEUE) {
    (*area).prev = ((*area).prev as usize | IN_USE) as *mut QUEUE;
}

pub(crate) unsafe fn clear_in_use(area: *mut QUEUE) {
    (*area).prev = ((*area).prev as usize & !IN_USE) as *mut QUEUE;
}

/// The bytes from `from` up to `to`.
pub(crate) unsafe fn distance(from: *const QUEUE, to: *const QUEUE) -> W {
    to.cast::<u8>().offset_from(from.cast::<u8>()) as W
}

/// The bytes that follow an area's header.
unsafe fn area_size(area: *mut QUEUE) -> W {
    distance(area.add(1), (*area).next)
}

/// The size of the free area listed at `entry`, the first of its size.
pub(crate) unsafe fn free_size(entry: *const QUEUE) -> W {
    (*entry.add(1)).prev as usize as W
}

/// Find a free area of at least `size` bytes, or return the list head. Large
/// requests are looked for from the large end.
pub(crate) unsafe fn search(arena: *mut Arena, size: W) -> *mut QUEUE {
    let head = &raw mut (*arena).free;
    let mut q = head;
    if size > (*arena).size / 4 {
        let mut found = 0;
        loop {
            q = (*q).prev;
            if q == head {
                break;
            }
            found = free_size(q);
            if found <= size {
                return if found < size { (*q).next } else { q };
            }
        }
        if found >= size {
            (*q).next
        } else {
            q
        }
    } else {
        loop {
            q = (*q).next;
            if q == head || free_size(q) >= size {
                return q;
            }
        }
    }
}

/// Put the free memory at `entry`, `size` bytes of it, on the free list.
pub(crate) unsafe fn list_free(arena: *mut Arena, entry: *mut QUEUE, size: W) {
    let found = search(arena, size);
    if found != &raw mut (*arena).free && free_size(found) == size {
        // Chain it behind the first area of this size
        let slot = entry.add(1);
        let first = found.add(1);
        (*slot).next = (*first).next;
        (*first).next = slot;
        (*slot).prev = first;
        if !(*slot).next.is_null() {
            (*(*slot).next).prev = slot;
        }
        (*entry).next = core::ptr::null_mut();
    } else {
        queue::insert(entry, found);
        (*entry.add(1)).next = core::ptr::null_mut();
        (*entry.add(1)).prev = size as usize as *mut QUEUE;
    }
}

/// Mark an area free and list it.
pub(crate) unsafe fn free_area(arena: *mut Arena, area: *mut QUEUE) {
    let size = area_size(area);
    clear_in_use(area);
    list_free(arena, area.add(1), size);
}

/// Take the free area listed at `entry` off the free list.
pub(crate) unsafe fn unlist_free(entry: *mut QUEUE) {
    let slot = entry.add(1);
    if (*entry).next.is_null() {
        // A chained one
        (*(*slot).prev).next = (*slot).next;
        if !(*slot).next.is_null() {
            (*(*slot).next).prev = (*slot).prev;
        }
    } else {
        if !(*slot).next.is_null() {
            // The next of the same size takes its place
            queue::insert((*slot).next.sub(1), entry);
            (*(*slot).next).prev = (*slot).prev;
        }
        queue::remove(entry);
    }
}

/// Link a new area in after `before`.
pub(crate) unsafe fn insert_area(before: *mut QUEUE, area: *mut QUEUE) {
    (*area).prev = before;
    (*area).next = (*before).next;
    set_back_link((*before).next, area);
    (*before).next = area;
}

/// Unlink an area, merging its memory into the one before.
pub(crate) unsafe fn remove_area(area: *mut QUEUE) {
    let before = ((*area).prev as usize & !IN_USE) as *mut QUEUE;
    (*before).next = (*area).next;
    set_back_link((*area).next, before);
}

/// Change where an area links back to, keeping its in-use mark.
unsafe fn set_back_link(area: *mut QUEUE, to: *mut QUEUE) {
    (*area).prev = ((*area).prev as usize & IN_USE | to as usize) as *mut QUEUE;
}

#[cfg(use_imalloc)]
pub use imalloc::{knl_Icalloc, knl_Ifree, knl_Imalloc, knl_Irealloc, knl_init_Imalloc};

/// The kernel's allocator, over the memory the board leaves free.
#[cfg(use_imalloc)]
mod imalloc {
    use super::*;
    use core::ffi::c_void;
    use core::ptr::{self, addr_of_mut};
    use trs_types::{ER, E_OK, SZ};

    use crate::cpu::{interrupts_disabled, KernelCell};
    use crate::tstdlib::{knl_memcpy, knl_memset};

    extern "C" {
        /// Set by the board's start-up
        static mut knl_lowmem_top: *mut u8;
        static mut knl_lowmem_limit: *mut u8;
    }

    static ARENA: KernelCell<*mut Arena> = KernelCell::new(ptr::null_mut());

    #[no_mangle]
    pub unsafe extern "C" fn knl_init_Imalloc() -> ER {
        let align = |address: usize, to: usize| (address + (to - 1)) & !(to - 1);

        let start = align(addr_of_mut!(knl_lowmem_top).read() as usize, 4);
        let arena = start as *mut Arena;
        let base = align(start + size_of::<Arena>(), 8);
        let limit = addr_of_mut!(knl_lowmem_limit).read();
        (*arena).size = (limit as usize - base) as W - 2 * UNIT;
        // All of it belongs to the allocator now
        addr_of_mut!(knl_lowmem_top).write(limit);
        *ARENA.get() = arena;

        queue::init(&raw mut (*arena).areas);
        queue::init(&raw mut (*arena).free);
        // One free area, and an empty one in use to end the list
        let first = base as *mut QUEUE;
        let end = (base as *mut u8)
            .add((*arena).size as usize)
            .cast::<QUEUE>()
            .add(1);
        insert_area(&raw mut (*arena).areas, end);
        insert_area(&raw mut (*arena).areas, first);
        set_in_use(end);
        set_in_use(&raw mut (*arena).areas);
        free_area(arena, first);
        E_OK
    }

    #[no_mangle]
    pub unsafe extern "C" fn knl_Imalloc(size: SZ) -> *mut c_void {
        // A larger size would overflow when rounded up
        if size <= 0 || size as W > MAX_ALLOCATE {
            return ptr::null_mut();
        }
        let size = round_size(size as W);
        interrupts_disabled(|| {
            let arena = *ARENA.get();
            let entry = search(arena, size);
            if entry == &raw mut (*arena).free {
                return ptr::null_mut();
            }
            unlist_free(entry);
            let area = entry.sub(1);
            if free_size(entry) - size >= MIN_SPLIT {
                let rest = entry.cast::<u8>().add(size as usize).cast::<QUEUE>();
                insert_area(area, rest);
                free_area(arena, rest);
            }
            set_in_use(area);
            entry.cast()
        })
    }

    #[no_mangle]
    pub unsafe extern "C" fn knl_Icalloc(nmemb: SZ, size: SZ) -> *mut c_void {
        let Some(total) = nmemb.checked_mul(size) else {
            return ptr::null_mut();
        };
        let memory = knl_Imalloc(total);
        if !memory.is_null() {
            knl_memset(memory, 0, total);
        }
        memory
    }

    /// On failure the old block stays as it was. A size of 0 frees it.
    #[no_mangle]
    pub unsafe extern "C" fn knl_Irealloc(old: *mut c_void, size: SZ) -> *mut c_void {
        let mut new = ptr::null_mut();
        if size != 0 {
            new = knl_Imalloc(size);
            if new.is_null() {
                return new;
            }
        }
        if !old.is_null() {
            if !new.is_null() {
                let old_size = area_size(old.cast::<QUEUE>().sub(1)) as SZ;
                knl_memcpy(new, old, size.min(old_size));
            }
            knl_Ifree(old);
        }
        new
    }

    #[no_mangle]
    pub unsafe extern "C" fn knl_Ifree(memory: *mut c_void) {
        interrupts_disabled(|| {
            let mut area = memory.cast::<QUEUE>().sub(1);
            clear_in_use(area);
            // Merge with free neighbours
            if !in_use((*area).next) {
                unlist_free((*area).next.add(1));
                remove_area((*area).next);
            }
            if !in_use((*area).prev) {
                area = (*area).prev;
                unlist_free(area.add(1));
                remove_area((*area).next);
            }
            free_area(*ARENA.get(), area);
        })
    }
}
