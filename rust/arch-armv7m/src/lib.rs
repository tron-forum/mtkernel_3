//! CPU layer of the kernel for Armv7-M: reset, dispatching, interrupts,
//! exceptions and task registers, and the system library's interrupt masking
//! and busy waits.
//!
//! What differs between chips is in the [`Chip`] trait. A board crate
//! implements it and calls [`port!`] once, which adds the vector table and
//! everything else whose contents depend on the chip.

#![no_std]
#![cfg(target_arch = "arm")]

pub mod context;
pub mod dispatch;
pub mod exception;
pub mod interrupt;
pub mod intmask;
pub mod reset;
pub mod wait;

#[cfg(use_static_ivt)]
compile_error!("USE_STATIC_IVT is not supported: handlers are defined in the RAM table");

/// What a chip has that the CPU layer needs to know.
pub trait Chip {
    /// Priority bits the NVIC implements (`INTPRI_BITWIDTH`).
    const PRIORITY_BITS: u32;
    /// The most urgent priority of an interrupt that may call the kernel.
    const MAX_EXTINT_PRIORITY: u32;
    const SVC_PRIORITY: u32;
    const SYSTICK_PRIORITY: u32;
    const PENDSV_PRIORITY: u32;
    /// Internal RAM, which the kernel's memory and stacks come from.
    const RAM_START: usize;
    const RAM_END: usize;
}

/// A priority as the priority registers hold it (`INTPRI_VAL`).
pub const fn priority<C: Chip>(level: u32) -> u32 {
    level << (8 - C::PRIORITY_BITS)
}

/// Instantiate the CPU layer for a chip with `irqs` external interrupts.
#[macro_export]
macro_rules! port {
    ($chip:ty, irqs = $irqs:expr) => {
        $crate::dispatcher!($chip);

        #[no_mangle]
        #[used]
        #[link_section = ".vector"]
        static vector_tbl: $crate::reset::VectorTable<{ $irqs }> =
            $crate::reset::VectorTable::new::<$chip>(Reset_Handler);

        /// The table in use, which `tk_def_int` changes. `VTOR` needs it
        /// aligned to its size rounded up to a power of two.
        #[no_mangle]
        #[link_section = ".data_vector"]
        static mut exchdr_tbl: $crate::reset::RamVectors<{ 16 + $irqs }> =
            $crate::reset::RamVectors([0; 16 + $irqs]);

        /// The high-level language handlers behind `knl_hll_inthdr`.
        #[link_section = ".noinit"]
        static mut HLL_HANDLERS: [usize; $irqs] = [0; $irqs];

        #[no_mangle]
        unsafe extern "C" fn disint() -> u32 {
            $crate::intmask::disable::<$chip>()
        }

        #[no_mangle]
        unsafe extern "C" fn SetCpuIntLevel(level: i32) {
            $crate::intmask::set_level::<$chip>(level)
        }

        #[no_mangle]
        unsafe extern "C" fn GetCpuIntLevel() -> i32 {
            $crate::intmask::level::<$chip>()
        }

        #[no_mangle]
        unsafe extern "C" fn Reset_Handler() {
            $crate::reset::start::<$chip>(
                core::ptr::addr_of!(vector_tbl).cast(),
                core::ptr::addr_of_mut!(exchdr_tbl).cast(),
                16 + $irqs,
            )
        }

        #[no_mangle]
        unsafe extern "C" fn knl_hll_inthdr() {
            $crate::interrupt::call_hll(core::ptr::addr_of!(HLL_HANDLERS).cast())
        }

        #[no_mangle]
        unsafe extern "C" fn knl_define_inthdr(
            intno: i32,
            intatr: u32,
            inthdr: Option<unsafe extern "C" fn()>,
        ) -> i32 {
            $crate::interrupt::define(
                core::ptr::addr_of_mut!(exchdr_tbl).cast::<usize>().add(16),
                core::ptr::addr_of_mut!(HLL_HANDLERS).cast(),
                intno as usize,
                intatr,
                inthdr,
                knl_hll_inthdr,
            )
        }
    };
}
