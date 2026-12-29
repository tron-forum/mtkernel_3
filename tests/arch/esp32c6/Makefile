# Kernel API tests and board check on the ESP32-C6. From the repository root:
#     make -C tests/arch/esp32c6 test     # kernel tests, in the emulator
#     make -C tests/arch/esp32c6 smoke    # board support alone
# Needs riscv64-unknown-elf-gcc, Rust with the riscv32imac-unknown-none-elf
# target, espflash (cargo install espflash) and Espressif's esp-emu
# (https://github.com/espressif/esp-emulator).

# Variants: VARIANT=base (default), rdv (the options that are off by default)
VARIANT ?= base

ROOT     := ../../..
TESTS    := ../..
BUILD    := $(TESTS)/build/esp32c6
OUT      := $(BUILD)/$(VARIANT)
CC       := riscv64-unknown-elf-gcc
CARGO    := cargo
ESPFLASH := espflash
ESPEMU   := esp-emu

ARCH   := -march=rv32imac_zicsr_zifencei -mabi=ilp32 -msmall-data-limit=0 -mno-relax
CFLAGS := $(ARCH) -ffreestanding -g -O0 -Wall -Wno-main -I. -I$(TESTS)/common

# Board support alone, without the kernel
$(BUILD)/smoke.elf: start.S board.c smoke.c arch.h $(TESTS)/common/board.h esp32c6.ld
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -nostdlib -T esp32c6.ld -o $@ start.S board.c smoke.c -lgcc

# ---- The kernel: C sources, the RISC-V CPU layer in Rust, and the tests ----

KFLAGS := $(ARCH) -ffreestanding -g -O0 -MMD -MP -std=gnu11 -D_IOTE_ESP32C6_ \
          -I$(ROOT)/include -I$(ROOT)/config -I$(ROOT)/kernel/knlinc -I$(ROOT)/kernel/tkernel \
          -I$(TESTS)/api -I$(TESTS)/common -I.

# The base run ends on a fatal error on purpose; rdv shuts down normally
ifeq ($(VARIANT),base)
KFLAGS += -DFINISH_FATAL=1
endif

# The rendezvous variant builds with a modified copy of config/config.h
ifeq ($(VARIANT),rdv)
KFLAGS := -I$(OUT)/config $(KFLAGS)
CONFIG := $(OUT)/config/config.h
endif

DIRS := kernel/tkernel kernel/sysinit kernel/inittask kernel/usermain \
        lib/libtm lib/libtk kernel/sysdepend/cpu/core/riscv

SRCS := $(foreach d,$(DIRS),$(wildcard $(ROOT)/$(d)/*.c))
OBJS := $(patsubst $(ROOT)/%.c,$(OUT)/%.o,$(SRCS)) \
        $(patsubst $(TESTS)/%.c,$(OUT)/tests/%.o,$(wildcard $(TESTS)/api/*.c $(TESTS)/common/*.c)) \
        $(OUT)/tests/port.o $(OUT)/tests/board.o $(OUT)/tests/start.o \
        $(OUT)/abi/abi_table.o

RUSTTARGET := riscv32imac-unknown-none-elf
RUSTLIB := $(ROOT)/target/$(RUSTTARGET)/release/libtrs_bsp_esp32c6.a

ELF := $(OUT)/kernel_tests.elf

all: $(ELF)

$(OBJS): | $(CONFIG)

$(OUT)/config/config.h: $(ROOT)/config/config.h
	@mkdir -p $(@D)
	sed -e 's/^\(#define[[:space:]]*USE_LEGACY_API[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*USE_OBJECT_NAME[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*USE_LOWPOWER[[:space:]]*\)(0)/\1(1)/' \
	    -e 's/^\(#define[[:space:]]*CNF_MAX_PORID[[:space:]]*\)(0)/\1(4)/' $< > $@

# Tables that compare C with rust/types; rewritten only when they change
$(OUT)/abi/abi_table.c $(OUT)/abi/abi_table.rs &: FORCE | $(CONFIG)
	python3 $(TESTS)/abi/abi.py $(OUT)/abi

$(OUT)/abi/abi_table.o: $(OUT)/abi/abi_table.c
	$(CC) $(KFLAGS) -c $< -o $@

# The rendezvous variant's copy of config.h must reach Rust too
export TRS_ABI_RS := $(abspath $(OUT)/abi/abi_table.rs)
ifeq ($(VARIANT),rdv)
export TRS_CONFIG_H := $(abspath $(OUT)/config/config.h)
endif

# Cargo tracks its own dependencies, so always ask it
$(RUSTLIB): $(OUT)/abi/abi_table.rs FORCE
	$(CARGO) build --release -p trs-bsp-esp32c6 --features abi-check --target $(RUSTTARGET)

FORCE:

# --whole-archive is not needed: the C objects refer to every entry point, and
# the board's strong knl_unhandled_trap() replaces the kernel's weak one
$(ELF): $(OBJS) $(RUSTLIB) esp32c6.ld
	$(CC) $(ARCH) -nostdlib -T esp32c6.ld -o $@ $(OBJS) $(RUSTLIB) -lgcc

$(OUT)/%.o: $(ROOT)/%.c
	@mkdir -p $(@D)
	$(CC) $(KFLAGS) -c $< -o $@

$(OUT)/tests/%.o: $(TESTS)/%.c
	@mkdir -p $(@D)
	$(CC) $(KFLAGS) -Wall -Wno-main -c $< -o $@

$(OUT)/tests/port.o: port.c
	@mkdir -p $(@D)
	$(CC) $(KFLAGS) -Wall -c $< -o $@

$(OUT)/tests/board.o: board.c $(TESTS)/common/board.h
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -c $< -o $@

$(OUT)/tests/start.o: start.S
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -c $< -o $@

# ---- Running ----

%.bin: %.elf
	$(ESPFLASH) save-image --chip esp32c6 --merge $< $@

# Run an image in the emulator, and pass if it reports exit status 0
define emulate
	$(ESPEMU) --chip esp32c6 --firmware $(1) --console usb-jtag --timeout $(2) \
		--exit-on '# done' </dev/null | tee $(1:.bin=.log)
	@grep -q '^# exit 0' $(1:.bin=.log)
endef

smoke: $(BUILD)/smoke.bin
	$(call emulate,$<,20s)

run: $(OUT)/kernel_tests.bin
	$(call emulate,$<,120s)

test:
	$(MAKE) run VARIANT=base
	$(MAKE) run VARIANT=rdv

# On a board
flash: $(BUILD)/smoke.elf
	$(ESPFLASH) flash --chip esp32c6 --monitor $<

flash-tests: $(ELF)
	$(ESPFLASH) flash --chip esp32c6 --monitor $<

-include $(OBJS:.o=.d)

.PHONY: all run test smoke flash flash-tests
