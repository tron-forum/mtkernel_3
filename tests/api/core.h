/* Helpers for the tests that complete coverage of kernel/tkernel */
#include "test.h"
#include <config.h>
#include <tk/device.h>
#include <tk/dbgspt.h>

/* Run fn in a task-independent context: an alarm with no delay calls its
   handler before tk_sta_alm returns. */
void in_handler( void (*fn)(void) );
