//! System start-up and shutdown (was `kernel/sysinit/sysinit.c`).
//!
//! # Safety
//! `knl_main` is for the reset code to call, once, with the C runtime set up.

// The safety rule above is the same for every function
#![allow(clippy::missing_safety_doc)]

use core::ffi::CStr;
use trs_types::{ER, E_OK, INT, T_CTSK};

// The entry point is named for boards that have their own `main`
const _: () = assert!(trs_types::ADD_PREFIX_MAIN_FUNC == 1);

extern "C" {
    fn disint() -> trs_types::UINT;
    fn knl_init_device() -> ER;
    fn knl_init_interrupt() -> ER;
    fn knl_force_dispatch();
    #[cfg(use_shutdown)]
    fn knl_shutdown_hw();
}

/// `SYSTEM_MESSAGE`: report what cannot be returned to a caller.
pub(crate) unsafe fn system_message(_message: &CStr) {
    #[cfg(all(use_system_message, use_tmonitor))]
    {
        extern "C" {
            fn tm_putstring(buff: *const u8) -> INT;
        }
        tm_putstring(_message.as_ptr().cast());
    }
}

/// Stop for good.
pub(crate) fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// How far start-up got before it failed.
enum Failure {
    /// Before the kernel could do anything: just stop
    Early,
    /// Shut the hardware down
    Kernel,
    /// Stop the timer too
    TimerStarted,
}

/// Start the kernel. It does not come back: the initial task takes over.
#[no_mangle]
pub unsafe extern "C" fn knl_main() -> INT {
    disint();

    #[cfg(use_tmonitor)]
    {
        extern "C" {
            fn libtm_init();
        }
        libtm_init();
    }

    match start() {
        Failure::Early => {}
        #[cfg(use_shutdown)]
        Failure::TimerStarted => {
            crate::timer::knl_timer_shutdown();
            knl_shutdown_hw();
        }
        #[cfg(use_shutdown)]
        Failure::Kernel => knl_shutdown_hw(),
        #[cfg(not(use_shutdown))]
        Failure::Kernel | Failure::TimerStarted => {}
    }
    halt()
}

/// Initialize everything and dispatch the initial task. Returns only on an
/// error.
unsafe fn start() -> Failure {
    #[cfg(use_imalloc)]
    if crate::memory::knl_init_Imalloc() < E_OK {
        system_message(c"!ERROR! init_Imalloc\n");
        return Failure::Early;
    }
    if knl_init_device() < E_OK {
        system_message(c"!ERROR! init_device\n");
        return Failure::Early;
    }
    if knl_init_interrupt() < E_OK {
        system_message(c"!ERROR! init_initialize\n");
        return Failure::Early;
    }
    if crate::init::knl_init_object() < E_OK {
        system_message(c"!ERROR! kernel object initialize\n");
        return Failure::Kernel;
    }
    if crate::timer::knl_timer_startup() < E_OK {
        system_message(c"!ERROR! System timer startup\n");
        return Failure::Kernel;
    }

    let packet: T_CTSK = crate::inittask::packet();
    let tskid = crate::task_manage::tk_cre_tsk(&packet);
    if tskid < E_OK {
        system_message(c"!ERROR! Initial Task can not creat\n");
    } else if crate::task_manage::tk_sta_tsk(tskid, 0) < E_OK {
        system_message(c"!ERROR! Initial Task can not start\n");
    } else {
        knl_force_dispatch();
        halt();
    }
    Failure::TimerStarted
}

/// Stop the system.
#[cfg(use_shutdown)]
#[no_mangle]
pub unsafe extern "C" fn knl_tkernel_exit() {
    crate::timer::knl_timer_shutdown();
    knl_shutdown_hw();
    halt()
}
