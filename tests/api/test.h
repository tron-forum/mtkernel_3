/*
 * Minimal test framework for the kernel API tests.
 *
 * Tests run in the initial task at priority TEST_PRI. A helper task with a
 * smaller number preempts the test as soon as it is started; one with a larger
 * number runs only while the test is waiting.
 */
#ifndef TEST_H
#define TEST_H

#include <tk/tkernel.h>
#include <tm/tmonitor.h>
#include "arch.h"

#define TEST_PRI	10
#define HIGH_PRI	5
#define LOW_PRI		15
#define TICK_MS		10

void test_fail( const char *file, int line, const char *expr, long got, long want );

/* Check that two values are equal (error codes are negative numbers) */
#define EQ(got, want) do { long g_ = (long)(got), w_ = (long)(want); \
		if ( g_ != w_ ) test_fail(__FILE__, __LINE__, #got, g_, w_); } while (0)
#define CHECK(cond)	EQ(!!(cond), 1)
/* Check that an object was created, and keep its ID */
#define CREATED(id, call) do { (id) = (call); \
		if ( (id) <= 0 ) test_fail(__FILE__, __LINE__, #call, (id), 1); } while (0)

/* Order of execution log */
void trace( char c );
void trace_reset( void );
#define TRACE_IS(s)	trace_is(__FILE__, __LINE__, (s))
void trace_is( const char *file, int line, const char *want );

/* Create and start a task; the start code is passed through */
ID   spawn( void (*fn)(INT, void*), PRI pri, INT stacd );
/* The same, with extra task attributes */
ID   spawn_atr( void (*fn)(INT, void*), PRI pri, INT stacd, ATR atr );
/* Delete a helper task whether or not it has already exited */
void reap( ID tskid );

typedef struct { const char *name; void (*fn)(void); } TEST;
extern const TEST task_tests[], sync_tests[], memory_tests[], time_tests[], system_tests[];
extern const TEST blocking_tests[], queue_tests[], mutex_tests[], error_tests[];
extern const TEST device_tests[], fpu_tests[], rendezvous_tests[], debug_tests[];
extern const TEST stale_tests[], waitq_tests[], create_tests[];
extern const TEST tasks2_tests[], white_tests[];
extern const TEST devio_tests[], rdv2_tests[], lib_tests[], abi_tests[];
extern const TEST name_tests[], power_tests[], syslib_tests[];

#endif
