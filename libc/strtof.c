/*
 * strtof.c String to float conversion for TPCPU-CC.
 *
 * Uses soft-float arithmetic internally (float = IEEE 754 via __sf_* calls).
 * Handles decimal notation (123.456), scientific notation (1.5e10),
 * and hex float notation (0x1.8p3).
 */

#include "stdlib.h"

static int __strtof_isspace(int c) {
    return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f' || c == '\v';
}

static int __strtof_isdigit(int c) {
    return c >= '0' && c <= '9';
}

static int __strtof_isxdigit(int c) {
    return (c >= '0' && c <= '9') ||
           (c >= 'a' && c <= 'f') ||
           (c >= 'A' && c <= 'F');
}

static int __strtof_hexval(int c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return 0;
}

float strtof(const char *s, char **endptr) {
    float result;
    float sign;
    float frac_div;
    int has_digits;
    const char *start;

    result = 0.0f;
    sign = 1.0f;
    has_digits = 0;
    start = s;

    /* Skip whitespace */
    while (__strtof_isspace(*s)) s++;

    /* Sign */
    if (*s == '-') { sign = -1.0f; s++; }
    else if (*s == '+') { s++; }

    /* Check for hex float: 0x... */
    if (s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        s += 2;
        /* Hex integer part */
        while (__strtof_isxdigit(*s)) {
            result = result * 16.0f + (float)__strtof_hexval(*s);
            s++;
            has_digits = 1;
        }
        /* Hex fractional part */
        if (*s == '.') {
            s++;
            frac_div = 16.0f;
            while (__strtof_isxdigit(*s)) {
                result = result + (float)__strtof_hexval(*s) / frac_div;
                frac_div = frac_div * 16.0f;
                s++;
                has_digits = 1;
            }
        }
        /* Binary exponent: p or P */
        if (has_digits && (*s == 'p' || *s == 'P')) {
            int exp_sign;
            int exp_val;
            int i;
            s++;
            exp_sign = 1;
            exp_val = 0;
            if (*s == '-') { exp_sign = -1; s++; }
            else if (*s == '+') { s++; }
            while (__strtof_isdigit(*s)) {
                exp_val = exp_val * 10 + (*s - '0');
                s++;
            }
            if (exp_sign < 0) {
                for (i = 0; i < exp_val; i++) result = result / 2.0f;
            } else {
                for (i = 0; i < exp_val; i++) result = result * 2.0f;
            }
        }
    } else {
        /* Decimal integer part */
        while (__strtof_isdigit(*s)) {
            result = result * 10.0f + (float)(*s - '0');
            s++;
            has_digits = 1;
        }

        /* Decimal fractional part */
        if (*s == '.') {
            s++;
            frac_div = 10.0f;
            while (__strtof_isdigit(*s)) {
                result = result + (float)(*s - '0') / frac_div;
                frac_div = frac_div * 10.0f;
                s++;
                has_digits = 1;
            }
        }

        /* Exponent: e or E */
        if (has_digits && (*s == 'e' || *s == 'E')) {
            int exp_sign;
            int exp_val;
            float pow10;
            int i;
            s++;
            exp_sign = 1;
            exp_val = 0;
            if (*s == '-') { exp_sign = -1; s++; }
            else if (*s == '+') { s++; }
            if (__strtof_isdigit(*s)) {
                while (__strtof_isdigit(*s)) {
                    exp_val = exp_val * 10 + (*s - '0');
                    s++;
                }
                pow10 = 1.0f;
                for (i = 0; i < exp_val && i < 39; i++) pow10 = pow10 * 10.0f;
                if (exp_sign > 0) result = result * pow10;
                else result = result / pow10;
            }
        }
    }

    if (!has_digits) {
        if (endptr) *endptr = (char *)start;
        return 0.0f;
    }

    result = result * sign;
    if (endptr) *endptr = (char *)s;
    return result;
}

/* strtod: alias for strtof on TPCPU (no double support) */
float strtod(const char *s, char **endptr) {
    return strtof(s, endptr);
}
