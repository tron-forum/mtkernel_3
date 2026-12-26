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
#include <tk/tkernel.h>
#include <tm/tmonitor.h>
#include "kernel.h"
#include "board.h"

#define UART0_DATA	(*(_UW*)0x40004000)
#define UART0_STATE	(*(_UW*)0x40004004)
#define UART0_CTRL	(*(_UW*)0x40004008)
#define UART0_BAUDDIV	(*(_UW*)0x40004010)

/* Semihosting SYS_EXIT_EXTENDED: end QEMU with an exit status */
void board_exit( int status )
{
	volatile UW	args[2] = { 0x20026, (UW)status };
	register UW	r0 __asm__("r0") = 0x20;
	register void	*r1 __asm__("r1") = (void*)args;

	__asm__ volatile("bkpt 0xab" : : "r"(r0), "r"(r1) : "memory");
	for(;;);
}

EXPORT void knl_startup_hw( void )
{
	UART0_BAUDDIV = 16;
	UART0_CTRL = 1;		/* TX enable */
}

EXPORT void knl_shutdown_hw( void )	{ board_exit(2); }	/* unexpected during tests */
EXPORT ER   knl_restart_hw( W mode )	{ return E_NOSPT; }
EXPORT ER   knl_init_device( void )	{ return E_OK; }
EXPORT ER   knl_start_device( void )	{ return E_OK; }
EXPORT ER   knl_finish_device( void )	{ return E_OK; }
EXPORT void low_pow( void )		{ }
EXPORT void off_pow( void )		{ }

EXPORT void tm_com_init( void )		{ }

/* The kernel's fault handlers are weak and loop forever; end the run instead */
static void fault( const char *name )
{
	tm_printf((UB*)"Bail out! %s in task %d\n", name, tk_get_tid());
	board_exit(3);
}

EXPORT void HardFault_Handler( void )	{ fault("hard fault"); }
EXPORT void UsageFault_Handler( void )	{ fault("usage fault"); }
EXPORT void BusFault_Handler( void )	{ fault("bus fault"); }
EXPORT void MemManage_Handler( void )	{ fault("memory fault"); }

EXPORT void tm_snd_dat( const UB *buf, INT size )
{
	while ( size-- > 0 ) {
		while ( UART0_STATE & 1 );
		UART0_DATA = *buf++;
	}
}

EXPORT void tm_rcv_dat( UB *buf, INT size )
{
	while ( size-- > 0 ) *buf++ = 0;
}

/* The reset handler calls main(); the kernel entry is knl_main() */
int main( void )
{
	return knl_main();
}
