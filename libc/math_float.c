/*
 * math_float.c, IEEE 754 float math wrappers for TPCPU-CC.
 *
 * Thin wrappers around the __sf_* soft-float library functions.
 * These allow users to call standard C math functions like fabsf(), sqrtf(), etc.
 * Internally, float is passed/returned as unsigned int bit patterns.
 */

extern unsigned int __sf_abs(unsigned int a);
extern unsigned int __sf_floor(unsigned int a);
extern unsigned int __sf_ceil(unsigned int a);
extern unsigned int __sf_round(unsigned int a);
extern unsigned int __sf_fmod(unsigned int a, unsigned int b);
extern unsigned int __sf_sqrt(unsigned int a);

float fabsf(float x) {
    return __sf_abs(x);
}

float floorf(float x) {
    return __sf_floor(x);
}

float ceilf(float x) {
    return __sf_ceil(x);
}

float roundf(float x) {
    return __sf_round(x);
}

float fmodf(float x, float y) {
    return __sf_fmod(x, y);
}

float sqrtf(float x) {
    return __sf_sqrt(x);
}
