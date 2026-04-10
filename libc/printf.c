/*
 * printf.c, printf family for TPCPU-CC.
 *
 * Implements: printf, sprintf, snprintf, fprintf
 *             vprintf, vsprintf, vsnprintf, vfprintf
 *
 * Supported format specifiers:
 *   %d / %i  -- signed int
 *   %u       -- unsigned int
 *   %x / %X  -- hex (lower / upper)
 *   %s       -- string
 *   %c       -- char
 *   %p       -- pointer (hex with 0x prefix)
 *   %%       -- literal percent
 *   %0Nd     -- zero-padded integer (N = width)
 *   %-Ns     -- left-aligned string (N = width)
 *   %Nd      -- right-aligned integer (N = width)
 *
 *   %f       -- float (IEEE 754 soft-float, via __sf_* functions)
 *   %.Nf     -- float with N decimal places
 */

/* forward-declare functions we need from the runtime */
extern int putchar(int c);
extern unsigned strlen(const char *s);

/* soft-float functions needed for %f/%g/%e */
extern unsigned int __sf_abs(unsigned int a);
extern int __sf_f2i(unsigned int a);
extern unsigned int __sf_i2f(int a);
extern unsigned int __sf_sub(unsigned int a, unsigned int b);
extern unsigned int __sf_mul(unsigned int a, unsigned int b);
extern unsigned int __sf_div(unsigned int a, unsigned int b);
extern unsigned int __sf_floor(unsigned int a);
extern unsigned int __sf_neg(unsigned int a);
extern int __sf_lt(unsigned int a, unsigned int b);
extern int __sf_ge(unsigned int a, unsigned int b);

#include <stdarg.h>

static void emit_putchar(char c, void *ctx) {
    int *count = (int *)ctx;
#ifdef __PHOBOS__
    /* Phobos raw terminal: \n alone only moves down, not to column 0.
     * Translate \n -> \r\n for all terminal output. */
    if (c == '\n') putchar('\r');
#endif
    putchar((int)c);
    *count = *count + 1;
}

struct buf_ctx {
    char *buf;
    unsigned pos;
    unsigned max; /* 0 = unlimited (sprintf), else snprintf limit */
};

static void emit_buf(char c, void *ctx) {
    struct buf_ctx *b = (struct buf_ctx *)ctx;
    if (b->max == 0) {
        /* sprintf: unlimited */
        b->buf[b->pos] = c;
        b->pos = b->pos + 1;
    } else {
        /* snprintf: bounded */
        if (b->pos + 1 < b->max) {
            b->buf[b->pos] = c;
        }
        b->pos = b->pos + 1;
    }
}

static void emit_chars(const char *s, unsigned len,
                       void (*emit)(char, void *), void *ctx) {
    unsigned i = 0;
    while (i < len) {
        emit(s[i], ctx);
        i = i + 1;
    }
}

static void emit_string(const char *s, void (*emit)(char, void *), void *ctx) {
    while (*s) {
        emit(*s, ctx);
        s = s + 1;
    }
}

static unsigned uint_to_buf(unsigned val, char *buf, int base, int upper) {
    char tmp[12];
    unsigned pos = 0;
    if (val == 0) {
        buf[0] = '0';
        return 1;
    }
    while (val > 0) {
        unsigned digit = val % (unsigned)base;
        if (digit < 10) {
            tmp[pos] = (char)(48 + digit);
        } else if (upper) {
            tmp[pos] = (char)(55 + digit);
        } else {
            tmp[pos] = (char)(87 + digit);
        }
        pos = pos + 1;
        val = val / (unsigned)base;
    }
    /* reverse */
    unsigned i = 0;
    while (i < pos) {
        buf[i] = tmp[pos - 1 - i];
        i = i + 1;
    }
    return pos;
}

static unsigned int_to_buf(int val, char *buf) {
    if (val < 0) {
        buf[0] = '-';
        /* handle INT_MIN: -2147483648 */
        if (val == (int)0x80000000) {
            /* manual: -2147483648 */
            char *m = "-2147483648";
            unsigned i = 0;
            while (m[i]) {
                buf[i] = m[i];
                i = i + 1;
            }
            return i;
        }
        unsigned len = uint_to_buf((unsigned)(-val), buf + 1, 10, 0);
        return len + 1;
    }
    return uint_to_buf((unsigned)val, buf, 10, 0);
}

static int _vprintf_core(void (*emit)(char, void *), void *ctx,
                         const char *fmt, va_list ap) {
    int written = 0;

    while (*fmt) {
        if (*fmt != '%') {
            emit(*fmt, ctx);
            written = written + 1;
            fmt = fmt + 1;
            continue;
        }
        fmt = fmt + 1; /* skip '%' */
        if (*fmt == 0) break;

        /* flags */
        int zero_pad = 0;
        int left_align = 0;
        if (*fmt == '0') {
            zero_pad = 1;
            fmt = fmt + 1;
        } else if (*fmt == '-') {
            left_align = 1;
            fmt = fmt + 1;
        }

        /* width */
        int width = 0;
        while (*fmt >= '0' && *fmt <= '9') {
            width = width * 10 + (*fmt - '0');
            fmt = fmt + 1;
        }

        /* precision (.N) */
        int has_prec = 0;
        int prec = 6; /* default precision for %f */
        if (*fmt == '.') {
            has_prec = 1;
            fmt = fmt + 1;
            prec = 0;
            while (*fmt >= '0' && *fmt <= '9') {
                prec = prec * 10 + (*fmt - '0');
                fmt = fmt + 1;
            }
        }

        if (*fmt == 0) break;

        /* length modifiers: z (size_t), l (long) -- no-op on TPCPU ILP32
           where size_t = unsigned int and long = int. */
        if (*fmt == 'z' || *fmt == 'l') {
            fmt = fmt + 1;
        }

        if (*fmt == 0) break;

        char spec = *fmt;
        fmt = fmt + 1;

        if (spec == '%') {
            emit('%', ctx);
            written = written + 1;
        } else if (spec == 'd' || spec == 'i') {
            int val = va_arg(ap, int);
            char buf[12];
            unsigned len = int_to_buf(val, buf);
            /* padding */
            if (width > 0 && (int)len < width && !left_align) {
                char pad_c = '0';
                if (!zero_pad) pad_c = ' ';
                int pad = width - (int)len;
                while (pad > 0) {
                    emit(pad_c, ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
            emit_chars(buf, len, emit, ctx);
            written = written + (int)len;
            if (left_align && width > 0 && (int)len < width) {
                int pad = width - (int)len;
                while (pad > 0) {
                    emit(' ', ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
        } else if (spec == 'u') {
            unsigned val = (unsigned)va_arg(ap, int);
            char buf[12];
            unsigned len = uint_to_buf(val, buf, 10, 0);
            if (width > 0 && (int)len < width && !left_align) {
                char pad_c = '0';
                if (!zero_pad) pad_c = ' ';
                int pad = width - (int)len;
                while (pad > 0) {
                    emit(pad_c, ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
            emit_chars(buf, len, emit, ctx);
            written = written + (int)len;
            if (left_align && width > 0 && (int)len < width) {
                int pad = width - (int)len;
                while (pad > 0) {
                    emit(' ', ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
        } else if (spec == 'x' || spec == 'X') {
            unsigned val = (unsigned)va_arg(ap, int);
            char buf[12];
            int upper = 0;
            if (spec == 'X') upper = 1;
            unsigned len = uint_to_buf(val, buf, 16, upper);
            if (width > 0 && (int)len < width && !left_align) {
                char pad_c = '0';
                if (!zero_pad) pad_c = ' ';
                int pad = width - (int)len;
                while (pad > 0) {
                    emit(pad_c, ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
            emit_chars(buf, len, emit, ctx);
            written = written + (int)len;
        } else if (spec == 'p') {
            unsigned val = (unsigned)va_arg(ap, int);
            emit('0', ctx);
            emit('x', ctx);
            written = written + 2;
            char buf[12];
            unsigned len = uint_to_buf(val, buf, 16, 0);
            /* pad to 8 hex digits */
            int pad = 8 - (int)len;
            while (pad > 0) {
                emit('0', ctx);
                written = written + 1;
                pad = pad - 1;
            }
            emit_chars(buf, len, emit, ctx);
            written = written + (int)len;
        } else if (spec == 's') {
            char *s = (char *)va_arg(ap, int);
            if (s == (char *)0) s = "(null)";
            unsigned slen = strlen(s);
            if (width > 0 && (int)slen < width && !left_align) {
                int pad = width - (int)slen;
                while (pad > 0) {
                    emit(' ', ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
            emit_string(s, emit, ctx);
            written = written + (int)slen;
            if (left_align && width > 0 && (int)slen < width) {
                int pad = width - (int)slen;
                while (pad > 0) {
                    emit(' ', ctx);
                    written = written + 1;
                    pad = pad - 1;
                }
            }
        } else if (spec == 'c') {
            char c = (char)va_arg(ap, int);
            emit(c, ctx);
            written = written + 1;
        } else if (spec == 'f') {
            /* %f: IEEE 754 float passed as unsigned int bit pattern */
            unsigned int fbits = (unsigned int)va_arg(ap, int);
            /* Check NaN: exp=255, mant!=0 */
            unsigned int fexp = (fbits >> 23) & 0xFFu;
            unsigned int fmant = fbits & 0x007FFFFFu;
            unsigned int fsign = fbits >> 31;
            if (fexp == 255 && fmant != 0) {
                /* NaN */
                emit_string("nan", emit, ctx);
                written = written + 3;
            } else if (fexp == 255 && fmant == 0) {
                /* Infinity */
                if (fsign) { emit('-', ctx); written = written + 1; }
                emit_string("inf", emit, ctx);
                written = written + 3;
            } else {
                /* Normal/zero float */
                unsigned int abs_bits = fbits & 0x7FFFFFFFu;
                if (fsign) { emit('-', ctx); written = written + 1; }
                /* Extract integer part */
                unsigned int floor_bits = __sf_floor(abs_bits);
                int int_part = __sf_f2i(floor_bits);
                if (int_part < 0) int_part = -int_part;
                /* Print integer part */
                char ibuf[12];
                unsigned ilen = uint_to_buf((unsigned)int_part, ibuf, 10, 0);
                emit_chars(ibuf, ilen, emit, ctx);
                written = written + (int)ilen;
                /* Print decimal point and fractional digits */
                if (prec > 0) {
                    emit('.', ctx);
                    written = written + 1;
                    /* frac = abs_bits - floor_bits, then multiply by 10 repeatedly */
                    unsigned int frac_bits = __sf_sub(abs_bits, floor_bits);
                    unsigned int ten_f = 0x41200000u; /* 10.0f as IEEE 754 */
                    int dp;
                    for (dp = 0; dp < prec; dp = dp + 1) {
                        frac_bits = __sf_mul(frac_bits, ten_f);
                        int digit = __sf_f2i(frac_bits);
                        if (digit < 0) digit = 0;
                        if (digit > 9) digit = 9;
                        emit((char)('0' + digit), ctx);
                        written = written + 1;
                        /* frac_bits -= digit as float */
                        unsigned int digit_f = __sf_i2f(digit);
                        frac_bits = __sf_sub(frac_bits, digit_f);
                        /* clamp to prevent negative due to rounding */
                        if (frac_bits >> 31) frac_bits = 0;
                    }
                }
            }
        } else if (spec == 'g' || spec == 'G' || spec == 'e' || spec == 'E') {
            /* %g/%e: IEEE 754 float in compact or scientific notation */
            unsigned int fbits = (unsigned int)va_arg(ap, int);
            unsigned int fexp_raw = (fbits >> 23) & 0xFFu;
            unsigned int fmant = fbits & 0x007FFFFFu;
            unsigned int fsign = fbits >> 31;
            int gprec = (prec <= 0) ? 6 : prec;

            if (fexp_raw == 255 && fmant != 0) {
                emit_string("nan", emit, ctx);
                written = written + 3;
            } else if (fexp_raw == 255 && fmant == 0) {
                if (fsign) { emit('-', ctx); written = written + 1; }
                emit_string("inf", emit, ctx);
                written = written + 3;
            } else if ((fbits & 0x7FFFFFFFu) == 0) {
                if (fsign) { emit('-', ctx); written = written + 1; }
                emit('0', ctx);
                written = written + 1;
            } else {
                /* Compute decimal exponent: dec_exp ~ floor(log10(|x|)) */
                unsigned int abs_bits = fbits & 0x7FFFFFFFu;
                int dec_exp = 0;
                unsigned int tmp = abs_bits;
                unsigned int one_f  = 0x3F800000u; /* 1.0f */
                unsigned int ten_f  = 0x41200000u; /* 10.0f */
                unsigned int tenth  = 0x3DCCCCCDu; /* 0.1f */

                /* Scale to [1.0, 10.0) */
                while (__sf_ge(tmp, ten_f)) {
                    tmp = __sf_div(tmp, ten_f);
                    dec_exp = dec_exp + 1;
                }
                while (__sf_lt(tmp, one_f)) {
                    tmp = __sf_mul(tmp, ten_f);
                    dec_exp = dec_exp - 1;
                }
                /* tmp is now in [1.0, 10.0), dec_exp is the decimal exponent */

                int use_e = (spec == 'e' || spec == 'E');
                if (spec == 'g' || spec == 'G') {
                    /* %g: use %e if exp < -4 or exp >= prec */
                    if (dec_exp < -4 || dec_exp >= gprec) use_e = 1;
                }

                if (fsign) { emit('-', ctx); written = written + 1; }

                if (use_e) {
                    /* Scientific notation: d.ddd...e+/-dd */
                    int sigfigs = gprec;
                    if (spec == 'g' || spec == 'G') sigfigs = gprec;
                    else sigfigs = gprec + 1;
                    /* Print mantissa digit */
                    int lead = __sf_f2i(tmp);
                    if (lead < 1) lead = 1;
                    if (lead > 9) lead = 9;
                    emit((char)('0' + lead), ctx);
                    written = written + 1;
                    /* Remaining fractional digits */
                    unsigned int frac = __sf_sub(tmp, __sf_i2f(lead));
                    int nfrac = sigfigs - 1;
                    /* Collect digits into buffer for trailing zero strip */
                    char dbuf[20];
                    int di;
                    for (di = 0; di < nfrac && di < 18; di++) {
                        frac = __sf_mul(frac, ten_f);
                        int d = __sf_f2i(frac);
                        if (d < 0) d = 0;
                        if (d > 9) d = 9;
                        dbuf[di] = (char)('0' + d);
                        frac = __sf_sub(frac, __sf_i2f(d));
                        if (frac >> 31) frac = 0;
                    }
                    /* Strip trailing zeros for %g */
                    int dlen = di;
                    if (spec == 'g' || spec == 'G') {
                        while (dlen > 0 && dbuf[dlen - 1] == '0') dlen--;
                    }
                    if (dlen > 0) {
                        emit('.', ctx);
                        written = written + 1;
                        int dj;
                        for (dj = 0; dj < dlen; dj++) {
                            emit(dbuf[dj], ctx);
                            written = written + 1;
                        }
                    }
                    /* Exponent */
                    emit((spec == 'G' || spec == 'E') ? 'E' : 'e', ctx);
                    written = written + 1;
                    if (dec_exp >= 0) { emit('+', ctx); }
                    else { emit('-', ctx); dec_exp = -dec_exp; }
                    written = written + 1;
                    if (dec_exp < 10) {
                        emit('0', ctx); written = written + 1;
                    }
                    char ebuf[8];
                    unsigned elen = uint_to_buf((unsigned)dec_exp, ebuf, 10, 0);
                    emit_chars(ebuf, elen, emit, ctx);
                    written = written + (int)elen;
                } else {
                    /* Fixed notation for %g */
                    /* Number of decimal places = prec - dec_exp - 1, min 0 */
                    int ndec = gprec - dec_exp - 1;
                    if (ndec < 0) ndec = 0;
                    if (ndec > 15) ndec = 15;
                    /* Print integer part */
                    unsigned int floor_bits = __sf_floor(abs_bits);
                    int int_part = __sf_f2i(floor_bits);
                    if (int_part < 0) int_part = -int_part;
                    char ibuf2[12];
                    unsigned ilen2 = uint_to_buf((unsigned)int_part, ibuf2, 10, 0);
                    emit_chars(ibuf2, ilen2, emit, ctx);
                    written = written + (int)ilen2;
                    /* Fractional digits, collected then trailing zeros stripped */
                    if (ndec > 0) {
                        unsigned int frac2 = __sf_sub(abs_bits, floor_bits);
                        char dbuf2[20];
                        int di2;
                        for (di2 = 0; di2 < ndec && di2 < 18; di2++) {
                            frac2 = __sf_mul(frac2, ten_f);
                            int d2 = __sf_f2i(frac2);
                            if (d2 < 0) d2 = 0;
                            if (d2 > 9) d2 = 9;
                            dbuf2[di2] = (char)('0' + d2);
                            frac2 = __sf_sub(frac2, __sf_i2f(d2));
                            if (frac2 >> 31) frac2 = 0;
                        }
                        int dlen2 = di2;
                        while (dlen2 > 0 && dbuf2[dlen2 - 1] == '0') dlen2--;
                        if (dlen2 > 0) {
                            emit('.', ctx);
                            written = written + 1;
                            int dj2;
                            for (dj2 = 0; dj2 < dlen2; dj2++) {
                                emit(dbuf2[dj2], ctx);
                                written = written + 1;
                            }
                        }
                    }
                }
            }
        } else if (spec == 'l') {
            /* %ld, %li, %lu, %lx 'long' is same as 'int' on TPCPU (32-bit) */
            char next_spec = *fmt;
            if (next_spec) fmt++;
            if (next_spec == 'd' || next_spec == 'i') {
                int v = va_arg(ap, int);
                unsigned uv;
                if (v < 0) { emit('-', ctx); written = written + 1; uv = (unsigned)(-v); }
                else { uv = (unsigned)v; }
                char nbuf[12];
                unsigned nlen = uint_to_buf(uv, nbuf, 10, 0);
                emit_chars(nbuf, nlen, emit, ctx);
                written = written + (int)nlen;
            } else if (next_spec == 'u') {
                unsigned uv = (unsigned)va_arg(ap, int);
                char nbuf[12];
                unsigned nlen = uint_to_buf(uv, nbuf, 10, 0);
                emit_chars(nbuf, nlen, emit, ctx);
                written = written + (int)nlen;
            } else if (next_spec == 'x' || next_spec == 'X') {
                unsigned uv = (unsigned)va_arg(ap, int);
                char nbuf[12];
                unsigned nlen = uint_to_buf(uv, nbuf, 16, (next_spec == 'X'));
                emit_chars(nbuf, nlen, emit, ctx);
                written = written + (int)nlen;
            }
        } else {
            /* unknown specifier -- emit as-is */
            emit('%', ctx);
            emit(spec, ctx);
            written = written + 2;
        }
    }

    return written;
}


int vprintf(const char *fmt, va_list ap) {
    int count = 0;
    _vprintf_core(emit_putchar, (void *)&count, fmt, ap);
    return count;
}

int printf(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int count = 0;
    _vprintf_core(emit_putchar, (void *)&count, fmt, ap);
    va_end(ap);
    return count;
}

int vsprintf(char *buf, const char *fmt, va_list ap) {
    struct buf_ctx bctx;
    bctx.buf = buf;
    bctx.pos = 0;
    bctx.max = 0;
    _vprintf_core(emit_buf, (void *)&bctx, fmt, ap);
    buf[bctx.pos] = 0;
    return (int)bctx.pos;
}

int sprintf(char *buf, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    struct buf_ctx bctx;
    bctx.buf = buf;
    bctx.pos = 0;
    bctx.max = 0;
    _vprintf_core(emit_buf, (void *)&bctx, fmt, ap);
    buf[bctx.pos] = 0;
    va_end(ap);
    return (int)bctx.pos;
}

int vsnprintf(char *buf, unsigned n, const char *fmt, va_list ap) {
    struct buf_ctx bctx;
    bctx.buf = buf;
    bctx.pos = 0;
    bctx.max = n;
    _vprintf_core(emit_buf, (void *)&bctx, fmt, ap);
    if (n > 0) {
        if (bctx.pos < n) {
            buf[bctx.pos] = 0;
        } else {
            buf[n - 1] = 0;
        }
    }
    return (int)bctx.pos;
}

int snprintf(char *buf, unsigned n, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    struct buf_ctx bctx;
    bctx.buf = buf;
    bctx.pos = 0;
    bctx.max = n;
    _vprintf_core(emit_buf, (void *)&bctx, fmt, ap);
    if (n > 0) {
        if (bctx.pos < n) {
            buf[bctx.pos] = 0;
        } else {
            buf[n - 1] = 0;
        }
    }
    va_end(ap);
    return (int)bctx.pos;
}

int vfprintf(int *stream, const char *fmt, va_list ap) {
    /* TPCPU: stdout and stderr both go to putchar */
    int count = 0;
    _vprintf_core(emit_putchar, (void *)&count, fmt, ap);
    return count;
}

int fprintf(int *stream, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int count = 0;
    _vprintf_core(emit_putchar, (void *)&count, fmt, ap);
    va_end(ap);
    return count;
}
