//! Reset (was `reset_hdl.c`) and the vector table (was `vector_tbl.c`).
//!
//! [`start`] runs before `.data` and `.bss` are set up.

use core::ptr::{addr_of, addr_of_mut};

use crate::exception::*;
use crate::interrupt::knl_systim_inthdr;
use crate::{priority, Chip};

type Handler = unsafe extern "C" fn();

/// The table the processor starts with.
#[repr(C)]
pub struct VectorTable<const IRQS: usize> {
    initial_sp: usize,
    exceptions: [Option<Handler>; 15],
    interrupts: [Handler; IRQS],
}

// It is never changed
unsafe impl<const IRQS: usize> Sync for VectorTable<IRQS> {}

impl<const IRQS: usize> VectorTable<IRQS> {
    pub const fn new<C: Chip>(reset: Handler) -> Self {
        extern "C" {
            fn knl_dispatch_entry();
        }
        Self {
            initial_sp: C::RAM_END,
            exceptions: [
                Some(reset),
                Some(NMI_Handler),
                Some(HardFault_Handler),
                Some(MemManage_Handler),
                Some(BusFault_Handler),
                Some(UsageFault_Handler),
                None,
                None,
                None,
                None,
                Some(Svcall_Handler),
                Some(DebugMon_Handler),
                None,
                Some(knl_dispatch_entry),
                Some(knl_systim_inthdr),
            ],
            interrupts: [Default_Handler; IRQS],
        }
    }
}

/// The copy in RAM.
#[repr(C, align(512))]
pub struct RamVectors<const N: usize>(pub [usize; N]);

/// The memory the kernel allocates from.
#[cfg(use_imalloc)]
mod memory {
    use core::ffi::c_void;

    #[no_mangle]
    pub static mut knl_lowmem_top: *mut c_void = core::ptr::null_mut();
    #[no_mangle]
    pub static mut knl_lowmem_limit: *mut c_void = core::ptr::null_mut();
}

/// Set up memory and the processor, then run `main`.
///
/// # Safety
/// The reset handler's body. `vectors` and `ram_vectors` hold `words` words.
#[inline(never)]
pub unsafe fn start<C: Chip>(vectors: *const usize, ram_vectors: *mut usize, words: usize) -> ! {
    const SCB_VTOR: *mut u32 = 0xE000_ED08 as *mut u32;
    const SCB_AIRCR: *mut u32 = 0xE000_ED0C as *mut u32;
    const SCB_SHPR2: *mut u32 = 0xE000_ED1C as *mut u32;
    const SCB_SHPR3: *mut u32 = 0xE000_ED20 as *mut u32;
    const AIRCR_VECTKEY: u32 = 0x05FA_0000;
    const AIRCR_PRIGROUP_MASK: u32 = 0x0000_0700;
    const AIRCR_PRIGROUP3: u32 = 0x0000_0300;

    extern "C" {
        fn knl_startup_hw();
        #[link_name = "main"]
        fn application_main() -> i32;
        // From the linker script; only their addresses mean anything
        static __data_org: u32;
        static mut __data_start: u32;
        static __data_end: u32;
        static __bss_end: u32;
        #[cfg(not(use_noinit))]
        static mut __bss_start: u32;
        #[cfg(use_noinit)]
        static mut __noinit_end: u32;
    }

    knl_startup_hw();

    // Volatile, so that these stay loops and need nothing that is not set up
    for i in 0..words {
        ram_vectors
            .add(i)
            .write_volatile(vectors.add(i).read_volatile());
    }
    SCB_VTOR.write_volatile(ram_vectors as u32);

    let mut from = addr_of!(__data_org);
    let mut to = addr_of_mut!(__data_start);
    while to.cast_const() != addr_of!(__data_end) {
        to.write_volatile(from.read_volatile());
        from = from.wrapping_add(1);
        to = to.wrapping_add(1);
    }

    #[cfg(not(use_noinit))]
    let mut to = addr_of_mut!(__bss_start);
    #[cfg(use_noinit)]
    let mut to = addr_of_mut!(__noinit_end);
    while (to as usize) < addr_of!(__bss_end) as usize {
        to.write_volatile(0);
        to = to.wrapping_add(1);
    }

    #[cfg(use_imalloc)]
    {
        use trs_types::{CNF_EXC_STACK_SIZE, CNF_SYSTEMAREA_END, CNF_SYSTEMAREA_TOP};

        let top = C::RAM_START
            .max(CNF_SYSTEMAREA_TOP as usize)
            .max(addr_of!(__bss_end) as usize);
        let area_end = CNF_SYSTEMAREA_END as usize;
        let end = if area_end != 0 && C::RAM_END > area_end {
            area_end
        } else {
            C::RAM_END
        };
        memory::knl_lowmem_top = top as *mut _;
        memory::knl_lowmem_limit = (end - CNF_EXC_STACK_SIZE as usize) as *mut _;
    }
    let _ = C::RAM_START;
    let _ = addr_of!(__bss_end);

    let aircr = (SCB_AIRCR.read_volatile() & !AIRCR_PRIGROUP_MASK) | AIRCR_PRIGROUP3;
    SCB_AIRCR.write_volatile((aircr & 0xFFFF) | AIRCR_VECTKEY);
    SCB_SHPR2.write_volatile(priority::<C>(C::SVC_PRIORITY) << 24);
    SCB_SHPR3.write_volatile(
        (priority::<C>(C::SYSTICK_PRIORITY) << 24) | (priority::<C>(C::PENDSV_PRIORITY) << 16),
    );

    #[cfg(use_fpu)]
    {
        const FPU_CPACR: *mut u32 = 0xE000_ED88 as *mut u32;
        const FPU_FPCCR: *mut u32 = 0xE000_EF34 as *mut u32;
        /// Full access to coprocessors 10 and 11
        const CPACR_FPU: u32 = 0x00F0_0000;
        /// Automatic and lazy saving of the FPU registers
        const FPCCR_ASPEN_LSPEN: u32 = 0xC000_0000;

        FPU_CPACR.write_volatile(FPU_CPACR.read_volatile() | CPACR_FPU);
        FPU_FPCCR.write_volatile(FPU_FPCCR.read_volatile() | FPCCR_ASPEN_LSPEN);
    }

    application_main();
    loop {
        core::hint::spin_loop();
    }
}
