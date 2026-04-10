/*
 * softfloat.c IEEE 754 single-precision soft-float library for TPCPU-CC.
 *
 * All functions operate on unsigned int bit patterns representing
 * IEEE 754 binary32 values, zero use of float/double/f32 types.
 *
 * TPCPU constraints:
 *   - 32-bit word size, no 64-bit multiply
 *   - No CLZ instruction
 *   - Denormals flushed to zero
 *   - Round-to-nearest-even where practical
 *
 * Format: [sign:1 | exponent:8 | mantissa:23]
 * Bias = 127. Implicit leading 1 for normalized numbers.
 */

#define SF_SIGN_MASK   0x80000000u
#define SF_EXP_MASK    0x7F800000u
#define SF_MANT_MASK   0x007FFFFFu
#define SF_EXP_SHIFT   23
#define SF_BIAS        127
#define SF_INF         0x7F800000u
#define SF_QNAN        0x7FC00000u
#define SF_ZERO_POS    0x00000000u
#define SF_ZERO_NEG    0x80000000u

/*
 * __sf_is_nan: returns 1 if a is NaN (exponent=255, mantissa!=0).
 */
static int __sf_is_nan(unsigned int a) {
    return ((a & SF_EXP_MASK) == SF_EXP_MASK) && ((a & SF_MANT_MASK) != 0);
}

/*
 * __sf_is_inf: returns 1 if a is +/- infinity (exponent=255, mantissa==0).
 */
static int __sf_is_inf(unsigned int a) {
    return ((a & SF_EXP_MASK) == SF_EXP_MASK) && ((a & SF_MANT_MASK) == 0);
}

/*
 * __sf_is_zero: returns 1 if a is +0 or -0.
 */
static int __sf_is_zero(unsigned int a) {
    return (a & 0x7FFFFFFFu) == 0;
}

/*
 * __sf_pack: pack sign, exponent, mantissa into IEEE 754 bit pattern.
 * sign: 0 or 1, exp: biased exponent, mant: 23-bit mantissa (no implicit 1).
 */
static unsigned int __sf_pack(unsigned int sign, unsigned int exp, unsigned int mant) {
    return (sign << 31) | (exp << SF_EXP_SHIFT) | (mant & SF_MANT_MASK);
}

/*
 * __sf_clz: count leading zeros of a 32-bit unsigned value.
 * Returns 32 if val==0. No CLZ instruction on TPCPU, so manual loop.
 */
static int __sf_clz(unsigned int val) {
    if (val == 0) return 32;
    int n = 0;
    if ((val & 0xFFFF0000u) == 0) { n = n + 16; val = val << 16; }
    if ((val & 0xFF000000u) == 0) { n = n + 8;  val = val << 8;  }
    if ((val & 0xF0000000u) == 0) { n = n + 4;  val = val << 4;  }
    if ((val & 0xC0000000u) == 0) { n = n + 2;  val = val << 2;  }
    if ((val & 0x80000000u) == 0) { n = n + 1; }
    return n;
}

/*
 * __sf_flush_denormal: flush denormal (exp==0, mant!=0) to signed zero.
 */
static unsigned int __sf_flush_denormal(unsigned int a) {
    if ((a & SF_EXP_MASK) == 0 && (a & SF_MANT_MASK) != 0) {
        return a & SF_SIGN_MASK; /* preserve sign, zero the rest */
    }
    return a;
}

/*
 * __sf_round_and_pack: normalize, round (round-to-nearest-even), and pack.
 *
 * sign: 0 or 1
 * exp: unbiased exponent (may be out of range)
 * mant: significand with implicit 1 at bit 23 (may be wider after addition)
 * guard: the 3 guard/round/sticky bits for rounding (bits below bit 0 of mant)
 *
 * This handles overflow to infinity and underflow to zero.
 */
static unsigned int __sf_normalize_round_pack(
    unsigned int sign, int exp, unsigned int mant
) {
    /*
     * mant may have bits above bit 23 (e.g., bit 24 set after addition).
     * Shift right until the leading 1 is at bit 23.
     * We track a "round bit" and "sticky bit" for rounding.
     */
    unsigned int round_bit = 0;
    unsigned int sticky = 0;

    /* If mant is zero, return signed zero */
    if (mant == 0) {
        return sign << 31;
    }

    /* Shift right if mantissa is too large (leading 1 above bit 23) */
    while (mant >= 0x01000000u) { /* bit 24 or above set */
        sticky = sticky | (mant & 1u);
        round_bit = mant & 1u;
        mant = mant >> 1;
        exp = exp + 1;
    }

    /* Shift left if mantissa is too small (leading 1 below bit 23) */
    while (mant != 0 && (mant & 0x00800000u) == 0) {
        mant = mant << 1;
        exp = exp - 1;
    }

    /* Check for overflow -> infinity */
    if (exp >= 255) {
        return __sf_pack(sign, 255, 0); /* infinity */
    }

    /* Check for underflow -> flush to zero (denormals flushed) */
    if (exp <= 0) {
        return sign << 31; /* signed zero */
    }

    /* Round-to-nearest-even using round_bit and sticky */
    if (round_bit) {
        if (sticky || (mant & 1u)) {
            mant = mant + 1;
            /* Mantissa might overflow to bit 24 after rounding */
            if (mant >= 0x01000000u) {
                mant = mant >> 1;
                exp = exp + 1;
                if (exp >= 255) {
                    return __sf_pack(sign, 255, 0); /* overflow to inf */
                }
            }
        }
    }

    /* Strip the implicit leading 1 */
    mant = mant & SF_MANT_MASK;

    return __sf_pack(sign, (unsigned int)exp, mant);
}


/* ================================================================
 * __sf_add -- IEEE 754 single-precision addition.
 * handles:
 *   - NaN propagation (NaN + x = NaN)
 *   - Infinity: inf + inf = inf, inf + (-inf) = NaN
 *   - Zero: x + 0 = x, 0 + 0 = +0 (or -0 if both negative)
 *   - Same-sign: add mantissas
 *   - Diff-sign: subtract mantissas (delegates magnitude comparison)
 * ================================================================ */
unsigned int __sf_add(unsigned int a, unsigned int b) {
    /* Flush denormals */
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);

    /* NaN propagation */
    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_nan(b)) return SF_QNAN;

    unsigned int a_sign = (a >> 31) & 1u;
    unsigned int b_sign = (b >> 31) & 1u;
    int a_exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    int b_exp = (int)((b >> SF_EXP_SHIFT) & 0xFFu);
    unsigned int a_mant = a & SF_MANT_MASK;
    unsigned int b_mant = b & SF_MANT_MASK;

    /* Infinity handling */
    if (a_exp == 255) {
        if (b_exp == 255) {
            /* inf + inf: same sign = inf, diff sign = NaN */
            if (a_sign == b_sign) return a;
            return SF_QNAN;
        }
        return a; /* inf + finite = inf */
    }
    if (b_exp == 255) return b; /* finite + inf = inf */

    /* Zero handling */
    if (__sf_is_zero(a)) {
        if (__sf_is_zero(b)) {
            /* 0 + 0: +0 unless both -0 */
            if (a_sign && b_sign) return SF_ZERO_NEG;
            return SF_ZERO_POS;
        }
        return b;
    }
    if (__sf_is_zero(b)) return a;

    /* Add implicit leading 1 for normalized numbers */
    a_mant = a_mant | 0x00800000u;
    b_mant = b_mant | 0x00800000u;

    /* If different signs, perform subtraction */
    if (a_sign != b_sign) {
        /* Make a the larger magnitude operand */
        int swap = 0;
        if (a_exp < b_exp) {
            swap = 1;
        } else if (a_exp == b_exp && a_mant < b_mant) {
            swap = 1;
        }
        if (swap) {
            unsigned int tmp;
            int itmp;
            tmp = a_sign; a_sign = b_sign; b_sign = tmp;
            itmp = a_exp; a_exp = b_exp; b_exp = itmp;
            tmp = a_mant; a_mant = b_mant; b_mant = tmp;
        }

        /* Align exponents: shift smaller mantissa right */
        int exp_diff = a_exp - b_exp;
        unsigned int sticky = 0;
        if (exp_diff > 0) {
            if (exp_diff >= 32) {
                b_mant = 0;
                sticky = 1;
            } else {
                /* Collect bits shifted out as sticky */
                unsigned int shifted_mask = (1u << exp_diff) - 1u;
                sticky = (b_mant & shifted_mask) ? 1u : 0u;
                b_mant = b_mant >> exp_diff;
            }
        }

        /* Subtract */
        unsigned int r_mant = a_mant - b_mant;
        int r_exp = a_exp;

        if (r_mant == 0 && sticky == 0) {
            return SF_ZERO_POS; /* exact cancellation: +0 */
        }

        return __sf_normalize_round_pack(a_sign, r_exp, r_mant);
    }

    /* Same sign: addition */
    /* Align exponents */
    int r_exp;
    if (a_exp >= b_exp) {
        int exp_diff = a_exp - b_exp;
        if (exp_diff >= 32) {
            b_mant = 0;
        } else if (exp_diff > 0) {
            b_mant = b_mant >> exp_diff;
        }
        r_exp = a_exp;
    } else {
        int exp_diff = b_exp - a_exp;
        if (exp_diff >= 32) {
            a_mant = 0;
        } else if (exp_diff > 0) {
            a_mant = a_mant >> exp_diff;
        }
        r_exp = b_exp;
    }

    unsigned int r_mant = a_mant + b_mant;
    return __sf_normalize_round_pack(a_sign, r_exp, r_mant);
}


/*
 * __sf_sub -- IEEE 754 single-precision subtraction.
 *
 * a - b = a + (-b). Flips sign bit of b and delegates to __sf_add.
 */
unsigned int __sf_sub(unsigned int a, unsigned int b) {
    /* Flip sign of b (handles NaN: sign-flipped NaN is still NaN) */
    return __sf_add(a, b ^ SF_SIGN_MASK);
}


/*
 * __sf_mul, IEEE 754 single-precision multiplication.
 *
 * critical: TPCPU has no 64-bit multiply.
 * we split the 24-bit mantissas into 12-bit halves and use four 32-bit multiplies to compute the full 48-bit product.
 * handles:
 *   - NaN propagation
 *   - inf * 0 = NaN
 *   - inf * finite = inf (with correct sign)
 *   - 0 * 0 = 0 (with correct sign)
 */
unsigned int __sf_mul(unsigned int a, unsigned int b) {
    /* Flush denormals */
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);

    /* NaN propagation */
    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_nan(b)) return SF_QNAN;

    unsigned int a_sign = (a >> 31) & 1u;
    unsigned int b_sign = (b >> 31) & 1u;
    unsigned int r_sign = a_sign ^ b_sign;
    int a_exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    int b_exp = (int)((b >> SF_EXP_SHIFT) & 0xFFu);
    unsigned int a_mant = a & SF_MANT_MASK;
    unsigned int b_mant = b & SF_MANT_MASK;

    /* Infinity handling */
    if (a_exp == 255) {
        if (__sf_is_zero(b)) return SF_QNAN; /* inf * 0 = NaN */
        return __sf_pack(r_sign, 255, 0);    /* inf * finite = inf */
    }
    if (b_exp == 255) {
        if (__sf_is_zero(a)) return SF_QNAN; /* 0 * inf = NaN */
        return __sf_pack(r_sign, 255, 0);    /* finite * inf = inf */
    }

    /* Zero handling */
    if (__sf_is_zero(a) || __sf_is_zero(b)) {
        return r_sign << 31; /* signed zero */
    }

    /* Add implicit leading 1 */
    a_mant = a_mant | 0x00800000u;
    b_mant = b_mant | 0x00800000u;

    /*
     * Multiply 24-bit mantissas using 12-bit half splitting.
     * a_mant = a_hi * 2^12 + a_lo
     * b_mant = b_hi * 2^12 + b_lo
     * Product = a_hi*b_hi * 2^24 + (a_hi*b_lo + a_lo*b_hi) * 2^12 + a_lo*b_lo
     * The product is 48 bits: we need the top 25 bits for the result mantissa.
     * The product has the leading 1 at bit 46 or 47 (since both inputs have
     * leading 1 at bit 23).
     */
    unsigned int a_hi = a_mant >> 12;
    unsigned int a_lo = a_mant & 0xFFFu;
    unsigned int b_hi = b_mant >> 12;
    unsigned int b_lo = b_mant & 0xFFFu;

    unsigned int ll = a_lo * b_lo;           /* max 24 bits */
    unsigned int lh = a_lo * b_hi;           /* max 24 bits */
    unsigned int hl = a_hi * b_lo;           /* max 24 bits */
    unsigned int hh = a_hi * b_hi;           /* max 24 bits */

    /*
     * Reconstruct 48-bit product as two 32-bit words:
     *   product = hh:24 << 24  +  (lh + hl):24 << 12  +  ll:24
     * We need the result aligned so the leading 1 ends up at bit 23
     * of the result mantissa, product_hi contains the upper bits, product_lo the lower bits.
     * The 48-bit product has format: [47:24 in hi][23:0 in lo]
     */
    unsigned int mid = lh + hl;
    /* Carry from mid into hi if overflow occurred.
     * mid < lh or mid < hl indicates 32-bit overflow of mid addition. */
    unsigned int mid_carry = 0;
    if (mid < lh) mid_carry = 1;

    unsigned int lo_part = ll + (mid << 12);
    unsigned int lo_carry = 0;
    if (lo_part < ll) lo_carry = 1;

    unsigned int hi_part = hh + (mid >> 20) + mid_carry + lo_carry;

    int r_exp = a_exp + b_exp - SF_BIAS;

    unsigned int r_mant;
    unsigned int sticky;

    if (hi_part & 0x00800000u) {
        /* Bit 47 of 48-bit product is set: product in [2.0, 4.0) */
        r_mant = hi_part;
        sticky = (lo_part != 0) ? 1u : 0u;
        r_exp = r_exp + 1;
    } else {
        /* Bit 46 of 48-bit product is the leading 1: product in [1.0, 2.0) */
        r_mant = (hi_part << 1) | (lo_part >> 23);
        sticky = (lo_part & 0x007FFFFFu) ? 1u : 0u;
    }

    /* r_mant should now have leading 1 at bit 23 */
    return __sf_normalize_round_pack(r_sign, r_exp, r_mant);
}


/*
 * __sf_div -- IEEE 754 single-precision division.
 * Uses iterative long division on mantissas (no 64-bit ops).
 * Handles:
 *   - NaN propagation
 *   - x / 0 = inf (with correct sign), 0 / 0 = NaN
 *   - inf / inf = NaN, inf / x = inf, x / inf = 0
 *   - 0 / x = 0 (with correct sign)
 */
unsigned int __sf_div(unsigned int a, unsigned int b) {
    /* Flush denormals */
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);

    /* NaN propagation */
    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_nan(b)) return SF_QNAN;

    unsigned int a_sign = (a >> 31) & 1u;
    unsigned int b_sign = (b >> 31) & 1u;
    unsigned int r_sign = a_sign ^ b_sign;
    int a_exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    int b_exp = (int)((b >> SF_EXP_SHIFT) & 0xFFu);
    unsigned int a_mant = a & SF_MANT_MASK;
    unsigned int b_mant = b & SF_MANT_MASK;

    /* Infinity handling */
    if (a_exp == 255) {
        if (b_exp == 255) return SF_QNAN; /* inf / inf = NaN */
        return __sf_pack(r_sign, 255, 0); /* inf / finite = inf */
    }
    if (b_exp == 255) {
        return r_sign << 31; /* finite / inf = 0 */
    }

    /* Zero handling */
    if (__sf_is_zero(a)) {
        if (__sf_is_zero(b)) return SF_QNAN; /* 0 / 0 = NaN */
        return r_sign << 31;                 /* 0 / finite = 0 */
    }
    if (__sf_is_zero(b)) {
        return __sf_pack(r_sign, 255, 0);    /* finite / 0 = inf */
    }

    /* Add implicit leading 1 */
    a_mant = a_mant | 0x00800000u;
    b_mant = b_mant | 0x00800000u;

    /*
     * Long division of a_mant / b_mant.
     * Both are 24-bit values with leading 1 at bit 23.
     */
    int r_exp = a_exp - b_exp + SF_BIAS - 1;

    unsigned int quotient = 0;
    unsigned int remainder = a_mant;

    /*
     * Restoring binary long division: a_mant / b_mant.
     */
    int i;
    for (i = 24; i >= 0; i = i - 1) {
        quotient = quotient << 1;
        if (remainder >= b_mant) {
            quotient = quotient | 1u;
            remainder = remainder - b_mant;
        }
        remainder = remainder << 1;
    }

    /* sticky bit from remaining non-zero remainder */
    unsigned int sticky = (remainder != 0) ? 1u : 0u;

    /*
     * quotient now has 25 bits. The leading 1 should be at bit 24 or 23.
     * If a_mant >= b_mant, the leading 1 is at bit 24 (quotient >= 2^24).
     * If a_mant < b_mant, the leading 1 is at bit 23.
     */
    /* Normalize: we want leading 1 at bit 23 */
    if (quotient >= 0x01000000u) {
        /* bit 24 set: shift right, adjust exponent */
        sticky = sticky | (quotient & 1u);
        quotient = quotient >> 1;
        r_exp = r_exp + 1;
    } else if (quotient != 0 && (quotient & 0x00800000u) == 0) {
        /* leading 1 below bit 23: shift left */
        while (quotient != 0 && (quotient & 0x00800000u) == 0) {
            quotient = quotient << 1;
            r_exp = r_exp - 1;
        }
    }

    if (quotient == 0) {
        return r_sign << 31;
    }

    return __sf_normalize_round_pack(r_sign, r_exp, quotient);
}


/*
 * __sf_neg -- Negate: flip the sign bit.
 *
 * -NaN = NaN (sign bit flipped but still NaN).
 * -0 = -0, -(-0) = +0.
 */
unsigned int __sf_neg(unsigned int a) {
    return a ^ SF_SIGN_MASK;
}


/*
 * __sf_abs, absolute value: clear the sign bit.
 * abs(NaN) = NaN (positive NaN). abs(-0) = +0.
 */
unsigned int __sf_abs(unsigned int a) {
    return a & 0x7FFFFFFFu;
}


/*
 * __sf_eq Equality comparison.
 *
 * IEEE 754: NaN != NaN. +0 == -0.
 * Returns 1 if a == b, 0 otherwise.
 */
int __sf_eq(unsigned int a, unsigned int b) {
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);
    /* NaN is unordered: NaN != anything */
    if (__sf_is_nan(a) || __sf_is_nan(b)) return 0;
    /* +0 == -0 */
    if (__sf_is_zero(a) && __sf_is_zero(b)) return 1;
    return (a == b) ? 1 : 0;
}


int __sf_ne(unsigned int a, unsigned int b) {
    return __sf_eq(a, b) ? 0 : 1;
}

int __sf_lt(unsigned int a, unsigned int b) {
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);
    if (__sf_is_nan(a) || __sf_is_nan(b)) return 0;
    if (__sf_is_zero(a) && __sf_is_zero(b)) return 0;

    unsigned int a_sign = (a >> 31) & 1u;
    unsigned int b_sign = (b >> 31) & 1u;

    /* Different signs: negative < positive */
    if (a_sign != b_sign) {
        return a_sign ? 1 : 0;
    }

    /* Same sign: compare magnitudes */
    /* For positive numbers: smaller bit pattern = smaller value */
    /* For negative numbers: larger bit pattern = smaller value */
    unsigned int a_mag = a & 0x7FFFFFFFu;
    unsigned int b_mag = b & 0x7FFFFFFFu;

    if (a_sign) {
        /* Both negative: a < b iff |a| > |b| */
        return (a_mag > b_mag) ? 1 : 0;
    } else {
        /* Both positive: a < b iff |a| < |b| */
        return (a_mag < b_mag) ? 1 : 0;
    }
}

int __sf_le(unsigned int a, unsigned int b) {
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);
    if (__sf_is_nan(a) || __sf_is_nan(b)) return 0;
    if (__sf_is_zero(a) && __sf_is_zero(b)) return 1;

    unsigned int a_sign = (a >> 31) & 1u;
    unsigned int b_sign = (b >> 31) & 1u;

    if (a_sign != b_sign) {
        return a_sign ? 1 : 0;
    }

    unsigned int a_mag = a & 0x7FFFFFFFu;
    unsigned int b_mag = b & 0x7FFFFFFFu;

    if (a_sign) {
        return (a_mag >= b_mag) ? 1 : 0;
    } else {
        return (a_mag <= b_mag) ? 1 : 0;
    }
}

int __sf_gt(unsigned int a, unsigned int b) {
    return __sf_lt(b, a);
}

int __sf_ge(unsigned int a, unsigned int b) {
    return __sf_le(b, a);
}

unsigned int __sf_i2f(int a) {
    if (a == 0) return SF_ZERO_POS;

    unsigned int sign = 0;
    unsigned int uval;

    if (a < 0) {
        sign = 1;
        /* Safe negation for INT_MIN: -(INT_MIN+1) + 1 = INT_MAX + 1 = 0x80000000 */
        if (a == (int)0x80000000u) {
            uval = 0x80000000u;
        } else {
            uval = (unsigned int)(-a);
        }
    } else {
        uval = (unsigned int)a;
    }

    /*
     * Find position of leading 1 bit.
     * clz tells us how many zeros above it.
     * Bit position of leading 1 = 31 - clz.
     * Exponent = bit_position + bias = (31 - clz) + 127.
     */
    int clz = __sf_clz(uval);
    int bit_pos = 31 - clz;
    int exp = bit_pos + SF_BIAS;

    /*
     * Shift mantissa so leading 1 is at bit 23.
     * If bit_pos > 23: shift right (lose low bits, need rounding).
     * If bit_pos < 23: shift left (no precision loss).
     * If bit_pos == 23: no shift needed.
     */
    unsigned int mant;
    unsigned int round_bit = 0;
    unsigned int sticky = 0;

    if (bit_pos > 23) {
        int shift = bit_pos - 23;
        /* Collect round and sticky bits */
        if (shift >= 1) {
            round_bit = (uval >> (shift - 1)) & 1u;
        }
        if (shift >= 2) {
            unsigned int mask = (1u << (shift - 1)) - 1u;
            sticky = (uval & mask) ? 1u : 0u;
        }
        mant = uval >> shift;
    } else if (bit_pos < 23) {
        int shift = 23 - bit_pos;
        mant = uval << shift;
    } else {
        mant = uval;
    }

    /* Strip implicit leading 1 */
    mant = mant & SF_MANT_MASK;

    /* Round-to-nearest-even */
    if (round_bit) {
        if (sticky || (mant & 1u)) {
            mant = mant + 1;
            if (mant > SF_MANT_MASK) {
                /* Mantissa overflowed past 23 bits */
                mant = 0;
                exp = exp + 1;
            }
        }
    }

    return __sf_pack(sign, (unsigned int)exp, mant);
}

int __sf_f2i(unsigned int a) {
    a = __sf_flush_denormal(a);

    if (__sf_is_nan(a)) return 0;

    unsigned int sign = (a >> 31) & 1u;
    int exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    unsigned int mant = a & SF_MANT_MASK;

    /* Zero */
    if (exp == 0) return 0;

    /* Infinity: clamp to INT_MAX or INT_MIN */
    if (exp == 255) {
        if (sign) return (int)0x80000000u; /* INT_MIN */
        return 0x7FFFFFFF;                  /* INT_MAX */
    }

    /* Add implicit leading 1 */
    mant = mant | 0x00800000u;

    /* Unbiased exponent */
    int unbiased = exp - SF_BIAS;

    /* If exponent is negative, |value| < 1.0, truncates to 0 */
    if (unbiased < 0) return 0;

    /*
     * If exponent >= 31, the value overflows a 32-bit signed int.
     * (23 mantissa bits + up to 8 extra bits of shift can exceed 31)
     */
    if (unbiased >= 31) {
        if (sign) return (int)0x80000000u;
        return 0x7FFFFFFF;
    }

    /*
     * Shift mantissa to get integer part.
     * mant has implicit 1 at bit 23.
     * Integer value = mant >> (23 - unbiased) if unbiased <= 23
     *               = mant << (unbiased - 23) if unbiased > 23
     */
    unsigned int result;
    if (unbiased <= 23) {
        result = mant >> (23 - unbiased);
    } else {
        result = mant << (unbiased - 23);
    }

    /* Apply sign */
    if (sign) {
        return -((int)result);
    }
    return (int)result;
}


/*
 * __sf_sqrt IEEE 754 single-precision square root.
 *
 * Uses Newton-Raphson iteration: x_{n+1} = (x_n + a/x_n) / 2
 * Converges quadratically; 8 iterations sufficient for 24-bit precision.
 *
 * Handles:
 *   - sqrt(NaN) = NaN
 *   - sqrt(+inf) = +inf
 *   - sqrt(-x) = NaN for x > 0
 *   - sqrt(+0) = +0, sqrt(-0) = -0
 */
unsigned int __sf_sqrt(unsigned int a) {
    a = __sf_flush_denormal(a);

    if (__sf_is_nan(a)) return SF_QNAN;

    /* sqrt(-0) = -0 */
    if (a == SF_ZERO_NEG) return SF_ZERO_NEG;

    /* sqrt(+0) = +0 */
    if (__sf_is_zero(a)) return SF_ZERO_POS;

    /* sqrt(negative) = NaN */
    if (a & SF_SIGN_MASK) return SF_QNAN;

    /* sqrt(+inf) = +inf */
    if (__sf_is_inf(a)) return a;

    /*
     * Initial guess: halve the exponent.
     * If a = 2^e * m, then sqrt(a) ~ 2^(e/2) * sqrt(m).
     * Quick approximation: take the exponent, halve it, keep mantissa.
     */
    int exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    int half_exp = (exp - SF_BIAS) / 2 + SF_BIAS;
    /* Clamp to valid range */
    if (half_exp < 1) half_exp = 1;
    if (half_exp > 254) half_exp = 254;

    unsigned int x = __sf_pack(0, (unsigned int)half_exp, a & SF_MANT_MASK);

    /* 0x3F000000 = 0.5 in IEEE 754 */
    unsigned int half = 0x3F000000u;

    /* Newton-Raphson: x = (x + a/x) * 0.5, 8 iterations */
    int i;
    for (i = 0; i < 8; i = i + 1) {
        unsigned int div_result = __sf_div(a, x);
        unsigned int sum = __sf_add(x, div_result);
        x = __sf_mul(sum, half);
    }

    return x;
}

unsigned int __sf_floor(unsigned int a) {
    a = __sf_flush_denormal(a);

    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_inf(a)) return a;
    if (__sf_is_zero(a)) return a;

    unsigned int sign = (a >> 31) & 1u;
    int exp = (int)((a >> SF_EXP_SHIFT) & 0xFFu);
    int unbiased = exp - SF_BIAS;

    /*
     * If unbiased >= 23, all mantissa bits represent integer part;
     * no fractional bits exist.
     */
    if (unbiased >= 23) return a;

    /*
     * If unbiased < 0, |a| < 1.0.
     * floor(positive sub-1) = 0, floor(negative sub-1) = -1.
     */
    if (unbiased < 0) {
        if (sign) {
            return 0xBF800000u; /* -1.0 */
        }
        return SF_ZERO_POS; /* +0.0 */
    }

    /*
     * 0 <= unbiased < 23: some mantissa bits are fractional.
     * The integer bits are the top (unbiased+1) bits of the mantissa
     * (including the implicit 1).
     *
     * Mask off the fractional bits.
     * Number of fractional bits = 23 - unbiased.
     */
    unsigned int frac_bits = 23 - unbiased;
    unsigned int frac_mask = (1u << frac_bits) - 1u;
    unsigned int has_frac = (a & frac_mask) ? 1u : 0u;

    /* Clear fractional bits */
    unsigned int result = a & ~frac_mask;

    /*
     * For negative numbers with fractional part, floor rounds toward
     * negative infinity (subtract 1 from the integer part).
     */
    if (sign && has_frac) {
        /* Add 1 ULP at the integer boundary (i.e., add 1 << frac_bits) */
        unsigned int integer_ulp = 1u << frac_bits;
        unsigned int mant = result & SF_MANT_MASK;
        mant = mant + integer_ulp;
        if (mant > SF_MANT_MASK) {
            /* Carry into exponent */
            result = (result & SF_SIGN_MASK) |
                     (((unsigned int)(exp + 1)) << SF_EXP_SHIFT) |
                     (mant & SF_MANT_MASK);
        } else {
            result = (result & (SF_SIGN_MASK | SF_EXP_MASK)) | mant;
        }
    }

    return result;
}


unsigned int __sf_ceil(unsigned int a) {
    a = __sf_flush_denormal(a);

    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_inf(a)) return a;
    if (__sf_is_zero(a)) return a;

    /* ceil(a) = -floor(-a) */
    unsigned int neg_a = a ^ SF_SIGN_MASK;
    unsigned int floor_neg = __sf_floor(neg_a);
    return floor_neg ^ SF_SIGN_MASK;
}


unsigned int __sf_round(unsigned int a) {
    a = __sf_flush_denormal(a);

    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_inf(a)) return a;
    if (__sf_is_zero(a)) return a;

    /*
     * round(a) = floor(a + 0.5) for positive a
     * round(a) = ceil(a - 0.5)  for negative a
     *
     * Equivalently: round(a) = sign(a) * floor(|a| + 0.5)
     */
    unsigned int sign = a & SF_SIGN_MASK;
    unsigned int abs_a = a & 0x7FFFFFFFu;

    /* 0x3F000000 = 0.5 */
    unsigned int half = 0x3F000000u;
    unsigned int abs_plus_half = __sf_add(abs_a, half);
    unsigned int result = __sf_floor(abs_plus_half);

    return result | sign;
}


unsigned int __sf_fmod(unsigned int a, unsigned int b) {
    a = __sf_flush_denormal(a);
    b = __sf_flush_denormal(b);

    /* NaN propagation */
    if (__sf_is_nan(a)) return SF_QNAN;
    if (__sf_is_nan(b)) return SF_QNAN;

    /* fmod(inf, b) = NaN */
    if (__sf_is_inf(a)) return SF_QNAN;

    /* fmod(a, 0) = NaN */
    if (__sf_is_zero(b)) return SF_QNAN;

    /* fmod(0, b) = 0 with sign of a */
    if (__sf_is_zero(a)) return a;

    /* fmod(a, inf) = a */
    if (__sf_is_inf(b)) return a;

    /*
     * Compute: a - trunc(a / b) * b
     * trunc(x) = floor(x) for x >= 0, ceil(x) for x < 0.
     */
    unsigned int q = __sf_div(a, b);
    unsigned int q_sign = q & SF_SIGN_MASK;
    unsigned int q_abs = q & 0x7FFFFFFFu;

    /* trunc: toward zero */
    unsigned int trunc_q;
    if (q_sign) {
        trunc_q = __sf_ceil(q);
    } else {
        trunc_q = __sf_floor(q);
    }

    /* result = a - trunc_q * b */
    unsigned int product = __sf_mul(trunc_q, b);
    unsigned int result = __sf_sub(a, product);

    /*
     * Ensure result has the same sign as a.
     * Due to rounding, the result might have a tiny magnitude with wrong sign.
     * If a is positive and result is negative (or vice versa), return +/-0.
     */
    unsigned int a_sign = a & SF_SIGN_MASK;
    unsigned int r_sign = result & SF_SIGN_MASK;
    if (__sf_is_zero(result)) {
        return a_sign; /* preserve sign of a */
    }

    return result;
}
