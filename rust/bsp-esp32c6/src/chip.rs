//! ESP32-C6: interrupt matrix, PLIC, software interrupt and system timer.
//!
//! Interrupt numbers given to the kernel are peripheral source numbers. Each
//! enabled source gets one of the core's interrupt lines. Levels are as on the
//! Arm targets (a smaller number is more urgent); PLIC priorities are not.

use core::ptr::{addr_of, addr_of_mut};

use trs_arch_riscv::csr::{disable_interrupts, enable_interrupts};
use trs_arch_riscv::kernel::{knl_timer_handler, knl_unhandled_trap};
use trs_arch_riscv::trap::task_independent;
use trs_arch_riscv::Chip;

const PLIC_ENABLE: usize = 0x2000_1000;
const PLIC_TYPE: usize = 0x2000_1004;
const PLIC_CLEAR: usize = 0x2000_1008;
const PLIC_PRIORITY: usize = 0x2000_1010;
const PLIC_THRESHOLD: usize = 0x2000_1090;
const INTMTX_MAP: usize = 0x6001_0000;
const INTMTX_STATUS: usize = 0x6001_0134;
const FROM_CPU_3: usize = 0x600C_509C;

const SYSTIMER_CONF: usize = 0x6000_A000;
const SYSTIMER_UNIT0_OP: usize = 0x6000_A004;
const SYSTIMER_TARGET0_CONF: usize = 0x6000_A034;
const SYSTIMER_UNIT0_LO: usize = 0x6000_A044;
const SYSTIMER_COMP0_LOAD: usize = 0x6000_A050;
const SYSTIMER_INT_ENA: usize = 0x6000_A064;
const SYSTIMER_INT_CLR: usize = 0x6000_A06C;

/// The system timer counts at 16 MHz.
const TICKS_PER_US: u32 = 16;
/// `CNF_TIMER_PERIOD`, in milliseconds.
const TIMER_PERIOD_MS: u32 = 10;
const PERIOD: u32 = TIMER_PERIOD_MS * 1000 * TICKS_PER_US;

const SOURCES: usize = 77;
const SOURCE_SYSTIMER: usize = 57;
const SOURCE_FROM_CPU_3: usize = 25;

const DISPATCH_LINE: u32 = 1;
const TIMER_LINE: u32 = 2;
/// Lines for device interrupts; 0, 3, 4 and 7 belong to the core.
const DEVICE_LINES: u32 = 0xFFFF_FF60;

const DISPATCH_PRIORITY: u32 = 1;
/// A line is taken if its priority is at least the threshold.
const BASE_THRESHOLD: u32 = 1;
const TIMER_LEVEL: i32 = 1;

const INTLEVEL_EI: i32 = 255;
const IM_EDGE: u32 = 1;
const TA_HLNG: u32 = 1;

type Handler = unsafe extern "C" fn(u32);

static mut HANDLERS: [Option<Handler>; SOURCES] = [None; SOURCES];
/// Whether each handler was defined with `TA_HLNG`.
static mut HIGH_LEVEL: [bool; SOURCES] = [false; SOURCES];
/// The source on each line, plus one; 0 if the line is free.
static mut LINE_SOURCE: [u8; 32] = [0; 32];
static mut TICK_AT: u32 = 0;

unsafe fn read(address: usize) -> u32 {
    (address as *const u32).read_volatile()
}

unsafe fn write(address: usize, value: u32) {
    (address as *mut u32).write_volatile(value)
}

fn fence() {
    unsafe { core::arch::asm!("fence") }
}

fn priority_of_level(level: i32) -> u32 {
    (15 - level.clamp(0, 13)) as u32
}

unsafe fn route(source: usize, line: u32, priority: u32) {
    write(PLIC_PRIORITY + 4 * line as usize, priority);
    write(INTMTX_MAP + 4 * source, line);
    write(PLIC_ENABLE, read(PLIC_ENABLE) | 1 << line);
    fence();
}

pub struct Esp32c6;

impl Chip for Esp32c6 {
    const DISPATCH_LINE: u32 = DISPATCH_LINE;
    const DISPATCH_PRIORITY: u32 = DISPATCH_PRIORITY;
    const BASE_THRESHOLD: u32 = BASE_THRESHOLD;

    fn threshold() -> u32 {
        unsafe { read(PLIC_THRESHOLD) }
    }

    fn set_threshold(value: u32) {
        unsafe { write(PLIC_THRESHOLD, value.min(15)) };
        fence();
    }

    fn priority(line: u32) -> u32 {
        unsafe { read(PLIC_PRIORITY + 4 * line as usize) }
    }

    fn request_dispatch() {
        unsafe { write(FROM_CPU_3, 1) };
        fence();
    }

    fn clear_dispatch() {
        unsafe { write(FROM_CPU_3, 0) };
        fence();
    }

    fn dispatch_requested() -> bool {
        unsafe { read(FROM_CPU_3) != 0 }
    }

    unsafe fn init_interrupts() {
        write(PLIC_ENABLE, 0);
        for source in 0..SOURCES {
            write(INTMTX_MAP + 4 * source, 0);
        }
        write(FROM_CPU_3, 0);
        Self::set_threshold(Self::BASE_THRESHOLD);
        core::arch::asm!("csrw mie, {}", in(reg) u32::MAX);
        route(
            SOURCE_FROM_CPU_3,
            Self::DISPATCH_LINE,
            Self::DISPATCH_PRIORITY,
        );
    }

    unsafe fn handle(line: u32) {
        if line == TIMER_LINE {
            knl_systim_inthdr();
            return;
        }
        let source = (*addr_of!(LINE_SOURCE))[line as usize] as usize;
        if source != 0 {
            if let Some(handler) = (*addr_of!(HANDLERS))[source - 1] {
                let intno = (source - 1) as u32;
                if (*addr_of!(HIGH_LEVEL))[source - 1] {
                    task_independent(|| handler(intno));
                } else {
                    // An assembly-level handler is on its own, as on Arm
                    handler(intno);
                }
                return;
            }
        }
        // Nothing to call: shut the line off so that it cannot fire forever
        write(PLIC_ENABLE, read(PLIC_ENABLE) & !(1 << line));
        knl_unhandled_trap(0x8000_0000 | line);
    }
}

fn line_of(source: usize) -> Option<u32> {
    unsafe {
        (*addr_of!(LINE_SOURCE))
            .iter()
            .position(|&s| s as usize == source + 1)
            .map(|line| line as u32)
    }
}

/* ---- kernel: interrupt handlers ---- */

/// Both handler styles are ordinary functions here. A `TA_HLNG` handler runs
/// as task-independent; a `TA_ASM` handler is called as it is.
#[no_mangle]
pub unsafe extern "C" fn knl_define_inthdr(
    intno: i32,
    intatr: u32,
    inthdr: Option<Handler>,
) -> i32 {
    (*addr_of_mut!(HIGH_LEVEL))[intno as usize] = intatr & TA_HLNG != 0;
    (*addr_of_mut!(HANDLERS))[intno as usize] = inthdr;
    0 // E_OK
}

#[no_mangle]
pub extern "C" fn knl_return_inthdr() {}

/* ---- kernel: system timer ---- */

#[no_mangle]
pub unsafe extern "C" fn knl_systim_inthdr() {
    task_independent(|| knl_timer_handler());
}

unsafe fn now() -> u32 {
    let enabled = disable_interrupts();
    write(SYSTIMER_UNIT0_OP, 1 << 30);
    while read(SYSTIMER_UNIT0_OP) & (1 << 29) == 0 {}
    let value = read(SYSTIMER_UNIT0_LO);
    if enabled {
        enable_interrupts();
    }
    value
}

#[no_mangle]
pub unsafe extern "C" fn knl_start_hw_timer() {
    write(SYSTIMER_TARGET0_CONF, PERIOD);
    write(SYSTIMER_COMP0_LOAD, 1);
    write(SYSTIMER_TARGET0_CONF, PERIOD | 1 << 30); // periodic, unit 0
    addr_of_mut!(TICK_AT).write_volatile(now());
    write(SYSTIMER_CONF, read(SYSTIMER_CONF) | 1 << 24); // comparator on
    write(SYSTIMER_INT_CLR, 1);
    write(SYSTIMER_INT_ENA, read(SYSTIMER_INT_ENA) | 1);
    route(SOURCE_SYSTIMER, TIMER_LINE, priority_of_level(TIMER_LEVEL));
}

#[no_mangle]
pub unsafe extern "C" fn knl_clear_hw_timer_interrupt() {
    write(SYSTIMER_INT_CLR, 1);
    fence();
    let tick = addr_of_mut!(TICK_AT);
    tick.write_volatile(tick.read_volatile().wrapping_add(PERIOD));
}

#[no_mangle]
pub extern "C" fn knl_end_of_hw_timer_interrupt() {}

#[no_mangle]
pub unsafe extern "C" fn knl_terminate_hw_timer() {
    write(SYSTIMER_INT_ENA, read(SYSTIMER_INT_ENA) & !1);
    write(SYSTIMER_CONF, read(SYSTIMER_CONF) & !(1 << 24));
}

/// Nanoseconds since the last tick the kernel counted.
#[no_mangle]
pub unsafe extern "C" fn knl_get_hw_timer_nsec() -> u32 {
    let elapsed = now().wrapping_sub(addr_of!(TICK_AT).read_volatile());
    // Below two periods, so this cannot overflow
    elapsed.min(2 * PERIOD - 1) / TICKS_PER_US * 1000 + elapsed % TICKS_PER_US * 1000 / TICKS_PER_US
}

/* ---- system library ---- */

#[no_mangle]
pub unsafe extern "C" fn WaitUsec(usec: u32) {
    let start = now();
    let ticks = usec.saturating_mul(TICKS_PER_US);
    while now().wrapping_sub(start) < ticks {}
}

#[no_mangle]
pub unsafe extern "C" fn WaitNsec(nsec: u32) {
    WaitUsec(nsec / 1000 + 1);
}

/// Allow only interrupts of `level` or more urgent.
#[no_mangle]
pub extern "C" fn SetCpuIntLevel(level: i32) {
    if (0..14).contains(&level) {
        Esp32c6::set_threshold(priority_of_level(level));
    } else {
        Esp32c6::set_threshold(BASE_THRESHOLD);
    }
}

#[no_mangle]
pub extern "C" fn GetCpuIntLevel() -> i32 {
    let t = Esp32c6::threshold();
    if t <= BASE_THRESHOLD {
        INTLEVEL_EI
    } else {
        15 - t as i32
    }
}

#[no_mangle]
pub unsafe extern "C" fn EnableInt(intno: u32, level: i32) {
    let source = intno as usize;
    if source >= SOURCES || source == SOURCE_SYSTIMER || source == SOURCE_FROM_CPU_3 {
        return;
    }
    let enabled = disable_interrupts();
    let free = || {
        (0..32u32).find(|&line| {
            DEVICE_LINES & (1 << line) != 0 && (*addr_of!(LINE_SOURCE))[line as usize] == 0
        })
    };
    // With every line in use the request is dropped
    if let Some(line) = line_of(source).or_else(free) {
        (*addr_of_mut!(LINE_SOURCE))[line as usize] = source as u8 + 1;
        route(source, line, priority_of_level(level));
    }
    if enabled {
        enable_interrupts();
    }
}

#[no_mangle]
pub unsafe extern "C" fn DisableInt(intno: u32) {
    let enabled = disable_interrupts();
    if let Some(line) = line_of(intno as usize) {
        write(PLIC_ENABLE, read(PLIC_ENABLE) & !(1 << line));
        write(INTMTX_MAP + 4 * intno as usize, 0);
        (*addr_of_mut!(LINE_SOURCE))[line as usize] = 0;
        fence();
    }
    if enabled {
        enable_interrupts();
    }
}

/// Clears a latched edge. A level interrupt is cleared at its device.
#[no_mangle]
pub unsafe extern "C" fn ClearInt(intno: u32) {
    if let Some(line) = line_of(intno as usize) {
        write(PLIC_CLEAR, 1 << line);
        write(PLIC_CLEAR, 0);
    }
}

#[no_mangle]
pub extern "C" fn EndOfInt(_intno: u32) {}

#[no_mangle]
pub unsafe extern "C" fn CheckInt(intno: u32) -> i32 {
    let source = intno as usize;
    if source >= SOURCES {
        return 0;
    }
    i32::from(read(INTMTX_STATUS + 4 * (source / 32)) & (1 << (source % 32)) != 0)
}

/// Takes effect for an enabled interrupt only.
#[no_mangle]
pub unsafe extern "C" fn SetIntMode(intno: u32, mode: u32) {
    if let Some(line) = line_of(intno as usize) {
        let edge = u32::from(mode & IM_EDGE != 0) << line;
        write(PLIC_TYPE, read(PLIC_TYPE) & !(1 << line) | edge);
    }
}
