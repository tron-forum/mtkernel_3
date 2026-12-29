/* What the kernel needs from a board, the same on every architecture */
#include <tk/tkernel.h>
#include <tm/tmonitor.h>
#include "kernel.h"
#include "board.h"

int		board_status = 2;
const char	*board_expect;

EXPORT void knl_startup_hw( void )	{ board_init(); }
EXPORT void knl_shutdown_hw( void )	{ board_exit(board_status); }
EXPORT ER   knl_restart_hw( W mode )	{ return E_NOSPT; }
EXPORT ER   knl_init_device( void )	{ return E_OK; }
EXPORT ER   knl_start_device( void )	{ return E_OK; }
EXPORT ER   knl_finish_device( void )	{ return E_OK; }
volatile UINT	low_pow_calls, off_pow_calls;	/* for api/power.c */
EXPORT void low_pow( void )		{ low_pow_calls++; }
EXPORT void off_pow( void )		{ off_pow_calls++; }
EXPORT void tm_com_init( void )		{ }

void board_fault( const char *what )
{
	tm_printf((UB*)"Bail out! %s in task %d\n", what, tk_get_tid());
	board_exit(3);
}

EXPORT void tm_snd_dat( const UB *buf, INT size )
{
	static int	match;

	for ( ; size > 0; size--, buf++ ) {
		if ( board_expect != NULL ) {
			match = ( *buf == (UB)board_expect[match] )? match + 1: 0;
			if ( board_expect[match] == '\0' ) {
				board_expect = NULL;
				board_end_soon(board_status);
			}
		}
		board_putc(*buf);
	}
}

EXPORT void tm_rcv_dat( UB *buf, INT size )
{
	while ( size-- > 0 ) *buf++ = 0;
}

/* The reset code calls main(); the kernel entry is knl_main() */
int main( void )
{
	return knl_main();
}
