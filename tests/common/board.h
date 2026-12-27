/*
 * What each board under arch/ provides to the test harness. Nothing here
 * depends on the kernel, so a board can be checked before the kernel runs on it.
 */
#ifndef BOARD_H
#define BOARD_H

void board_init( void );		/* console ready, watchdogs off */
void board_putc( unsigned char c );
void board_exit( int status );		/* end the run; does not return */
/* End the run although the caller is about to spin with interrupts masked */
void board_end_soon( int status );

/* Provided by the harness; a board calls it for any unexpected trap */
void board_fault( const char *what );

/* Set by the tests (common/glue.c) */
extern int		board_status;	/* exit status if the kernel shuts down */
extern const char	*board_expect;	/* console text that ends the run */

#endif
