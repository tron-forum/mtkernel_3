//! Kernel object initialization (was `kernel/tkernel/tkinit.c`).
//!
//! # Safety
//! The system calls take pointers from the application, which must be valid.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use trs_types::{ER, E_OK};

/// Set up the tasks and every kind of kernel object, stopping at an error.
#[no_mangle]
pub unsafe extern "C" fn knl_init_object() -> ER {
    crate::check::code(initialize())
}

unsafe fn initialize() -> Result<ER, ER> {
    fn ok(ercd: ER) -> Result<(), ER> {
        if ercd < E_OK {
            Err(ercd)
        } else {
            Ok(())
        }
    }

    ok(crate::task::knl_task_initialize())?;
    #[cfg(use_semaphore)]
    ok(crate::semaphore::knl_semaphore_initialize())?;
    #[cfg(use_eventflag)]
    ok(crate::eventflag::knl_eventflag_initialize())?;
    #[cfg(use_mailbox)]
    ok(crate::mailbox::knl_mailbox_initialize())?;
    #[cfg(use_messagebuffer)]
    ok(crate::messagebuf::knl_messagebuffer_initialize())?;
    #[cfg(all(use_legacy_api, use_rendezvous))]
    ok(crate::rendezvous::knl_rendezvous_initialize())?;
    #[cfg(use_mutex)]
    ok(crate::mutex::knl_mutex_initialize())?;
    #[cfg(use_memorypool)]
    ok(crate::mempool::knl_memorypool_initialize())?;
    #[cfg(use_fix_memorypool)]
    ok(crate::mempfix::knl_fix_memorypool_initialize())?;
    #[cfg(use_cyclichandler)]
    ok(crate::cyclic::knl_cyclichandler_initialize())?;
    #[cfg(use_alarmhandler)]
    ok(crate::alarm::knl_alarmhandler_initialize())?;
    Ok(E_OK)
}
