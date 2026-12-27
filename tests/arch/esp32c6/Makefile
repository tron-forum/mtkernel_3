# ESP32-C6 board support, checked without the kernel. From the repository root:
#     make -C tests/arch/esp32c6 smoke
# Needs riscv64-unknown-elf-gcc, espflash (cargo install espflash) and
# Espressif's esp-emu (https://github.com/espressif/esp-emulator).

CC       := riscv64-unknown-elf-gcc
ESPFLASH := espflash
ESPEMU   := esp-emu
BUILD    := ../../build/esp32c6

CFLAGS := -march=rv32imac_zicsr_zifencei -mabi=ilp32 -msmall-data-limit=0 -mno-relax \
          -ffreestanding -g -O0 -Wall -Wno-main -I. -I../../common

$(BUILD)/smoke.elf: start.S board.c smoke.c arch.h ../../common/board.h esp32c6.ld
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -nostdlib -T esp32c6.ld -o $@ start.S board.c smoke.c -lgcc

$(BUILD)/smoke.bin: $(BUILD)/smoke.elf
	$(ESPFLASH) save-image --chip esp32c6 --merge $< $@

# In the emulator
smoke: $(BUILD)/smoke.bin
	$(ESPEMU) --chip esp32c6 --firmware $< --console usb-jtag --timeout 20s \
		--exit-on '# done' </dev/null | tee $(BUILD)/smoke.log
	@grep -q '^# exit 0' $(BUILD)/smoke.log

# On a board
flash: $(BUILD)/smoke.elf
	$(ESPFLASH) flash --chip esp32c6 --monitor $<

.PHONY: smoke flash
