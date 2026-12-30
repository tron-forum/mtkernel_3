# Rust crates

The kernel is being ported from C module by module. The workspace is at the
repository root.

| Crate | Holds | State |
|---|---|---|
| `types` | Types, error codes, constants, structures and configuration | Ported; checked against the C headers |
| `kernel` | The portable kernel (`kernel/`) | `tstdlib`, timer, ready queue, task, wait, kernel lock, semaphores, event flags, mailboxes, mutexes, message buffers, rendezvous, memory pools, time handlers, task calls, system management, the device manager, start-up and the initial task ported |
| `arch-armv7m` | CPU layer for Armv7-M | Reset, context switch, interrupts, exceptions, task registers |
| `arch-riscv` | CPU layer for RISC-V | Context switch and traps |
| `bsp-stm32l4` | STM32L4 board | Vector table, clocks, pins, board hooks, system timer |
| `bsp-esp32c6` | ESP32-C6 board | Interrupt controller and timer |
| `drivers` | Device drivers | Empty |
| `syslib` | System library (`lib/libtk/`) | Locks and memory allocation |
| `monitor` | Debug monitor (`lib/libtm/`) | Empty |

## Types and configuration

`types` mirrors the public C headers and the kernel structures that C, Rust and
assembly share, under their C names. The C headers are still used by the C code,
so a change to one must be made in both.

`config/config.h` and `config_func.h` stay the only place to set options: the
crate's build script reads them. Numbers become constants in `config`, and
`USE_*` and `CHK_*` switches also become `cfg` flags (`use_mutex`). Those flags
exist only inside `types`; a crate that needs them must read them the same way.

The test builds check the two sides against each other. `tests/abi/abi.py`
generates a table of every size, alignment, offset and value in C and in Rust,
and the test "C and Rust agree" compares them in the running kernel. It also
fails the build if a public header gains a type or constant that Rust lacks.

## How it links

A C build links exactly one Rust static library: the `bsp-*` crate of its
board, which depends on the rest. Two Rust static libraries in one image would
each bring a copy of `core`.

The test makefiles run Cargo themselves. To check one board by hand:

    cargo clippy --release -p trs-bsp-esp32c6 --target riscv32imac-unknown-none-elf

A crate that nothing refers to is left out of the library, so a new one needs a
`use trs_name as _;` line in each board crate.

`rust-toolchain.toml` pins the compiler; rustup installs it and the targets.
