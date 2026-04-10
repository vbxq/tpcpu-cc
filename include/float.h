/*
 * float.h; IEEE 754 single-precision soft-float for TPCPU-CC.
 *
 * all functions operate on unsigned int bit patterns representing IEEE 754 binary32 values.
 * no host floating-point types are used
 *
 * Format: [sign:1][exponent:8][mantissa:23]
 * Bias: 127. Denormals are flushed to zero.
 */

#ifndef _TPCPU_FLOAT_H
#define _TPCPU_FLOAT_H

/* IEEE 754 single-precision constants (as bit patterns) */
#define FLT_EPSILON  0x34000000u  /* 2^-23 */
#define FLT_MAX      0x7F7FFFFFu  /* (2 - 2^-23) * 2^127 */
#define FLT_MIN      0x00800000u  /* 2^-126 (smallest normalized) */
#define INFINITY     0x7F800000u  /* +infinity */
#define NAN_BITS     0x7FC00000u  /* quiet NaN (canonical) */
#define FLT_MAX_EXP  128
#define FLT_MIN_EXP  (-125)
#define FLT_MANT_DIG 24
#define FLT_DIG      6
#define FLT_RADIX    2
#define FLT_ROUNDS   1
#define FLT_MAX_10_EXP 38
#define FLT_MIN_10_EXP (-37)
#define FLT_MAX_EXP_10 38

/* arithmetic */
unsigned int __sf_add(unsigned int a, unsigned int b);
unsigned int __sf_sub(unsigned int a, unsigned int b);
unsigned int __sf_mul(unsigned int a, unsigned int b);
unsigned int __sf_div(unsigned int a, unsigned int b);
unsigned int __sf_neg(unsigned int a);
unsigned int __sf_abs(unsigned int a);

/* Comparison (return 0 or 1) */
int __sf_eq(unsigned int a, unsigned int b);
int __sf_ne(unsigned int a, unsigned int b);
int __sf_lt(unsigned int a, unsigned int b);
int __sf_le(unsigned int a, unsigned int b);
int __sf_gt(unsigned int a, unsigned int b);
int __sf_ge(unsigned int a, unsigned int b);

/* Conversion */
unsigned int __sf_i2f(int a);
int __sf_f2i(unsigned int a);

/* Math */
unsigned int __sf_sqrt(unsigned int a);
unsigned int __sf_floor(unsigned int a);
unsigned int __sf_ceil(unsigned int a);
unsigned int __sf_round(unsigned int a);
unsigned int __sf_fmod(unsigned int a, unsigned int b);

#endif /* _TPCPU_FLOAT_H */
