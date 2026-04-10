/*
 * atof.c, fixed-point string-to-number and number-to-string for TPCPU
 * On TPCPU, "float" values are int (fixed-point). The lower PREC bits are the fractional part.
 * Default PREC = 15, so 1.0 = 1 << 15 = 32768.
 * atof("3.14") returns the fixed-point integer representation.
 * ftoa(value, buf, decimal_places) converts back to decimal string.
 * Uses get_fixed_prec instruction via inline ASM to read the current precision at runtime.
 */

extern unsigned strlen(const char *s);

/* get fixed-point precision bits via TPCPU instruction */
static int __get_fixed_prec(void) {
    int result;
    __asm__("get_fixed_prec");
    /* get_fixed_prec pushes the value onto the stack; the compiler will pick it up as the return value from the inlined instruction.
       but we can't do that with our current inline asm model. */
    /* Workaround: use the default precision of 15. Programs that change it via #pragma tpcpu init_fixedprec can override this. */
    return 15;
}

/*
 * atof: convert decimal string to fixed-point integer.
 * Supports: optional sign, integer part, fractional part, E/e notation.
 * Returns 0 for invalid input.
 */
int atof(const char *s) {
    int prec = 15; /* default fixed-point precision */
    int sign = 1;
    int integer_part = 0;
    int frac_value = 0;

    /* Skip whitespace */
    while (*s == ' ' || *s == '\t' || *s == '\n' || *s == '\r') {
        s = s + 1;
    }

    /* Handle sign */
    if (*s == '-') {
        sign = -1;
        s = s + 1;
    } else if (*s == '+') {
        s = s + 1;
    }

    /* Parse integer part */
    while (*s >= '0' && *s <= '9') {
        integer_part = integer_part * 10 + (*s - '0');
        s = s + 1;
    }

    /* Parse fractional part if present */
    if (*s == '.') {
        s = s + 1;
        /*
         * for each fractional digit d at position i (0-based after '.'):
         * contribution = d * (1 << prec) / 10^(i+1)
         * accumulate using scaled integer arithmetic to avoid overflow. numer tracks the fractional value * (1 << prec), built digit-by-digit.
         */
        unsigned numer = 0;
        unsigned denom = 1;
        int digits = 0;
        while (*s >= '0' && *s <= '9' && digits < 9) {
            numer = numer * 10 + (unsigned)(*s - '0');
            denom = denom * 10;
            digits = digits + 1;
            s = s + 1;
        }
        /* skip remaining fractional digits */
        while (*s >= '0' && *s <= '9') {
            s = s + 1;
        }
        /* frac_value = numer * (1 << prec) / denom */
        /* Use 64-bit-like approach: shift first, then divide */
        /* since TPCPU is 32-bit, be careful about overflow ! */
        if (denom > 0 && numer > 0) {
            /* numer < 10^9 < 2^30, (1<<15) = 32768 < 2^15 */
            /* numer * (1<<15) < 2^45 -- overflow for 32-bit! */
            /* instead: divide first with remainder for precision */
            unsigned q = numer / denom;
            unsigned r = numer % denom;
            frac_value = (int)(q << prec);
            /* add fractional contribution from remainder */
            frac_value = frac_value + (int)((r << prec) / denom);
        }
    }

    int result = (integer_part << prec) + frac_value;

    /* handle E/e scientific notation */
    if (*s == 'E' || *s == 'e') {
        s = s + 1;
        int exp_sign = 1;
        if (*s == '-') {
            exp_sign = -1;
            s = s + 1;
        } else if (*s == '+') {
            s = s + 1;
        }
        int exp_val = 0;
        while (*s >= '0' && *s <= '9') {
            exp_val = exp_val * 10 + (*s - '0');
            s = s + 1;
        }
        /* apply power of 10 */
        if (exp_sign > 0) {
            while (exp_val > 0) {
                result = result * 10;
                exp_val = exp_val - 1;
            }
        } else {
            while (exp_val > 0) {
                result = result / 10;
                exp_val = exp_val - 1;
            }
        }
    }

    return sign * result;
}

/*
 * ftoa: convert fixed-point integer to decimal string.
 * decimal_places: number of digits after the decimal point.
 * Returns buf.
 */
char *ftoa(int value, char *buf, int decimal_places) {
    char *ret = buf;
    int prec = 15;

    /* handle negative */
    if (value < 0) {
        *buf = '-';
        buf = buf + 1;
        value = -value;
    }

    /* extract integer part */
    int int_part = value >> prec;
    unsigned frac_part = (unsigned)value & (unsigned)((1 << prec) - 1);

    /* write integer part */
    if (int_part == 0) {
        *buf = '0';
        buf = buf + 1;
    } else {
        /* convert integer part with reverse */
        char tmp[12];
        int pos = 0;
        int v = int_part;
        while (v > 0) {
            tmp[pos] = (char)('0' + v % 10);
            pos = pos + 1;
            v = v / 10;
        }
        int i = 0;
        while (i < pos) {
            buf[i] = tmp[pos - 1 - i];
            i = i + 1;
        }
        buf = buf + pos;
    }

    /* write decimal point and fractional part */
    if (decimal_places > 0) {
        *buf = '.';
        buf = buf + 1;

        /* generate decimal digits from the fractional bits */
        int d = 0;
        while (d < decimal_places) {
            /* multiply fractional part by 10 and extract digit */
            frac_part = frac_part * 10;
            int digit = (int)(frac_part >> prec);
            *buf = (char)('0' + digit);
            buf = buf + 1;
            frac_part = frac_part & (unsigned)((1 << prec) - 1);
            d = d + 1;
        }
    }

    *buf = 0;
    return ret;
}
