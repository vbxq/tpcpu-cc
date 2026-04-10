/*
 * math.c, fixed-point math functions for TPCPU.
 *
 * all functions operate on fixed-point integers (int).
 * Default precision: 15 bits (1.0 = 32768).
 * Port of CBAS stdlib_math.hbas Taylor series.
 *
 * tpcpu_sin, tpcpu_cos, tpcpu_tan: Taylor series approximations.
 * tpcpu_sqrt: uses TPCPU sqrtf instruction (opcode 79).
 * tpcpu_abs_f: fixed-point absolute value.
 */

/* fixed-point precision (default 15 bits) */
#define FP_PREC 15
#define FP_ONE (1 << FP_PREC)

/* Fixed-point multiply: (a * b) >> PREC
 * 32-bit only, split into hi/lo halves to avoid overflow.
 * result = (a_hi*b_hi)<<(32-P) + (a_hi*b_lo + a_lo*b_hi)>>(P-16) + (a_lo*b_lo)>>P */
static int fpmul(int a, int b) {
    int sign = 1;
    unsigned ua, ub;
    if (a < 0) { sign = -sign; ua = (unsigned)(-a); } else { ua = (unsigned)a; }
    if (b < 0) { sign = -sign; ub = (unsigned)(-b); } else { ub = (unsigned)b; }

    unsigned a_hi = ua >> 16;
    unsigned a_lo = ua & 0xFFFFu;
    unsigned b_hi = ub >> 16;
    unsigned b_lo = ub & 0xFFFFu;

    /* each partial product fits in 32 bits (16-bit * 16-bit) */
    unsigned lo_lo = a_lo * b_lo;
    unsigned hi_lo = a_hi * b_lo;
    unsigned lo_hi = a_lo * b_hi;
    unsigned hi_hi = a_hi * b_hi;

    /* combine: result = (hi_hi << 32 + (hi_lo + lo_hi) << 16 + lo_lo) >> 15 */
    unsigned result = lo_lo >> FP_PREC;
    result = result + (hi_lo << 1); /* hi_lo << (16-15) = hi_lo << 1 */
    result = result + (lo_hi << 1);
    result = result + (hi_hi << 17); /* hi_hi << (32-15) = hi_hi << 17 */

    if (sign < 0) return -(int)result;
    return (int)result;
}

/* fixed-point divide: (a << PREC) / b */
static int fpdiv(int a, int b) {
    if (b == 0) return 0;
    int sign = 1;
    unsigned ua;
    unsigned ub;
    if (a < 0) { sign = -sign; ua = (unsigned)(-a); } else { ua = (unsigned)a; }
    if (b < 0) { sign = -sign; ub = (unsigned)(-b); } else { ub = (unsigned)b; }

    /* shift a left by PREC bits, but we need to avoid overflow.
     * split: (ua << PREC) / ub */
    unsigned q = (ua / ub) << FP_PREC;
    unsigned r = ua % ub;
    q = q + ((r << FP_PREC) / ub);

    if (sign < 0) return -(int)q;
    return (int)q;
}

/* PI in fixed-point Q15 = 3.14159... * 32768 = 102944 (approx) */
/* More precisely: PI as Q29 = 1686629717, shifted right by (29-15) = 14 */
static int fp_pi(void) {
    return (int)(1686629717u >> 14);
}

/* wrap x to [-pi, pi] */
static int wrap_pi(int x) {
    int pi = fp_pi();
    int two_pi = pi * 2;
    while (x > pi) x = x - two_pi;
    while (x < -pi) x = x + two_pi;
    return x;
}

/* Wrap x to [-pi/2, pi/2] */
static int wrap_half_pi(int x) {
    int pi = fp_pi();
    int hpi = pi >> 1;
    while (x > hpi) x = x - pi;
    while (x < -hpi) x = x + pi;
    return x;
}

/*
 * Taylor series for sin(x) around 0:
 * sin(x) = x - x^3/6 + x^5/120 - x^7/5040
 */
static int sin_taylor(int x) {
    int x2 = fpmul(x, x);
    int x4 = fpmul(x2, x2);

    /* term1 = x */
    int term1 = x;
    /* term2 = -x^3/6 = -x * x2 / 6 */
    int term2 = -fpdiv(fpmul(x, x2), 6 << FP_PREC);
    /* term3 = x^5/120 = x * x4 / 120 */
    int term3 = fpdiv(fpmul(x, x4), 120 << FP_PREC);
    /* term4 = -x^7/5040 = -x * x2 * x4 / 5040 */
    int term4 = -fpdiv(fpmul(x, fpmul(x2, x4)), 5040 << FP_PREC);

    return term1 + term2 + term3 + term4;
}

/*
 * Taylor series for tan(x) around 0:
 * tan(x) = x + x^3/3 + 2x^5/15 + 17x^7/315
 */
static int tan_taylor(int x) {
    int x2 = fpmul(x, x);
    int x3 = fpmul(x2, x);
    int x5 = fpmul(x3, x2);
    int x7 = fpmul(x5, x2);

    int result = x;
    result = result + fpdiv(x3, 3 << FP_PREC);
    result = result + fpdiv(fpmul(2 << FP_PREC, x5), 15 << FP_PREC);
    result = result + fpdiv(fpmul(17 << FP_PREC, x7), 315 << FP_PREC);
    return result;
}

int tpcpu_sin(int x) {
    x = wrap_pi(x);
    int pi = fp_pi();
    int hpi = pi >> 1;
    if (x > hpi) {
        x = pi - x;
    } else if (x < -hpi) {
        x = -(pi + x);
    }
    return sin_taylor(x);
}

int tpcpu_cos(int x) {
    return tpcpu_sin(x + (fp_pi() >> 1));
}

int tpcpu_tan(int x) {
    x = wrap_half_pi(x);
    return tan_taylor(x);
}

int tpcpu_abs_f(int x) {
    if (x < 0) return -x;
    return x;
}

/* tpcpu_sqrt uses the sqrtf instruction (opcode 79).
 * sqrtf takes a fixed-point value and returns fixed-point sqrt.
 * Since our __asm__ can't do operand binding, we provide a C stub
 * that could be replaced by an ASM version if needed.
 */
int tpcpu_sqrt(int x) {
    if (x <= 0) return 0;
    /* Newton's method for fixed-point sqrt:
     * Start with initial guess, iterate: guess = (guess + x/guess) / 2 */
    int guess = x >> 1;
    if (guess == 0) guess = 1 << FP_PREC;
    int i = 0;
    while (i < 16) {
        int next = (guess + fpdiv(x, guess)) >> 1;
        if (next == guess) break;
        guess = next;
        i = i + 1;
    }
    return guess;
}
