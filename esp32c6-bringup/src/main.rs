//! ESP32-C6 bring-up: checks the interrupt behavior a uT-Kernel port relies on.
//!
//! - a 10 ms periodic tick (the kernel's system timer)
//! - a low-priority software interrupt (what the task dispatcher will use,
//!   like PendSV on Armv7-M), including that it is held off while interrupts are
//!   masked and until a higher-priority handler returns
#![no_std]
#![no_main]

use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};

use critical_section::Mutex;
use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    interrupt::{Priority, software::SoftwareInterrupt},
    time::Duration,
    timer::{PeriodicTimer, systimer::SystemTimer},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

static TICK: Mutex<RefCell<Option<PeriodicTimer<'static, esp_hal::Blocking>>>> =
    Mutex::new(RefCell::new(None));
static DISPATCH: Mutex<RefCell<Option<SoftwareInterrupt<'static, 2>>>> =
    Mutex::new(RefCell::new(None));

static TICKS: AtomicU32 = AtomicU32::new(0);
static DISPATCHES: AtomicU32 = AtomicU32::new(0);
static RAISE_FROM_TICK: AtomicBool = AtomicBool::new(false);
static RAN_INSIDE_TICK: AtomicBool = AtomicBool::new(false);

fn raise_dispatch() {
    critical_section::with(|cs| {
        if let Some(irq) = DISPATCH.borrow_ref(cs).as_ref() {
            irq.raise();
        }
    });
}

#[esp_hal::handler(priority = Priority::Priority2)]
fn tick_handler() {
    critical_section::with(|cs| {
        if let Some(timer) = TICK.borrow_ref_mut(cs).as_mut() {
            timer.clear_interrupt();
        }
    });
    TICKS.fetch_add(1, SeqCst);

    if RAISE_FROM_TICK.swap(false, SeqCst) {
        let before = DISPATCHES.load(SeqCst);
        raise_dispatch();
        Delay::new().delay_micros(50);
        RAN_INSIDE_TICK.store(DISPATCHES.load(SeqCst) != before, SeqCst);
    }
}

#[esp_hal::handler(priority = Priority::Priority1)]
fn dispatch_handler() {
    critical_section::with(|cs| {
        if let Some(irq) = DISPATCH.borrow_ref(cs).as_ref() {
            irq.reset();
        }
    });
    DISPATCHES.fetch_add(1, SeqCst);
}

fn check(name: &str, passed: bool, failures: &mut u32) {
    println!("{} - {}", if passed { "ok" } else { "not ok" }, name);
    if !passed {
        *failures += 1;
    }
}

#[esp_hal::main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut failures = 0;

    let mut dispatch = SoftwareInterrupt::new(p.FROM_CPU_INTR2);
    dispatch.set_interrupt_handler(dispatch_handler);
    critical_section::with(|cs| DISPATCH.borrow_ref_mut(cs).replace(dispatch));

    let mut tick = PeriodicTimer::new(SystemTimer::new(p.SYSTIMER).alarm0);
    tick.set_interrupt_handler(tick_handler);
    critical_section::with(|cs| {
        tick.start(Duration::from_millis(10)).unwrap();
        tick.listen();
        TICK.borrow_ref_mut(cs).replace(tick);
    });

    println!("# ESP32-C6 bring-up");

    let start = TICKS.load(SeqCst);
    delay.delay_millis(1000);
    let n = TICKS.load(SeqCst) - start;
    println!("# {} ticks in 1 s", n);
    check("10 ms tick", (99..=101).contains(&n), &mut failures);

    let before = DISPATCHES.load(SeqCst);
    raise_dispatch();
    delay.delay_micros(50);
    check("software interrupt fires", DISPATCHES.load(SeqCst) == before + 1, &mut failures);

    let before = DISPATCHES.load(SeqCst);
    let held = critical_section::with(|_| {
        raise_dispatch();
        delay.delay_micros(50);
        DISPATCHES.load(SeqCst) == before
    });
    delay.delay_micros(50);
    check("held off while interrupts are masked", held, &mut failures);
    check("delivered after unmasking", DISPATCHES.load(SeqCst) == before + 1, &mut failures);

    let before = DISPATCHES.load(SeqCst);
    RAISE_FROM_TICK.store(true, SeqCst);
    delay.delay_millis(30);
    check("waits for the tick handler to return", !RAN_INSIDE_TICK.load(SeqCst), &mut failures);
    check("runs after the tick handler", DISPATCHES.load(SeqCst) == before + 1, &mut failures);

    println!("# done, {} failed", failures);
    loop {
        delay.delay_millis(1000);
    }
}
