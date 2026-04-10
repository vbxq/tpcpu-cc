/*
 * assert.h, minimal assert for TPCPU-CC.
 */

#ifndef _TPCPU_ASSERT_H
#define _TPCPU_ASSERT_H

extern void abort(void);

#ifdef NDEBUG
#define assert(expr) ((void)0)
#else
#define assert(expr) ((expr) ? (void)0 : abort())
#endif

#endif /* _TPCPU_ASSERT_H */
