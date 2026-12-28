/* The kernel's standard library (memory, strings, bit strings) and queues */
#include "test.h"
#include <sys/queue.h>
#include "tstdlib.h"

#define GUARD	0xA5

static UB	area[64], source[64];

static void fill( UB *p, INT n, UB v )
{
	while ( n-- > 0 ) *p++ = v;
}

/* TRUE if area[from..to) all hold v */
static BOOL holds( INT from, INT to, UB v )
{
	for ( ; from < to; from++ ) {
		if ( area[from] != v ) return FALSE;
	}
	return TRUE;
}

static void set_memory( void )
{
	INT	off, len, bad = 0;

	for ( off = 8; off < 12; off++ ) {
		for ( len = 0; len <= 40; len++ ) {
			fill(area, sizeof(area), GUARD);
			if ( knl_memset(&area[off], 0x13C, len) != &area[off] ) bad++;
			if ( !holds(0, off, GUARD) || !holds(off, off + len, 0x3C)
			  || !holds(off + len, sizeof(area), GUARD) ) bad++;
		}
	}
	knl_memset(&area[8], 0, -1);
	EQ(bad, 0);
	EQ(area[11], 0x3C);
}

static void copy_memory( void )
{
	INT	off, len, i, bad = 0;

	for ( i = 0; i < (INT)sizeof(source); i++ ) source[i] = i;
	for ( off = 8; off < 12; off++ ) {
		for ( len = 0; len <= 40; len++ ) {
			fill(area, sizeof(area), GUARD);
			if ( knl_memcpy(&area[off], &source[off & 1], len) != &area[off] ) bad++;
			for ( i = 0; i < len; i++ ) {
				if ( area[off + i] != source[(off & 1) + i] ) bad++;
			}
			if ( !holds(0, off, GUARD) || !holds(off + len, sizeof(area), GUARD) ) bad++;
		}
	}
	knl_memcpy(area, source, -1);
	EQ(bad, 0);
	EQ(area[0], GUARD);

	/* It copies forwards, a byte at a time, even when the areas overlap */
	for ( i = 0; i < 8; i++ ) area[i] = i + 1;
	knl_memcpy(area, &area[1], 6);
	CHECK(area[0] == 2 && area[5] == 7 && area[6] == 7);
	knl_memcpy(&area[1], area, 6);
	CHECK(holds(0, 7, 2));
}

static void strings( void )
{
	char	*s = (char*)area;

	EQ(knl_strlen(""), 0);
	EQ(knl_strlen("kernel"), 6);

	fill(area, sizeof(area), GUARD);
	CHECK(knl_strcpy(s, "abc") == s);
	CHECK(area[2] == 'c' && area[3] == 0 && area[4] == GUARD);
	CHECK(knl_strcat(s, "de") == s);
	CHECK(area[3] == 'd' && area[4] == 'e' && area[5] == 0 && area[6] == GUARD);
	knl_strcat(s, "");
	EQ(knl_strlen(s), 5);

	/* Shorter than the limit: the rest is zeroed */
	fill(area, sizeof(area), GUARD);
	CHECK(knl_strncpy(s, "ab", 6) == s);
	CHECK(area[1] == 'b' && holds(2, 6, 0) && area[6] == GUARD);
	/* Longer than or equal to the limit: no terminator */
	fill(area, sizeof(area), GUARD);
	knl_strncpy(s, "abcd", 2);
	CHECK(area[0] == 'a' && area[1] == 'b' && area[2] == GUARD);
	fill(area, sizeof(area), GUARD);
	knl_strncpy(s, "ab", 2);
	CHECK(area[1] == 'b' && area[2] == GUARD);
	knl_strncpy(s, "zz", 0);
	knl_strncpy(s, "zz", -1);
	EQ(area[0], 'a');

	EQ(knl_strcmp("", ""), 0);
	EQ(knl_strcmp("task", "task"), 0);
	EQ(knl_strcmp("a", "c"), -2);
	EQ(knl_strcmp("ab", "a"), 'b');
	EQ(knl_strcmp("a", "ab"), -'b');
	EQ(knl_strcmp("\xff", "\x01"), 254);
}

static BOOL bit_of( INT n )
{
	return (area[n / 8] >> (n & 7)) & 1;
}

static void set_and_clear_bits( void )
{
	INT	n, i, bad = 0;

	for ( n = 0; n < 40; n++ ) {
		fill(area, 8, 0);
		knl_bitset(area, n);
		for ( i = 0; i < 64; i++ ) {
			if ( bit_of(i) != (i == n) ) bad++;
		}
		fill(area, 8, 0xFF);
		knl_bitclr(area, n);
		for ( i = 0; i < 64; i++ ) {
			if ( bit_of(i) != (i != n) ) bad++;
		}
	}
	EQ(bad, 0);
	fill(area, 8, 0);
	knl_bitset(area, -1);
	knl_bitclr(area, -1);
	CHECK(holds(0, 8, 0));
}

/* Where the first set bit is, counting from offset */
static W first_set( INT offset, INT width )
{
	INT	i;

	for ( i = 0; i < width; i++ ) {
		if ( bit_of(offset + i) ) return i;
	}
	return -1;
}

static void search_bits( void )
{
	INT	bit, offset, width, bad = 0;

	/* One bit set anywhere at or after the start, and no bits at all */
	for ( offset = 0; offset < 20; offset++ ) {
		for ( bit = offset; bit <= 48; bit++ ) {
			fill(area, 8, 0);
			if ( bit < 48 ) knl_bitset(area, bit);
			for ( width = 0; width <= 40; width++ ) {
				if ( knl_bitsearch1(area, offset, width) != first_set(offset, width) ) bad++;
			}
		}
	}
	EQ(bad, 0);
	EQ(knl_bitsearch1(area, -1, 8), -1);
	EQ(knl_bitsearch1(area, 0, -1), -1);
}

static void search_past_earlier_bits( void )
{
	/* A set bit before the start, in the same byte */
	fill(area, 8, 0);
	knl_bitset(area, 0);
	EQ(knl_bitsearch1(area, 3, 20), -1);
	knl_bitset(area, 17);
	EQ(knl_bitsearch1(area, 3, 20), 14);
}

/* The same random operations through sys/queue.h and through Rust */
IMPORT void knl_rs_que_init( QUEUE *que );
IMPORT BOOL knl_rs_que_empty( const QUEUE *que );
IMPORT void knl_rs_que_insert( QUEUE *entry, QUEUE *que );
IMPORT void knl_rs_que_remove( QUEUE *entry );
IMPORT QUEUE* knl_rs_que_remove_next( QUEUE *que );

#define NODES	5		/* node 0 is the queue's head */

static QUEUE	cq[NODES], rq[NODES];

static INT node( const QUEUE *q, const QUEUE *base )
{
	return ( q == NULL )? -1: (INT)(q - base);
}

static void queues( void )
{
	BOOL	queued[NODES] = { FALSE };
	UW	seed = 1;
	INT	step, i, op, n, bad = 0;

	for ( i = 0; i < NODES; i++ ) {
		QueInit(&cq[i]);
		knl_rs_que_init(&rq[i]);
	}
	for ( step = 0; step < 2000; step++ ) {
		seed = seed * 1103515245 + 12345;
		op = (seed >> 16) % 3;
		n = 1 + (seed >> 20) % (NODES - 1);
		if ( op == 0 && !queued[n] ) {
			/* Before the head, or before another queued entry */
			i = (seed >> 24) % NODES;
			if ( !queued[i] ) i = 0;
			QueInsert(&cq[n], &cq[i]);
			knl_rs_que_insert(&rq[n], &rq[i]);
			queued[n] = TRUE;
		} else if ( op == 1 ) {
			QueRemove(&cq[n]);
			knl_rs_que_remove(&rq[n]);
			/* A removed entry keeps its old links */
			QueInit(&cq[n]);
			knl_rs_que_init(&rq[n]);
			queued[n] = FALSE;
		} else if ( op == 2 ) {
			QUEUE	*c = QueRemoveNext(&cq[0]);
			QUEUE	*r = knl_rs_que_remove_next(&rq[0]);

			if ( node(c, cq) != node(r, rq) ) bad++;
			if ( c != NULL ) {
				queued[c - cq] = FALSE;
				QueInit(c);
				knl_rs_que_init(&rq[c - cq]);
			}
		}
		if ( isQueEmpty(&cq[0]) != knl_rs_que_empty(&rq[0]) ) bad++;
		for ( i = 0; i < NODES; i++ ) {
			if ( node(cq[i].next, cq) != node(rq[i].next, rq)
			  || node(cq[i].prev, cq) != node(rq[i].prev, rq) ) bad++;
		}
	}
	EQ(bad, 0);
}

const TEST lib_tests[] = {
	{ "memory fill", set_memory },
	{ "memory copy", copy_memory },
	{ "strings", strings },
	{ "bit set and clear", set_and_clear_bits },
	{ "bit search", search_bits },
	{ "bit search past earlier bits", search_past_earlier_bits },
	{ "queues in C and Rust match", queues },
	{ NULL, NULL }
};
