/*
 * What the API tests need to know about the processor: ESP32-C6.
 *
 * The interrupt numbers are the chip's peripheral source numbers of the
 * software interrupts FROM_CPU_INTR0-2. This assumes the kernel port numbers
 * interrupts that way in tk_def_int() and EnableInt(). FROM_CPU_INTR3 is left
 * for the port's dispatcher.
 */
#ifndef ARCH_H
#define ARCH_H

#define ARCH_IRQ_1	22
#define ARCH_IRQ_2	23
#define ARCH_IRQ_3	24

/* INTPRI_CPU_INTR_FROM_CPU_0_REG and the three that follow it */
#define ARCH_FROM_CPU(n)	(*(volatile unsigned int*)(0x600C5090 + 4 * ((n) - 22)))

/* The request reaches the core a few cycles after the write, so wait for it.
   The handler clears the register; with the interrupt masked this gives up. */
static inline void arch_irq_trigger( unsigned int n )
{
	int	i;

	ARCH_FROM_CPU(n) = 1;
	__asm__ volatile("fence");
	for ( i = 0; i < 1000 && ARCH_FROM_CPU(n); i++ );
}

/* Level triggered: the handler must withdraw the request */
static inline void arch_irq_clear( unsigned int n )
{
	ARCH_FROM_CPU(n) = 0;
	__asm__ volatile("fence");
}

#endif
