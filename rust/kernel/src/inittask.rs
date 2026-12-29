//! The initial task, which starts the devices and runs `usermain()` (was
//! `kernel/inittask/inittask.c`).
//!
//! # Safety
//! Only the kernel's start-up uses this.

use trs_types::{ER, INT, T_CTSK};

use crate::sysinit::system_message;

// As in `include/sys/inittask.h`
const PRIORITY: trs_types::PRI = 1;
const STACK_SIZE: usize = 1024;

/// Without dynamic memory the stack is here.
#[cfg(not(use_imalloc))]
static STACK: crate::cpu::KernelCell<[u64; STACK_SIZE / 8]> =
    crate::cpu::KernelCell::new([0; STACK_SIZE / 8]);

/// What to create the initial task with (`knl_init_ctsk`).
pub(crate) fn packet() -> T_CTSK {
    let mut atr = trs_types::TA_HLNG | trs_types::TA_RNG0;
    if cfg!(not(use_imalloc)) {
        atr |= trs_types::TA_USERBUF;
    }
    #[cfg(use_imalloc)]
    let buffer = core::ptr::null_mut();
    #[cfg(not(use_imalloc))]
    let buffer = STACK.get().cast();

    T_CTSK {
        exinf: core::ptr::null_mut(),
        tskatr: atr,
        task: Some(main),
        itskpri: PRIORITY,
        stksz: STACK_SIZE as trs_types::SZ,
        #[cfg(use_object_name)]
        dsname: *b"inittsk\0",
        bufptr: buffer,
    }
}

/// Start what needs a task to run. Not inlined, so that what it uses of the
/// small stack is free again for `usermain()`.
#[inline(never)]
unsafe fn start_system() -> ER {
    extern "C" {
        fn knl_start_device() -> ER;
    }
    #[cfg(use_device)]
    {
        let ercd = crate::device::knl_initialize_devmgr();
        if ercd < trs_types::E_OK {
            return ercd;
        }
    }
    knl_start_device()
}

/// Run the initialization program at `RI_USERINIT`.
#[cfg(use_userinit)]
unsafe fn user_init(start: INT) -> INT {
    type Main = unsafe extern "C" fn(INT, *mut *mut u8) -> INT;
    let entry: Main = core::mem::transmute(trs_types::RI_USERINIT as usize);
    entry(start, core::ptr::null_mut())
}

unsafe fn shutdown_system(_fin: INT) -> ! {
    #[cfg(use_shutdown)]
    {
        extern "C" {
            fn knl_finish_device() -> ER;
            fn knl_restart_hw(mode: trs_types::W) -> ER;
        }
        knl_finish_device();
        if _fin >= 0 {
            system_message(c"\n<< SYSTEM SHUTDOWN >>\n");
        } else {
            knl_restart_hw(_fin);
        }
        crate::sysinit::knl_tkernel_exit();
    }
    #[cfg(not(use_shutdown))]
    {
        extern "C" {
            fn disint() -> trs_types::UINT;
        }
        disint();
    }
    crate::sysinit::halt()
}

unsafe extern "C" fn main() {
    extern "C" {
        /// The application. A weak one that returns at once is the default.
        fn usermain() -> INT;
    }
    let mut fin = 1;

    if start_system() >= trs_types::E_OK {
        #[cfg(all(use_system_message, use_tmonitor))]
        {
            extern "C" {
                fn tm_printf(format: *const u8, ...) -> INT;
            }
            // Specification version 3.00
            let format = c"\n\nmicroT-Kernel Version %x.%02x\n\n";
            tm_printf(format.as_ptr().cast(), 3 as INT, 0 as INT);
        }
        #[cfg(use_userinit)]
        {
            fin = user_init(0);
        }
        if fin > 0 {
            fin = usermain();
        }
        #[cfg(use_userinit)]
        user_init(-1);
    } else {
        system_message(c"!ERROR! Init Task start\n");
    }

    shutdown_system(fin)
}
