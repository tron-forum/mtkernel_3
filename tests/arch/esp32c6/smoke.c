/*
 * Checks the ESP32-C6 board support without the kernel: everything the harness
 * will rely on once the kernel has a RISC-V port.
 */
#include <stdint.h>
#include "board.h"
#include "arch.h"

#define REG(a)		(*(volatile uint32_t*)(a))
#define INTMAP(source)	REG(0x60010000 + 4 * (source))	/* INTERRUPT_CORE0 */
#define PLIC_ENABLE	REG(0x20001000)
#define PLIC_PRI(n)	REG(0x20001010 + 4 * (n))
#define PLIC_THRESH	REG(0x20001090)

static int		failures;
static volatile int	hits, expect_trap;
static volatile uint32_t	last_cause;
static int		in_data = 0x1234;
static int		in_bss;

static void put( const char *s )
{
	while ( *s ) board_putc((unsigned char)*s++);
}

static void check( int ok, const char *name )
{
	if ( !ok ) failures++;
	put(ok? "ok - ": "not ok - ");
	put(name);
	put("\n");
}

void board_trap( uint32_t mcause )
{
	if ( mcause & 0x80000000u ) {
		last_cause = mcause;
		hits++;
		arch_irq_clear(ARCH_IRQ_1);
		return;
	}
	board_fault("exception");
}

void board_fault( const char *what )
{
	check(expect_trap, "an illegal instruction is reported as a fault");
	(void)what;
	board_exit(failures? 1: 0);
}

int main( void )
{
	volatile uint64_t	big = 1000000000000ull;
	int	i;

	put("# ESP32-C6 harness smoke test\n");
	check(in_data == 0x1234 && in_bss == 0, "data and bss are set up");
	check(big / 1000 == 1000000000ull, "64-bit arithmetic links");

	INTMAP(ARCH_IRQ_1) = 1;			/* to CPU interrupt 1 */
	PLIC_PRI(1) = 5;
	PLIC_THRESH = 1;
	PLIC_ENABLE = 1u << 1;
	__asm__ volatile("csrs mie, %0" :: "r"(1u << 1));

	arch_irq_trigger(ARCH_IRQ_1);
	for ( i = 0; i < 1000; i++ ) __asm__ volatile("nop");
	check(hits == 0, "a software interrupt is held while masked");
	__asm__ volatile("csrsi mstatus, 8");
	for ( i = 0; i < 1000 && !hits; i++ );
	check(hits == 1 && (last_cause & 31) == 1, "and taken when unmasked");

	arch_irq_trigger(ARCH_IRQ_1);
	check(hits == 2, "it is taken before the trigger returns");

	expect_trap = 1;
	__asm__ volatile("unimp");
	check(0, "an illegal instruction is reported as a fault");
	board_exit(1);
	return 0;
}
