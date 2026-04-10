/*
 * stdlib.c, General utility functions for TPCPU-CC.
 * Builds on runtime: malloc, free, memcpy, memset.
 * TPCPU is ILP32: int = long = 4 bytes, pointers = 4 bytes.
 */

extern void *memcpy(void *dst, const void *src, unsigned n);
extern void *memset(void *s, int c, unsigned n);
extern void abort(void);
extern void *malloc(unsigned size);
extern void free(void *ptr);

/*
 * realloc: resize a heap block.
 * - realloc(NULL, 0) returns NULL (not malloc(0)).
 * - realloc(NULL, n) equivalent to malloc(n).
 * - realloc(ptr, 0) frees ptr, returns NULL.
 * - Growth: allocates 1.75x requested to amortize future growth.
 * - Shrink: if new_size < old_size/2, reallocates into a smaller block.
 * - Otherwise: returns ptr as-is.
 *
 * Header layout: [sz:4][next:4][prev:4][flags:1][pad:3][data...]
 * HEADER_SIZE = 16.
 */
void *realloc(void *ptr, unsigned new_size) {
    if (ptr == (void *)0) {
        if (new_size == 0) return (void *)0;
        return malloc(new_size);
    }
    if (new_size == 0) {
        free(ptr);
        return (void *)0;
    }

    unsigned *hdr = (unsigned *)((char *)ptr - 16);
    unsigned old_sz = *hdr;

    if (new_size > old_sz) {
        /* Growth: allocate 1.75x to amortize future resizes */
        unsigned alloc_sz = new_size + (new_size >> 1) + (new_size >> 2);
        if (alloc_sz < new_size) alloc_sz = new_size; /* overflow guard */
        void *new_ptr = malloc(alloc_sz);
        if (new_ptr == (void *)0) return (void *)0;
        memcpy(new_ptr, ptr, old_sz);
        free(ptr);
        return new_ptr;
    }

    if (new_size < old_sz / 2) {
        /* Shrink: reallocate into a smaller block to reduce waste */
        void *new_ptr = malloc(new_size);
        if (new_ptr == (void *)0) return ptr; /* shrink failure is non-fatal */
        memcpy(new_ptr, ptr, new_size);
        free(ptr);
        return new_ptr;
    }

    return ptr;
}

/*
 * calloc: allocate zero-initialized memory.
 * Returns NULL on overflow or allocation failure.
 */
void *calloc(unsigned count, unsigned size) {
    if (count == 0 || size == 0) return (void *)0;
    unsigned total = count * size;
    /* Overflow check: if total / size != count, multiplication wrapped */
    if (total / size != count) return (void *)0;
    void *ptr = malloc(total);
    if (ptr == (void *)0) return (void *)0;
    memset(ptr, 0, total);
    return ptr;
}

/* getenv is in phobos_handshake.c (works on both targets) */

/*
 * atoi: convert string to integer.
 * Skips leading whitespace, handles optional sign, stops at first non-digit.
 * No overflow detection (TPCPU is 32-bit, documented limitation).
 */
int atoi(const char *s) {
    /* Skip whitespace */
    while (*s == ' ' || *s == '\t' || *s == '\n' || *s == '\r') {
        s = s + 1;
    }

    /* Handle sign */
    int sign = 1;
    if (*s == '-') {
        sign = -1;
        s = s + 1;
    } else if (*s == '+') {
        s = s + 1;
    }

    /* Parse digits */
    int result = 0;
    while (*s >= '0' && *s <= '9') {
        result = result * 10 + (*s - '0');
        s = s + 1;
    }

    return sign * result;
}

/* atol: same as atoi on TPCPU (long = int = 32 bits) */
int atol(const char *s) {
    return atoi(s);
}

/*
 * strtol: convert string to long (= int on TPCPU).
 * Supports base 0 (auto-detect), 8, 10, 16.
 * Sets *endptr to first unconverted character if endptr is non-NULL.
 * No overflow detection (documented limitation).
 */
int strtol(const char *s, char **endptr, int base) {
    const char *start = s;

    /* Skip whitespace */
    while (*s == ' ' || *s == '\t' || *s == '\n' || *s == '\r') {
        s = s + 1;
    }

    /* Handle sign */
    int sign = 1;
    if (*s == '-') {
        sign = -1;
        s = s + 1;
    } else if (*s == '+') {
        s = s + 1;
    }

    /* Auto-detect base */
    const char *after_prefix = s;
    if (base == 0) {
        if (*s == '0') {
            after_prefix = s + 1;
            s = s + 1;
            if (*s == 'x' || *s == 'X') {
                base = 16;
                s = s + 1;
            } else {
                base = 8;
            }
        } else {
            base = 10;
        }
    } else if (base == 16) {
        /* Skip 0x prefix if present */
        if (*s == '0' && (*(s + 1) == 'x' || *(s + 1) == 'X')) {
            s = s + 2;
        }
    }

    /* Parse digits */
    int result = 0;
    int any = 0;
    while (1) {
        int digit = -1;
        if (*s >= '0' && *s <= '9') {
            digit = *s - '0';
        } else if (*s >= 'a' && *s <= 'f') {
            digit = *s - 'a' + 10;
        } else if (*s >= 'A' && *s <= 'F') {
            digit = *s - 'A' + 10;
        }
        if (digit < 0 || digit >= base) break;
        result = result * base + digit;
        any = 1;
        s = s + 1;
    }

    if (endptr != (char **)0) {
        if (any) {
            *endptr = (char *)s;
        } else if (after_prefix != start) {
            /* '0' prefix was consumed but no digits followed (e.g. "0") */
            *endptr = (char *)after_prefix;
        } else {
            *endptr = (char *)start;
        }
    }

    return sign * result;
}

/* abs: absolute value */
int abs(int x) {
    if (x < 0) return -x;
    return x;
}

/* exit: terminate program (code not propagated on TPCPU) */
void exit(int code) {
    abort();
}

static unsigned int __rand_seed = 1;

/*
 * srand: seed the PRNG.
 */
void srand(unsigned seed) {
    __rand_seed = seed;
}

/*
 * rand: return pseudo-random int in [0, RAND_MAX].
 * Uses a simple LCG: next = seed * 1103515245 + 12345.
 * Returns (seed >> 16) & 0x7FFF to get range [0, 32767].
 */
 // TODO: terrible, i know, but i'll fix later.
int rand(void) {
    __rand_seed = __rand_seed * 1103515245 + 12345;
    return (int)((__rand_seed >> 16) & 32767);
}

/*
 * itoa: convert integer to string in given base.
 * Non-standard but widely needed.
 * Handles negative values for base 10 only.
 * Caller must provide buffer large enough (33 bytes for base 2).
 * Returns buf.
 */
char *itoa(int value, char *buf, int base) {
    char *ret = buf;
    char tmp[33];
    int pos = 0;
    int neg = 0;

    if (value == 0) {
        buf[0] = '0';
        buf[1] = 0;
        return ret;
    }

    unsigned uval;
    if (base == 10 && value < 0) {
        neg = 1;
        /* Safe negation: works for INT_MIN without signed overflow */
        uval = (unsigned)(-(value + 1)) + 1;
    } else {
        uval = (unsigned)value;
    }
    while (uval > 0) {
        unsigned digit = uval % (unsigned)base;
        if (digit < 10) {
            tmp[pos] = (char)(48 + digit);
        } else {
            tmp[pos] = (char)(87 + digit);
        }
        pos = pos + 1;
        uval = uval / (unsigned)base;
    }

    if (neg) {
        *buf = '-';
        buf = buf + 1;
    }

    /* Reverse */
    int i = 0;
    while (i < pos) {
        buf[i] = tmp[pos - 1 - i];
        i = i + 1;
    }
    buf[pos] = 0;
    return ret;
}

/*
 * utoa: convert unsigned integer to string in given base.
 * Like itoa but for unsigned values, no negative sign ever produced.
 * Caller must provide buffer large enough (33 bytes for base 2).
 * Returns buf.
 */
char *utoa(unsigned value, char *buf, int base) {
    char *ret = buf;
    char tmp[33];
    int pos = 0;

    if (value == 0) {
        buf[0] = '0';
        buf[1] = 0;
        return ret;
    }

    while (value > 0) {
        unsigned digit = value % (unsigned)base;
        if (digit < 10) {
            tmp[pos] = (char)(48 + digit);
        } else {
            tmp[pos] = (char)(87 + digit);
        }
        pos = pos + 1;
        value = value / (unsigned)base;
    }

    /* Reverse */
    int i = 0;
    while (i < pos) {
        buf[i] = tmp[pos - 1 - i];
        i = i + 1;
    }
    buf[pos] = 0;
    return ret;
}

int system(const char *cmd) {
    return -1;
}

void *bsearch(const void *key, const void *base, unsigned nmemb,
              unsigned size, int (*cmp)(const void *, const void *)) {
    unsigned lo;
    unsigned hi;
    unsigned mid;
    int r;
    const char *p;
    lo = 0;
    hi = nmemb;
    while (lo < hi) {
        mid = lo + (hi - lo) / 2;
        p = (const char *)base + mid * size;
        r = cmp(key, (const void *)p);
        if (r < 0) {
            hi = mid;
        } else if (r > 0) {
            lo = mid + 1;
        } else {
            return (void *)p;
        }
    }
    return (void *)0;
}

void qsort(void *base, unsigned nmemb, unsigned size,
           int (*cmp)(const void *, const void *)) {
    /* Insertion sort, adequate for Lua's typical usage */
    unsigned i;
    unsigned j;
    char *arr;
    char *tmp;
    arr = (char *)base;
    tmp = (char *)malloc(size);
    if (tmp == (void *)0) return;
    for (i = 1; i < nmemb; i++) {
        memcpy(tmp, arr + i * size, size);
        j = i;
        while (j > 0 && cmp(tmp, arr + (j - 1) * size) < 0) {
            memcpy(arr + j * size, arr + (j - 1) * size, size);
            j--;
        }
        memcpy(arr + j * size, tmp, size);
    }
    free(tmp);
}
