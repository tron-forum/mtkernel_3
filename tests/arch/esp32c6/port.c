/* What joins the kernel tests to this board, apart from common/ */
#include "test.h"
#include "board.h"

/* Replaces the kernel's default for exceptions and stray interrupts */
void knl_unhandled_trap( UW mcause )
{
	board_fault((mcause & 0x80000000u)? "unexpected interrupt": "exception");
}

/* The ESP32-C6 has no FPU */
const TEST fpu_tests[] = { { NULL, NULL } };
