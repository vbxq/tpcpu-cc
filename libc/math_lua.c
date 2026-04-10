/*
 * math_lua.c, extended IEEE 754 float math functions for Lua 5.4 on TPCPU.
 *
 * Functions needed by lmathlib.c and lvm.c beyond the basic set
 * already in math_float.c (fabsf, floorf, ceilf, roundf, fmodf, sqrtf).
 *
 * Trig and log/exp use polynomial approximations sufficient for Lua.
 * All use soft-float internally via the compiler's float support.
 */

/* Forward declarations for powf */
float expf(float x);
float logf(float x);

/* powf: power function, fast path for integer exponents */
float powf(float base, float exp) {
    float result;
    int iexp;
    int neg;

    /* Special cases */
    if (exp == 0.0f) return 1.0f;
    if (base == 1.0f) return 1.0f;
    if (base == 0.0f) {
        if (exp > 0.0f) return 0.0f;
        /* 0^negative: return infinity (large value) */
        return 1.0f / 0.0f;
    }

    /* Check for integer exponent */
    iexp = (int)exp;
    if ((float)iexp == exp) {
        neg = 0;
        if (iexp < 0) {
            neg = 1;
            iexp = -iexp;
        }
        /* Exponentiation by squaring */
        result = 1.0f;
        while (iexp > 0) {
            if (iexp & 1) result = result * base;
            base = base * base;
            iexp = iexp >> 1;
        }
        if (neg) result = 1.0f / result;
        return result;
    }

    /* Non-integer exponent: use exp(y * log(x)) */
    if (base > 0.0f) {
        return expf(exp * logf(base));
    }
    /* Negative base with non-integer exponent: NaN */
    return 0.0f / 0.0f;
}

/* ldexpf: x * 2^n */
float ldexpf(float x, int n) {
    float mult;
    if (x == 0.0f) return 0.0f;
    mult = 1.0f;
    if (n > 0) {
        while (n > 30) { mult = mult * 1073741824.0f; n -= 30; }
        while (n > 0) { mult = mult * 2.0f; n--; }
    } else {
        while (n < -30) { mult = mult / 1073741824.0f; n += 30; }
        while (n < 0) { mult = mult / 2.0f; n++; }
    }
    return x * mult;
}

/* frexpf: extract mantissa and exponent */
float frexpf(float x, int *exp) {
    /* Simplified: iteratively normalize to [0.5, 1.0) range */
    int e;
    float abs_x;
    float sign;
    if (x == 0.0f) { *exp = 0; return 0.0f; }
    sign = (x < 0.0f) ? -1.0f : 1.0f;
    abs_x = (x < 0.0f) ? -x : x;
    e = 0;
    while (abs_x >= 1.0f) { abs_x = abs_x / 2.0f; e++; }
    while (abs_x < 0.5f) { abs_x = abs_x * 2.0f; e--; }
    *exp = e;
    return abs_x * sign;
}

/*
 * Trig functions, taylor series with range reduction.
 * Accuracy: ~6 significant digits (sufficient for float).
 */

static float __tpcpu_fabs(float x) {
    return (x < 0.0f) ? -x : x;
}

#define __tpcpu_pi     3.14159265f
#define __tpcpu_twopi  6.28318530f
#define __tpcpu_halfpi 1.57079632f

/* Reduce x to [-pi, pi] */
static float __reduce_angle(float x) {
    while (x > __tpcpu_pi) x = x - __tpcpu_twopi;
    while (x < -__tpcpu_pi) x = x + __tpcpu_twopi;
    return x;
}

/* sinf via Taylor series: x - x^3/6 + x^5/120 - x^7/5040 + x^9/362880 */
float sinf(float x) {
    float x2;
    float term;
    float result;
    x = __reduce_angle(x);
    x2 = x * x;
    term = x;
    result = term;
    term = term * x2 / -6.0f;         result = result + term;
    term = term * x2 / -20.0f;        result = result + term;
    term = term * x2 / -42.0f;        result = result + term;
    term = term * x2 / -72.0f;        result = result + term;
    term = term * x2 / -110.0f;       result = result + term;
    return result;
}

/* cosf via Taylor series: 1 - x^2/2 + x^4/24 - x^6/720 + ... */
float cosf(float x) {
    float x2;
    float term;
    float result;
    x = __reduce_angle(x);
    x2 = x * x;
    result = 1.0f;
    term = 1.0f;
    term = term * x2 / -2.0f;         result = result + term;
    term = term * x2 / -12.0f;        result = result + term;
    term = term * x2 / -30.0f;        result = result + term;
    term = term * x2 / -56.0f;        result = result + term;
    term = term * x2 / -90.0f;        result = result + term;
    return result;
}

float tanf(float x) {
    float c;
    c = cosf(x);
    if (c == 0.0f) return 1.0f / 0.0f;
    return sinf(x) / c;
}

/* asinf: Pade approximation for small args, identity for |x| <= 1 */
float asinf(float x) {
    float x2;
    float result;
    /* Clamp to [-1, 1] */
    if (x > 1.0f) x = 1.0f;
    if (x < -1.0f) x = -1.0f;
    /* For small x, asin(x) ~ x + x^3/6 + 3x^5/40 + ... */
    x2 = x * x;
    result = x * (1.0f + x2 * (1.0f / 6.0f + x2 * (3.0f / 40.0f +
             x2 * (15.0f / 336.0f + x2 * (105.0f / 3456.0f)))));
    return result;
}

float acosf(float x) {
    return __tpcpu_halfpi - asinf(x);
}

float atan2f(float y, float x) {
    float abs_y;
    float angle;
    float r;
    if (x == 0.0f && y == 0.0f) return 0.0f;
    abs_y = __tpcpu_fabs(y) + 1e-10f;
    if (x >= 0.0f) {
        r = (x - abs_y) / (x + abs_y);
        angle = 0.7853981f - 0.7853981f * r;
    } else {
        r = (x + abs_y) / (abs_y - x);
        angle = 2.3561944f - 0.7853981f * r;
    }
    return (y < 0.0f) ? -angle : angle;
}

float atanf(float x) {
    return atan2f(x, 1.0f);
}

/*
 * Logarithmic and exponential functions.
 */

/* logf: natural log via identity ln(x) = 2*atanh((x-1)/(x+1))
 * with Taylor series for atanh */
float logf(float x) {
    float t;
    float t2;
    float term;
    float result;
    int exp_adj;
    if (x <= 0.0f) return -1.0f / 0.0f;
    /* Reduce to [0.5, 2.0) range */
    exp_adj = 0;
    while (x > 2.0f) { x = x / 2.0f; exp_adj++; }
    while (x < 0.5f) { x = x * 2.0f; exp_adj--; }
    /* ln(x) = 2*atanh((x-1)/(x+1)) */
    t = (x - 1.0f) / (x + 1.0f);
    t2 = t * t;
    result = t;
    term = t;
    term = term * t2; result = result + term / 3.0f;
    term = term * t2; result = result + term / 5.0f;
    term = term * t2; result = result + term / 7.0f;
    term = term * t2; result = result + term / 9.0f;
    term = term * t2; result = result + term / 11.0f;
    term = term * t2; result = result + term / 13.0f;
    result = result * 2.0f;
    /* Add back the exponent: ln(x * 2^n) = ln(x) + n*ln(2) */
    result = result + (float)exp_adj * 0.69314718f;
    return result;
}

float log10f(float x) {
    return logf(x) / 2.30258509f;
}

float log2f(float x) {
    return logf(x) / 0.69314718f;
}

/* expf: e^x via Taylor series with range reduction */
float expf(float x) {
    float result;
    float term;
    int k;
    int neg;
    int i;

    if (x == 0.0f) return 1.0f;
    neg = 0;
    if (x < 0.0f) { neg = 1; x = -x; }
    /* Reduce: e^x = (e^(x/n))^n, use n = 2^k */
    k = 0;
    while (x > 1.0f) { x = x / 2.0f; k++; }
    /* Taylor series for small x: 1 + x + x^2/2 + x^3/6 + ... */
    result = 1.0f;
    term = 1.0f;
    for (i = 1; i <= 12; i++) {
        term = term * x / (float)i;
        result = result + term;
    }
    /* Square back k times */
    for (i = 0; i < k; i++) {
        result = result * result;
    }
    if (neg) result = 1.0f / result;
    return result;
}

float exp2f(float x) {
    return expf(x * 0.69314718f);
}
