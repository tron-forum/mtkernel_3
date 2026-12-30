//! Handlers for the exceptions nothing else takes (was `exc_hdr.c`). Each
//! reports, if debug messages are on, and stops.
//!
//! The handlers are weak, so an application or board can replace any of them by
//! defining a function of the same name. Stable Rust cannot mark a function
//! weak, so each name is a weak branch in assembly to the Rust function.

/// Print a message, if exception messages are on.
fn message(text: &core::ffi::CStr) {
    #[cfg(all(use_exception_dbg_msg, use_tmonitor))]
    {
        extern "C" {
            fn tm_putstring(text: *const u8) -> i32;
        }
        unsafe {
            tm_putstring(text.as_ptr().cast());
        }
    }
    let _ = text;
}

fn stop() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

macro_rules! weak_handlers {
    ($($name:ident => $body:ident,)*) => {
        $(
            core::arch::global_asm!(
                ".syntax unified",
                ".thumb",
                concat!(".section .text.", stringify!($name), ", \"ax\", %progbits"),
                concat!(".weak ", stringify!($name)),
                concat!(".type ", stringify!($name), ", %function"),
                ".thumb_func",
                concat!(stringify!($name), ":"),
                "b {body}",
                concat!(".size ", stringify!($name), ", . - ", stringify!($name)),
                body = sym $body,
            );
        )*

        extern "C" {
            $(pub fn $name();)*
        }
    };
}

weak_handlers! {
    NMI_Handler => nmi,
    HardFault_Handler => hard_fault,
    MemManage_Handler => mem_manage,
    BusFault_Handler => bus_fault,
    UsageFault_Handler => usage_fault,
    Svcall_Handler => svcall,
    DebugMon_Handler => debug_monitor,
    Default_Handler => unexpected,
}

extern "C" fn nmi() -> ! {
    message(c"NMI\n");
    stop()
}

extern "C" fn hard_fault() -> ! {
    #[cfg(all(use_exception_dbg_msg, use_tmonitor))]
    unsafe {
        use trs_types::TCB;

        extern "C" {
            static knl_ctxtsk: *const TCB;
            fn tm_printf(format: *const u8, ...) -> i32;
        }
        const SCB_CFSR: *const u32 = 0xE000_ED28 as *const u32;
        const SCB_HFSR: *const u32 = 0xE000_ED2C as *const u32;
        /// A configurable fault escalated to a hard fault
        const HFSR_FORCED: u32 = 1 << 30;

        let hfsr = SCB_HFSR.read_volatile();
        let task = core::ptr::addr_of!(knl_ctxtsk).read_volatile();
        let id = if task.is_null() { 0 } else { (*task).tskid };
        if hfsr & HFSR_FORCED != 0 {
            let cfsr = SCB_CFSR.read_volatile();
            let format = c"*** Hard fault ***  ctxtsk:%d  HFSR:%x  CFSR:%x\n";
            tm_printf(format.as_ptr().cast(), id, hfsr, cfsr);
        } else {
            let format = c"*** Hard fault ***  ctxtsk:%d  HFSR:%x\n";
            tm_printf(format.as_ptr().cast(), id, hfsr);
        }
    }
    stop()
}

extern "C" fn mem_manage() -> ! {
    message(c"MPU Fault\n");
    stop()
}

extern "C" fn bus_fault() -> ! {
    message(c"Bus Fault\n");
    stop()
}

extern "C" fn usage_fault() -> ! {
    message(c"Usage Fault\n");
    stop()
}

extern "C" fn svcall() -> ! {
    message(c"SVCall\n");
    stop()
}

extern "C" fn debug_monitor() -> ! {
    message(c"Debug Monitor\n");
    stop()
}

/// An interrupt with no handler: show which ones are pending.
extern "C" fn unexpected() -> ! {
    #[cfg(all(use_exception_dbg_msg, use_tmonitor))]
    unsafe {
        extern "C" {
            fn tm_printf(format: *const u8, ...) -> i32;
        }
        const NVIC_ICPR: *const u32 = 0xE000_E280 as *const u32;

        message(c"Undefine Exceptio ICPR: ");
        for i in 0..8 {
            tm_printf(c"%x ".as_ptr().cast(), NVIC_ICPR.add(i).read_volatile());
        }
        message(c"\n");
    }
    stop()
}
