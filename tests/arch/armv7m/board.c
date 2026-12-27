/*
 * Board support for running the kernel on QEMU's mps2-an386 (Cortex-M4).
 *
 * The kernel is built as the STM32L4 target, so the Armv7-M code under test
 * is unchanged. This file replaces only the STM32L4 board files (clock, pins,
 * UART, shutdown). The RAM map (96 KiB at 0x20000000) also fits this machine.
 *
 * SysTick runs at 25 MHz here while the STM32L4 configuration assumes 80 MHz,
 * so one kernel millisecond is 3.2 ms of emulated time. All kernel time
 * services count the same ticks, so tests are unaffected.
 */
#include <stdint.h>
#include "board.h"

#define REG(a)		(*(volatile uint32_t*)(a))
#define UART0_DATA	REG(0x40004000)
#define UART0_STATE	REG(0x40004004)
#define UART0_CTRL	REG(0x40004008)
#define UART0_BAUDDIV	REG(0x40004010)

/* CMSDK watchdog; on this board it raises NMI */
#define WDOG_LOAD	REG(0x40008000)
#define WDOG_CTRL	REG(0x40008008)

static int	end_status;

void board_init( void )
{
	UART0_BAUDDIV = 16;
	UART0_CTRL = 1;		/* TX enable */
}

void board_putc( unsigned char c )
{
	while ( UART0_STATE & 1 );
	UART0_DATA = c;
}

/* Semihosting SYS_EXIT_EXTENDED: end QEMU with an exit status */
void board_exit( int status )
{
	volatile uint32_t	args[2] = { 0x20026, (uint32_t)status };
	register uint32_t	r0 __asm__("r0") = 0x20;
	register void		*r1 __asm__("r1") = (void*)args;

	__asm__ volatile("bkpt 0xab" : : "r"(r0), "r"(r1) : "memory");
	for(;;);
}

/* The watchdog's NMI arrives even with interrupts masked. The delay lets the
   caller reach its endless loop first. */
void board_end_soon( int status )
{
	end_status = status;
	WDOG_LOAD = 250000;
	WDOG_CTRL = 1;
}

/* The kernel's fault handlers are weak and loop forever; end the run instead */
void NMI_Handler( void )	{ board_exit(end_status); }
void HardFault_Handler( void )	{ board_fault("hard fault"); }
void UsageFault_Handler( void )	{ board_fault("usage fault"); }
void BusFault_Handler( void )	{ board_fault("bus fault"); }
void MemManage_Handler( void )	{ board_fault("memory fault"); }
