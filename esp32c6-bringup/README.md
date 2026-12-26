# ESP32-C6 bring-up

A first check of the board before porting the kernel to it. It is not the kernel.

    cargo install espflash
    cargo run --release        # board connected over USB

Expected output ends with `# done, 0 failed`.

## Without a board

Espressif's emulator (https://github.com/espressif/esp-emulator) runs the same
image:

    cargo build --release
    espflash save-image --chip esp32c6 --merge \
        target/riscv32imac-unknown-none-elf/release/esp32c6-bringup c6.bin
    esp-emu --chip esp32c6 --firmware c6.bin --console usb-jtag --exit-on '# done'
