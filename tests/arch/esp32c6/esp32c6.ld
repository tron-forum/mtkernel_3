/*
 * Code and constants run from flash, as the second-stage bootloader requires:
 * it expects one mapped segment of each, in separate 64 KiB pages. Data goes
 * to HP SRAM, which the bootloader fills; it keeps itself at the top of it.
 */
ENTRY(_start)

MEMORY
{
	FLASH (rx) : ORIGIN = 0x42000000, LENGTH = 4M
	RAM  (rwx) : ORIGIN = 0x40800000, LENGTH = 384K
}

SECTIONS
{
	.rodata 0x42000020 : {
		KEEP(*(.app_desc))		/* must come first */
		*(.rodata .rodata.* .srodata .srodata.*)
		. = ALIGN(4);
	} > FLASH

	.text ALIGN(0x10000) + 0x20 : {
		KEEP(*(.text.start))
		KEEP(*(.text.vectors))
		*(.text .text.*)
		. = ALIGN(4);
	} > FLASH

	.data : {
		*(.data .data.* .sdata .sdata.*)
		. = ALIGN(4);
	} > RAM

	.bss (NOLOAD) : {
		__bss_start = .;
		*(.noinit)
		*(.bss .bss.* .sbss .sbss.* COMMON)
		. = ALIGN(4);
		__bss_end = .;
	} > RAM

	.stack (NOLOAD) : ALIGN(16) {
		. += 8K;
		__stack_top = .;
	} > RAM

	/* The rest of RAM, for the kernel's allocator */
	__heap_start = __stack_top;
	__heap_end = ORIGIN(RAM) + LENGTH(RAM);

	/DISCARD/ : { *(.eh_frame) }
}
