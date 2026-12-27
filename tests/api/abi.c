/*
 * C and Rust agree on types, constants, layouts and configuration.
 * The tables are written by abi/abi.py from rust/types.
 */
#include "test.h"

IMPORT INT abi_c_table( const char **names, UW *values );
IMPORT INT knl_rs_abi( const UB **names, UW *values, INT max );

#define MAX_VALUES	1200

static int same( const char *a, const UB *b )
{
	while ( *a != '\0' && (UB)*a == *b ) {
		a++;
		b++;
	}
	return (UB)*a == *b;
}

static void agree( void )
{
	static const char	*names[MAX_VALUES];
	static const UB		*rs_names[MAX_VALUES];
	static UW		values[MAX_VALUES], rs_values[MAX_VALUES];
	INT	i, n, rs_n, bad = 0;

	n = abi_c_table(NULL, NULL);
	CHECK(n > 0 && n <= MAX_VALUES);
	if ( n > MAX_VALUES ) return;
	abi_c_table(names, values);
	rs_n = knl_rs_abi(rs_names, rs_values, MAX_VALUES);
	EQ(rs_n, n);

	/* Stop at the first few: one missing entry shifts all that follow */
	for ( i = 0; i < n && i < rs_n && bad < 5; i++ ) {
		if ( !same(names[i], rs_names[i]) || rs_values[i] != values[i] ) {
			tm_printf((UB*)"# C %s = %d, Rust %s = %d\n",
				names[i], values[i], rs_names[i], rs_values[i]);
			bad++;
		}
	}
	EQ(bad, 0);
}

const TEST abi_tests[] = {
	{ "C and Rust agree", agree },
	{ NULL, NULL }
};
