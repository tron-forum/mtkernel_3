//! What the kernel's objects have in common: a fixed table of control blocks,
//! the free ones on a queue, and an ID of 0 marking a free block.
//!
//! # Safety
//! `T` must be `repr(C)` and start with the fields of a `GCB`, and be valid
//! when zeroed. Call with interrupts disabled, except `initialize`, which
//! runs before there are tasks.

// The safety rules above are the same for every function
#![allow(clippy::missing_safety_doc)]

use core::mem::MaybeUninit;
use trs_types::{ER, E_NOEXS, E_OK, E_SYS, GCB, ID, INT, QUEUE, TCB};

use crate::cpu::KernelCell;
use crate::queue;

/// The control blocks of one kind of object. IDs run from 1 to `N`.
pub struct Table<T, const N: usize> {
    blocks: KernelCell<MaybeUninit<[T; N]>>,
    free: KernelCell<MaybeUninit<QUEUE>>,
}

#[allow(clippy::new_without_default)] // Only ever a `static`
impl<T, const N: usize> Table<T, N> {
    pub const fn new() -> Self {
        Self {
            blocks: KernelCell::new(MaybeUninit::zeroed()),
            free: KernelCell::new(MaybeUninit::zeroed()),
        }
    }

    fn free(&self) -> *mut QUEUE {
        self.free.get().cast()
    }

    fn at(&self, index: usize) -> *mut T {
        unsafe { self.blocks.get().cast::<T>().add(index) }
    }

    /// Put every block on the free queue.
    pub unsafe fn initialize(&self) -> ER {
        if N < 1 {
            return E_SYS;
        }
        queue::init(self.free());
        for i in 0..N {
            let gcb: *mut GCB = self.at(i).cast();
            (*gcb).objid = 0;
            queue::insert(&raw mut (*gcb).wait_queue, self.free());
        }
        E_OK
    }

    /// Take a free block, with its ID set and nothing waiting for it.
    pub unsafe fn allocate(&self) -> Option<(*mut T, ID)> {
        let cb: *mut T = queue::remove_next(self.free()).cast();
        if cb.is_null() {
            return None;
        }
        let id = cb.offset_from(self.at(0)) as ID + 1;
        let gcb: *mut GCB = cb.cast();
        queue::init(&raw mut (*gcb).wait_queue);
        (*gcb).objid = id;
        Some((cb, id))
    }

    /// Delete an object: its waiters get `E_DLT`.
    pub unsafe fn delete(&self, cb: *mut T) {
        let gcb: *mut GCB = cb.cast();
        crate::wait::knl_wait_delete(&raw mut (*gcb).wait_queue);
        queue::insert(&raw mut (*gcb).wait_queue, self.free());
        (*gcb).objid = 0;
    }

    /// The block for an ID, which has been range checked.
    pub unsafe fn get(&self, id: ID) -> *mut T {
        self.at((id - 1) as usize)
    }

    /// The block of an object that exists.
    pub unsafe fn existing(&self, id: ID) -> Result<*mut T, ER> {
        let cb = self.get(id);
        if (*cb.cast::<GCB>()).objid == 0 {
            Err(E_NOEXS)
        } else {
            Ok(cb)
        }
    }

    /// Debugger support: write up to `nent` IDs of the objects that exist, and
    /// return how many there are.
    pub unsafe fn list(&self, list: *mut ID, nent: INT) -> INT {
        let mut n = 0;
        for i in 0..N {
            let id = (*self.at(i).cast::<GCB>()).objid;
            if id != 0 {
                if n < nent {
                    *list.add(n as usize) = id;
                }
                n += 1;
            }
        }
        n
    }
}

/// Debugger support: write up to `nent` IDs of the tasks on a wait queue, and
/// return how many there are.
pub unsafe fn list_waiters(head: *mut QUEUE, list: *mut ID, nent: INT) -> INT {
    let mut q = (*head).next;
    let mut n = 0;
    while q != head {
        if n < nent {
            *list.add(n as usize) = (*q.cast::<TCB>()).tskid;
        }
        n += 1;
        q = (*q).next;
    }
    n
}

/// For a control block's compile-time check that it starts as a `GCB` does.
macro_rules! assert_gcb_head {
    ($block:ty, $id:ident, $attr:ident) => {
        const _: () = {
            use core::mem::offset_of;
            use trs_types::GCB;
            assert!(offset_of!($block, wait_queue) == offset_of!(GCB, wait_queue));
            assert!(offset_of!($block, $id) == offset_of!(GCB, objid));
            assert!(offset_of!($block, exinf) == offset_of!(GCB, exinf));
            assert!(offset_of!($block, $attr) == offset_of!(GCB, objatr));
        };
    };
}
pub(crate) use assert_gcb_head;
