# Rust crates

The kernel is being ported from C module by module. The workspace is at the
repository root.

| Crate | Holds | State |
|---|---|---|
| `kernel` | The portable kernel (`kernel/tkernel/`) | A placeholder function only |
| `arch-armv7m` | CPU layer for Armv7-M | Empty; still C and assembly |
| `arch-riscv` | CPU layer for RISC-V | Context switch and traps |
| `bsp-stm32l4` | STM32L4 board | Empty; still C |
| `bsp-esp32c6` | ESP32-C6 board | Interrupt controller and timer |
| `drivers` | Device drivers | Empty |
| `syslib` | System library (`lib/libtk/`) | Empty |
| `monitor` | Debug monitor (`lib/libtm/`) | Empty |

## How it links

A C build links exactly one Rust static library: the `bsp-*` crate of its
board, which depends on the rest. Two Rust static libraries in one image would
each bring a copy of `core`.

The test makefiles run Cargo themselves. To check one board by hand:

    cargo clippy --release -p trs-bsp-esp32c6 --target riscv32imac-unknown-none-elf

A crate that nothing refers to is left out of the library, so a new one needs a
`use trs_name as _;` line in each board crate.

`rust-toolchain.toml` pins the compiler; rustup installs it and the targets.
