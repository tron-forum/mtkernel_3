# Kernel API tests

Behavior tests for the C kernel, to be run unchanged against the Rust port.

    make -C tests test

Needs `arm-none-eabi-gcc` and `qemu-system-arm`
(Debian/Ubuntu: `apt install gcc-arm-none-eabi qemu-system-arm`).
Output is TAP-like. The exit status is non-zero if a test fails or the CPU faults.

## How it runs

The kernel is built as the STM32L4 target and run on QEMU's `mps2-an386`
(Cortex-M4). The portable kernel and the Armv7-M code are unchanged. Only the
STM32L4 board files are replaced, by `qemu/board.c` and `qemu/mps2.ld`.

## What this does not cover

- Real hardware: STM32L4 clocks, pins, UART, I2C and ADC drivers
- The other targets (M367, RZ/A2M)
- FPU context switching: the build is soft-float
- Rendezvous (off in `config/config.h`), subsystems, debugger support,
  physical timers, task register access
- Timing accuracy and performance
- Most parameter error paths

## Kernel bug found by these tests (fixed)

On Armv7-M a task could hard fault when it exited with `tk_ext_tsk()`, or when
it was restarted afterwards. `DORMANT_STACK_SIZE` in
`kernel/sysdepend/cpu/core/armv7m/cpu_task.h` reserved 7 words, but the start
frame written under the running stack is 17 words. It now reserves 17.
Whether it triggered depended on the stack use of the task function.
