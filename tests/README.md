# Kernel API tests

Behavior tests for the C kernel, to be run unchanged against the Rust port.

    make -C tests test                 # all three variants
    make -C tests run VARIANT=base     # or one of: base, fpu, rdv
    make -C tests coverage             # all variants, plus a coverage report

| Variant | Build | Adds |
|---|---|---|
| `base` | soft float, `config/config.h` as is | |
| `fpu` | hardware float | FPU context switching tests |
| `rdv` | rendezvous turned on in a generated copy of `config.h` | rendezvous tests |

Needs `arm-none-eabi-gcc` and `qemu-system-arm`
(Debian/Ubuntu: `apt install gcc-arm-none-eabi qemu-system-arm`).
Output is TAP-like. The exit status is non-zero if a test fails or the CPU faults.

## How it runs

The kernel is built as the STM32L4 target and run on QEMU's `mps2-an386`
(Cortex-M4). The portable kernel and the Armv7-M code are unchanged. Only the
STM32L4 board files are replaced, by `arch/armv7m/board.c` and
`arch/armv7m/mps2.ld`.

## Coverage of the core kernel

Every line of `kernel/tkernel` that can execute is run by these tests. The nine
that cannot are listed, with reasons, in `coverage.py`, which fails if any
other line is missed.

Tests that only go through system calls live in most files of `api/`. Some
lines need more than that:

- `api/white.c` and parts of `api/devio.c` call internal functions or set
  kernel variables directly, to reach guard code and internal services. These
  check the C implementation and will not carry over unchanged to a port.
- The `base` run ends by calling `tk_ext_tsk()` from a handler, which is fatal
  by design. The other two runs end through the kernel's shutdown path.

Line coverage says that code ran, not that every branch or result was checked.

## Layout

| Directory | Contents |
|---|---|
| `api/` | The tests. They use `arch.h` for anything that depends on the processor |
| `common/` | What the kernel needs from any board |
| `arch/armv7m/` | Cortex-M4 board, linker script and FPU tests |
| `arch/esp32c6/` | ESP32-C6 board, startup, linker script and a smoke test |

## ESP32-C6

**The tests do not run on the ESP32-C6 yet:** the kernel has no RISC-V port.
The board support can be checked on its own:

    make -C tests/arch/esp32c6 smoke   # in Espressif's emulator
    make -C tests/arch/esp32c6 flash   # on a board

A RISC-V port still has to provide, for the harness:

- kernel headers and CPU code, then an ESP32-C6 build in the main `Makefile`
  that includes `common/glue.c`;
- `tk_def_int()` and `EnableInt()` using the interrupt numbers in
  `arch/esp32c6/arch.h`, and `board_trap()` to dispatch them;
- an empty `fpu_tests` list, as the chip has no floating-point unit.

## What this does not cover

- Real hardware: STM32L4 clocks, pins, UART, I2C and ADC drivers
- The other targets (M367, RZ/A2M)
- Subsystems (`tk_def_ssy` is declared but not implemented), `tk_set_pow`
  (not built for this target), object names, physical timers
- Code outside `kernel/tkernel`, which is only partly covered
- Timing accuracy and performance
- Nested or higher-priority interrupts

## Behavior to know about before porting

- `ALWAYS_FPU_ATR` in `config/config.h` is only implemented for Armv8-M. On
  Armv7-M a task that uses the FPU must be created with `TA_FPU`, or its
  s16-s31 are not saved across task switches.
- The device manager uses one of the `CNF_MAX_FLGID` event flags.

## Kernel bug found by these tests (fixed)

On Armv7-M a task could hard fault when it exited with `tk_ext_tsk()`, or when
it was restarted afterwards. `DORMANT_STACK_SIZE` in
`kernel/sysdepend/cpu/core/armv7m/cpu_task.h` reserved 7 words, but the start
frame written under the running stack is 17 words. It now reserves 17.
Whether it triggered depended on the stack use of the task function.
