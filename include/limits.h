/*
 * limits.h, Integer limits for TPCPU-CC.
 *
 * TPCPU is ILP32: char=8b, short=16b, int=long=32b.
 * No long long / 64-bit types
 */

#ifndef _TPCPU_LIMITS_H
#define _TPCPU_LIMITS_H

#define CHAR_BIT    8

#define SCHAR_MIN   (-128)
#define SCHAR_MAX   127
#define UCHAR_MAX   255
#define CHAR_MIN    SCHAR_MIN
#define CHAR_MAX    SCHAR_MAX

#define SHRT_MIN    (-32768)
#define SHRT_MAX    32767
#define USHRT_MAX   65535

#define INT_MIN     (-2147483647 - 1)
#define INT_MAX     2147483647
#define UINT_MAX    4294967295U

#define LONG_MIN    INT_MIN
#define LONG_MAX    INT_MAX
#define ULONG_MAX   UINT_MAX

/* RAND_MAX for stdlib.h rand() */
#define RAND_MAX    32767

#endif /* _TPCPU_LIMITS_H */
