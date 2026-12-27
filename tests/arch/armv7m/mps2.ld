/* Same layout as etc/linker/iote_stm32l4, with code at address 0 */
ENTRY(Reset_Handler)

MEMORY
{
  RAM (xrw)	: ORIGIN = 0x20000000, LENGTH = 96K
  ROM (rx)	: ORIGIN = 0x00000000, LENGTH = 1024K
}

SECTIONS {
	.text : {
		. = ALIGN(8);
		KEEP(*(.vector))
		*(.text)
		*(.text.*)
		*(.rodata)
		*(.rodata.*)
	} >ROM
	. = ALIGN(4);

	__data_org = .;
	vector 0x20000000 (NOLOAD) : {
		*(.data_vector)
	} >RAM

	.data : AT(__data_org) {
		__data_start = .;
		*(.data)
		*(.data.*)
		. = ALIGN(4);
		__data_end = .;
	} >RAM

	.bss ALIGN(4) (NOLOAD) : {
		__bss_start = .;
		*(.noinit)
		*(.bss)
		*(.bss.*)
		*(COMMON)
		. = ALIGN(4);
		__bss_end = .;
	} >RAM
}
