# Kernel API tests on QEMU (Armv7-M). Run from the repository root:
#     make -C tests test
# Needs arm-none-eabi-gcc and qemu-system-arm.

ROOT    := ..
BUILD   := build
CC      := arm-none-eabi-gcc
QEMU    := qemu-system-arm
TIMEOUT := 60

ARCH    := -mcpu=cortex-m4 -mthumb -mfloat-abi=soft
COMMON  := $(ARCH) -ffreestanding -g3 -O0 -MMD -MP -D_IOTE_STM32L4_ \
           -I$(ROOT)/include -I$(ROOT)/config -I$(ROOT)/kernel/knlinc -Iapi -Iqemu
CFLAGS  := $(COMMON) -std=gnu11
# dispatch.S saves FPU registers, so the assembler must accept FPU instructions
ASFLAGS := $(filter-out -mfloat-abi=%,$(COMMON)) -mfloat-abi=softfp -mfpu=fpv4-sp-d16 -x assembler-with-cpp

# Portable code, the Armv7-M core and the STM32L4 CPU layer
DIRS := kernel/tkernel kernel/tstdlib kernel/sysinit kernel/inittask kernel/usermain \
        lib/libtm lib/libtk \
        lib/libtk/sysdepend/cpu/core/armv7m lib/libtk/sysdepend/cpu/stm32l4 \
        kernel/sysdepend/cpu/core/armv7m kernel/sysdepend/cpu/stm32l4

SRCS := $(foreach d,$(DIRS),$(wildcard $(ROOT)/$(d)/*.c $(ROOT)/$(d)/*.S))
OBJS := $(patsubst $(ROOT)/%,$(BUILD)/%.o,$(SRCS)) \
        $(patsubst %,$(BUILD)/tests/%.o,$(wildcard api/*.c qemu/*.c))

ELF  := $(BUILD)/kernel_tests.elf

all: $(ELF)

$(ELF): $(OBJS) qemu/mps2.ld
	$(CC) $(ARCH) -nostartfiles -T qemu/mps2.ld -o $@ $(OBJS)

$(BUILD)/%.c.o: $(ROOT)/%.c
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -c $< -o $@

$(BUILD)/%.S.o: $(ROOT)/%.S
	@mkdir -p $(@D)
	$(CC) $(ASFLAGS) -c $< -o $@

$(BUILD)/tests/%.c.o: %.c
	@mkdir -p $(@D)
	$(CC) $(CFLAGS) -Wall -Wno-main -c $< -o $@

test: $(ELF)
	timeout $(TIMEOUT) $(QEMU) -M mps2-an386 -nographic -monitor none -serial stdio \
		-semihosting-config enable=on,target=native -icount shift=5,sleep=off \
		-kernel $(ELF) </dev/null

clean:
	rm -rf $(BUILD)

-include $(OBJS:.o=.d)

.PHONY: all test clean
