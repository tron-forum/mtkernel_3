/*
 * Board support for the ESP32-C6: console on the USB Serial/JTAG port,
 * watchdogs, traps and the end of a run. Register addresses follow the
 * ESP32-C6 technical reference manual.
 */
#include <stdint.h>
#include "board.h"

#define REG(a)			(*(volatile uint32_t*)(a))

#define USB_EP1			REG(0x6000F000)
#define USB_EP1_CONF		REG(0x6000F004)
#define USB_WR_DONE		(1u << 0)
#define USB_IN_FREE		(1u << 1)

#define TIMG_WDTCONFIG0(base)	REG((base) + 0x48)
#define TIMG_WDTPROTECT(base)	REG((base) + 0x64)
#define LP_WDT_CONFIG0		REG(0x600B1C00)
#define LP_WDT_PROTECT		REG(0x600B1C18)
#define LP_SWD_CONFIG		REG(0x600B1C1C)
#define LP_SWD_PROTECT		REG(0x600B1C20)
#define WDT_KEY			0x50D83AA1u

static void watchdogs_off( void )
{
	static const uint32_t	timg[] = { 0x60008000, 0x60009000 };
	int	i;

	for ( i = 0; i < 2; i++ ) {
		TIMG_WDTPROTECT(timg[i]) = WDT_KEY;
		TIMG_WDTCONFIG0(timg[i]) = 0;
		TIMG_WDTPROTECT(timg[i]) = 0;
	}
	LP_WDT_PROTECT = WDT_KEY;
	LP_WDT_CONFIG0 = 0;
	LP_WDT_PROTECT = 0;
	LP_SWD_PROTECT = WDT_KEY;
	LP_SWD_CONFIG |= 1u << 30;		/* disable the super watchdog */
	LP_SWD_PROTECT = 0;
}

void board_init( void )
{
	watchdogs_off();
}

void board_putc( unsigned char c )
{
	int	i;

	/* Give up after a while, so that a run without a host still goes on */
	for ( i = 0; i < 100000 && !(USB_EP1_CONF & USB_IN_FREE); i++ );
	USB_EP1 = c;
	if ( c == '\n' ) USB_EP1_CONF = USB_WR_DONE;
}

static void put( const char *s )
{
	while ( *s ) board_putc((unsigned char)*s++);
}

/* There is no way to stop the chip with a status, so print one. The runner
   looks for these two lines. */
void board_exit( int status )
{
	__asm__ volatile("csrci mstatus, 8");
	put("\n# exit ");
	board_putc((unsigned char)('0' + status % 10));
	put("\n# done\n");
	for(;;) __asm__ volatile("wfi");
}

void board_end_soon( int status )
{
	board_exit(status);
}

/* Weak, so that the kernel port can take over the traps it handles */
__attribute__((weak)) void board_trap( uint32_t mcause )
{
	board_fault((mcause & 0x80000000u)? "unexpected interrupt": "exception");
}
