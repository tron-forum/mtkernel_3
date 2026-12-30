//! The clock tree (was `cpu_clock.c`): an 80 MHz system clock from the PLL on
//! the external oscillator, with the two audio PLLs running.

const RCC_CR: *mut u32 = 0x4002_1000 as *mut u32;
const RCC_CFGR: *mut u32 = 0x4002_1008 as *mut u32;
const RCC_PLLCFGR: *mut u32 = 0x4002_100C as *mut u32;
const RCC_PLLSAI1CFGR: *mut u32 = 0x4002_1010 as *mut u32;
const RCC_CIER: *mut u32 = 0x4002_1018 as *mut u32;
const FLASH_ACR: *mut u32 = 0x4002_2000 as *mut u32;

const CR_HSEON: u32 = 1 << 16;
const CR_HSERDY: u32 = 1 << 17;
const CR_PLLON: u32 = 1 << 24;
const CR_PLLRDY: u32 = 1 << 25;
const CR_PLLSAI1ON: u32 = 1 << 26;
const CR_PLLSAI1RDY: u32 = 1 << 27;
const CR_PLLSAI2ON: u32 = 1 << 28;
const CR_PLLSAI2RDY: u32 = 1 << 29;

/// M = 2, N = 40, P = 7, Q = 2, R = 2, from the external oscillator
const PLLCFGR: u32 = 0x0000_2810 | 0b11;
const PLLCFGR_PLLREN: u32 = 1 << 24;
/// N = 32, P = 7, Q = 2, R = 2
const PLLSAI1CFGR: u32 = 0x0000_2000;
/// N = 16, P = 7, Q = 2, R = 2
const PLLSAI2CFGR: u32 = 0x0000_1000;
/// System clock from the PLL, no bus clock divided
const CFGR: u32 = 0b11;
const CFGR_SW: u32 = 0b11;
const ACR_LATENCY: u32 = 0b111;
/// Flash wait states at 80 MHz
const WAIT_STATES: u32 = 4;

unsafe fn modify(register: *mut u32, clear: u32, set: u32) {
    register.write_volatile(register.read_volatile() & !clear | set);
}

/// Wait until the bits in `mask` read as `value`.
unsafe fn wait(register: *mut u32, mask: u32, value: u32) {
    while register.read_volatile() & mask != value {}
}

/// Stop a PLL, run `configure`, start it again and wait for it to lock.
unsafe fn restart_pll(on: u32, ready: u32, configure: impl FnOnce(), enable: impl FnOnce()) {
    modify(RCC_CR, on, 0);
    wait(RCC_CR, ready, 0);
    configure();
    modify(RCC_CR, 0, on);
    enable();
    wait(RCC_CR, ready, ready);
}

pub unsafe fn start() {
    modify(RCC_CR, 0, CR_HSEON);
    wait(RCC_CR, CR_HSERDY, CR_HSERDY);

    restart_pll(
        CR_PLLON,
        CR_PLLRDY,
        || unsafe { RCC_PLLCFGR.write_volatile(PLLCFGR) },
        || unsafe { modify(RCC_PLLCFGR, 0, PLLCFGR_PLLREN) },
    );
    restart_pll(
        CR_PLLSAI1ON,
        CR_PLLSAI1RDY,
        || unsafe { RCC_PLLSAI1CFGR.write_volatile(PLLSAI1CFGR) },
        || {},
    );
    // As the C had it: PLLSAI2's value goes to PLLSAI1's register, so PLLSAI2
    // keeps its reset configuration
    restart_pll(
        CR_PLLSAI2ON,
        CR_PLLSAI2RDY,
        || unsafe { RCC_PLLSAI1CFGR.write_volatile(PLLSAI2CFGR) },
        || {},
    );

    modify(FLASH_ACR, ACR_LATENCY, WAIT_STATES);
    wait(FLASH_ACR, ACR_LATENCY, WAIT_STATES);

    RCC_CFGR.write_volatile(CFGR);
    wait(RCC_CFGR, CFGR_SW, CFGR);

    // No clock interrupts
    RCC_CIER.write_volatile(0);
}
