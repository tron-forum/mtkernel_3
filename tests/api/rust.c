/* Calls into the Rust side of the kernel */
#include "test.h"

IMPORT UW knl_rs_scaffold( UW value );

static void call_rust( void )
{
	EQ(knl_rs_scaffold(0), 0x52757374);		/* "Rust" */
	EQ(knl_rs_scaffold(0x52757374), 0);
}

const TEST rust_tests[] = {
	{ "call into Rust", call_rust },
	{ NULL, NULL }
};
