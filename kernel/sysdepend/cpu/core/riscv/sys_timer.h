/*
 *	sys_timer.h
 *
 *	System timer; implemented in Rust for each chip
 */

#ifndef _SYSDEPEND_CPU_CORE_SYSTIMER_
#define _SYSDEPEND_CPU_CORE_SYSTIMER_

IMPORT void knl_start_hw_timer( void );
IMPORT void knl_clear_hw_timer_interrupt( void );
IMPORT void knl_end_of_hw_timer_interrupt( void );
IMPORT void knl_terminate_hw_timer( void );
IMPORT UW knl_get_hw_timer_nsec( void );

#endif /* _SYSDEPEND_CPU_CORE_SYSTIMER_ */
