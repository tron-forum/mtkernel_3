/* What the API tests need to know about the processor: Armv7-M */
#ifndef ARCH_H
#define ARCH_H

/* Three interrupts that no device uses, for tests to define and raise */
#define ARCH_IRQ_1	5
#define ARCH_IRQ_2	6
#define ARCH_IRQ_3	7

/* Raise one of them from software; it is taken before this returns */
static inline void arch_irq_trigger( unsigned int n )
{
	*(volatile unsigned int*)0xE000E200 = 1U << n;	/* NVIC set-pending */
	__asm__ volatile("dsb; isb");
}

/* Called by the handler. The NVIC clears the pending state itself. */
static inline void arch_irq_clear( unsigned int n )	{ (void)n; }

#endif
