/* Reset and trap entry for the ESP32-C6 */
/* esp_app_desc_t: the bootloader rejects an image that does not begin with it */
	.section .app_desc, "a"
	.global	esp_app_desc		/* the name espflash looks for */
	.type	esp_app_desc, @object
	.size	esp_app_desc, 256
esp_app_desc:
	.word	0xABCD5432		/* magic */
	.word	0, 0, 0			/* secure version, reserved */
	.zero	32 + 32 + 16 + 16 + 32	/* version, name, time, date, IDF */
	.zero	32			/* SHA-256 */
	.hword	0, 0xFFFF		/* accepted eFuse block revisions */
	.byte	16			/* log2 of the MMU page size */
	.zero	3 + 72

	.section .text.start, "ax"
	.global _start
_start:
	csrci	mstatus, 8		/* interrupts off */
	la	sp, __stack_top
	la	t0, vectors + 1		/* the C6 only has vectored mode */
	csrw	mtvec, t0
	la	t0, __bss_start
	la	t1, __bss_end
1:	bgeu	t0, t1, 2f
	sw	zero, 0(t0)
	addi	t0, t0, 4
	j	1b
2:	call	board_init
	call	main
3:	j	3b

/* Exceptions enter at the first slot, interrupt n at slot n */
	.section .text.vectors, "ax"
	.balign	256
	.option	push
	.option	norvc
vectors:
	.rept	32
	j	trap_entry
	.endr
	.option	pop

trap_entry:
	addi	sp, sp, -64
	sw	ra,  0(sp)
	sw	t0,  4(sp)
	sw	t1,  8(sp)
	sw	t2, 12(sp)
	sw	t3, 16(sp)
	sw	t4, 20(sp)
	sw	t5, 24(sp)
	sw	t6, 28(sp)
	sw	a0, 32(sp)
	sw	a1, 36(sp)
	sw	a2, 40(sp)
	sw	a3, 44(sp)
	sw	a4, 48(sp)
	sw	a5, 52(sp)
	sw	a6, 56(sp)
	sw	a7, 60(sp)
	csrr	a0, mcause
	call	board_trap
	lw	ra,  0(sp)
	lw	t0,  4(sp)
	lw	t1,  8(sp)
	lw	t2, 12(sp)
	lw	t3, 16(sp)
	lw	t4, 20(sp)
	lw	t5, 24(sp)
	lw	t6, 28(sp)
	lw	a0, 32(sp)
	lw	a1, 36(sp)
	lw	a2, 40(sp)
	lw	a3, 44(sp)
	lw	a4, 48(sp)
	lw	a5, 52(sp)
	lw	a6, 56(sp)
	lw	a7, 60(sp)
	addi	sp, sp, 64
	mret
