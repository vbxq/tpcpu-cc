/*
 * stddef.h, standard type definitions for TPCPU-CC.
 *
 * Provides: size_t, ptrdiff_t, NULL, offsetof
 * TPCPU is ILP32: int = long = pointer = 4 bytes.
 */

#ifndef _TPCPU_STDDEF_H
#define _TPCPU_STDDEF_H

typedef unsigned int size_t;
#ifndef ptrdiff_t
typedef int          ptrdiff_t;
#endif

#define NULL ((void *)0)

/* offsetof: works because tpcpu-cc evaluates &((type*)0)->member at compile time */
#define offsetof(type, member) ((size_t)&((type *)0)->member)

#endif /* _TPCPU_STDDEF_H */
