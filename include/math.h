/*
 * math.h, math functions for TPCPU-CC.
 *
 * Fixed-point functions (legacy, tpcpu_* prefix).
 * IEEE 754 soft-float functions (standard C names).
 */

#ifndef _TPCPU_MATH_H
#define _TPCPU_MATH_H

/* IEEE 754 constants */
#define HUGE_VAL   ((float)0x7F800000u)
#define HUGE_VALF  ((float)0x7F800000u)
#define INFINITY   ((float)0x7F800000u)
#define NAN        ((float)0x7FC00000u)

/* Fixed-point math (legacy) */
int tpcpu_sin(int x);
int tpcpu_cos(int x);
int tpcpu_tan(int x);
int tpcpu_sqrt(int x);
int tpcpu_abs_f(int x);

/* IEEE 754 float math, basic (libc/math_float.c) */
float fabsf(float x);
float floorf(float x);
float ceilf(float x);
float roundf(float x);
float fmodf(float x, float y);
float sqrtf(float x);

/* IEEE 754 float math, extended (libc/math_lua.c) */
float sinf(float x);
float cosf(float x);
float tanf(float x);
float asinf(float x);
float acosf(float x);
float atanf(float x);
float atan2f(float y, float x);
float logf(float x);
float log2f(float x);
float log10f(float x);
float expf(float x);
float exp2f(float x);
float powf(float base, float exp);
float ldexpf(float x, int n);
float frexpf(float x, int *exp);

/* Double aliases, TPCPU has no double, these map to float variants */
#define fabs(x)      fabsf(x)
#define floor(x)     floorf(x)
#define ceil(x)      ceilf(x)
#define sqrt(x)      sqrtf(x)
#define fmod(x,y)    fmodf(x,y)
#define sin(x)       sinf(x)
#define cos(x)       cosf(x)
#define tan(x)       tanf(x)
#define asin(x)      asinf(x)
#define acos(x)      acosf(x)
#define atan(x)      atanf(x)
#define atan2(y,x)   atan2f(y,x)
#define log(x)       logf(x)
#define log2(x)      log2f(x)
#define log10(x)     log10f(x)
#define exp(x)       expf(x)
#define exp2(x)      exp2f(x)
#define pow(b,e)     powf(b,e)
#define ldexp(x,n)   ldexpf(x,n)
#define frexp(x,e)   frexpf(x,e)

#endif /* _TPCPU_MATH_H */
