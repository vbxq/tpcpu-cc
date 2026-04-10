/*
 * string.c, string function extensions for TPCPU-CC.
 *
 * Builds on runtime primitives: memcpy, memset, strlen, strcmp, memcmp.
 * All functions follow C99 semantics unless documented otherwise.
 */

extern void *memcpy(void *dst, const void *src, unsigned n);
extern unsigned strlen(const char *s);
extern int memcmp(const void *a, const void *b, unsigned n);
extern void *malloc(unsigned size);

char *strdup(const char *s) {
    unsigned len = strlen(s) + 1;
    char *copy = (char *)malloc(len);
    if (copy == 0) return 0;
    memcpy(copy, s, len);
    return copy;
}

char *strcpy(char *dst, const char *src) {
    char *ret = dst;
    while (*src) {
        *dst = *src;
        dst = dst + 1;
        src = src + 1;
    }
    *dst = 0;
    return ret;
}

/*
 * strncpy: copy at most n bytes from src to dst.
 * If src is shorter than n, zero-pad dst to exactly n bytes.
 * warning: does NOT null-terminate if strlen(src) >= n.
 */
char *strncpy(char *dst, const char *src, unsigned n) {
    char *ret = dst;
    unsigned i = 0;
    while (i < n && *src) {
        *dst = *src;
        dst = dst + 1;
        src = src + 1;
        i = i + 1;
    }
    while (i < n) {
        *dst = 0;
        dst = dst + 1;
        i = i + 1;
    }
    return ret;
}

char *strcat(char *dst, const char *src) {
    char *ret = dst;
    unsigned dlen = strlen(dst);
    dst = dst + dlen;
    while (*src) {
        *dst = *src;
        dst = dst + 1;
        src = src + 1;
    }
    *dst = 0;
    return ret;
}

/*
 * strncat: append at most n bytes from src to dst.
 * Always null-terminates (unlike strncpy).
 */
char *strncat(char *dst, const char *src, unsigned n) {
    char *ret = dst;
    unsigned dlen = strlen(dst);
    dst = dst + dlen;
    unsigned i = 0;
    while (i < n && *src) {
        *dst = *src;
        dst = dst + 1;
        src = src + 1;
        i = i + 1;
    }
    *dst = 0;
    return ret;
}

char *strchr(const char *s, int c) {
    char ch = (char)c;
    while (*s) {
        if (*s == ch) return (char *)s;
        s = s + 1;
    }
    /* Also check for the null terminator if c == 0 */
    if (ch == 0) return (char *)s;
    return (char *)0;
}

char *strrchr(const char *s, int c) {
    char ch = (char)c;
    char *last = (char *)0;
    while (*s) {
        if (*s == ch) last = (char *)s;
        s = s + 1;
    }
    if (ch == 0) return (char *)s;
    return last;
}

char *strstr(const char *haystack, const char *needle) {
    unsigned nlen = strlen(needle);
    if (nlen == 0) return (char *)haystack;
    unsigned hlen = strlen(haystack);
    if (nlen > hlen) return (char *)0;
    unsigned limit = hlen - nlen;
    unsigned i = 0;
    while (i <= limit) {
        if (memcmp(haystack + i, needle, nlen) == 0) {
            return (char *)(haystack + i);
        }
        i = i + 1;
    }
    return (char *)0;
}

int strncmp(const char *a, const char *b, unsigned n) {
    unsigned i = 0;
    while (i < n) {
        unsigned ca = (unsigned)(*(unsigned char *)a);
        unsigned cb = (unsigned)(*(unsigned char *)b);
        if (ca != cb) {
            if (ca < cb) return -1;
            return 1;
        }
        if (ca == 0) return 0;
        a = a + 1;
        b = b + 1;
        i = i + 1;
    }
    return 0;
}

unsigned strnlen(const char *s, unsigned maxlen) {
    unsigned i = 0;
    while (i < maxlen && s[i] != 0) {
        i = i + 1;
    }
    return i;
}

/*
 * memmove: like memcpy but handles overlapping regions.
 * Uses byte-by-byte copy with direction detection.
 * The runtime memcpy uses blkcpy which does NOT handle overlap.
 */
void *memmove(void *dst, const void *src, unsigned n) {
    char *d = (char *)dst;
    char *s = (char *)src;
    if (d < s) {
        /* Copy forward */
        unsigned i = 0;
        while (i < n) {
            d[i] = s[i];
            i = i + 1;
        }
    } else if (d > s) {
        /* Copy backward */
        unsigned i = n;
        while (i > 0) {
            i = i - 1;
            d[i] = s[i];
        }
    }
    return dst;
}

void *memchr(const void *s, int c, unsigned n) {
    unsigned char *p = (unsigned char *)s;
    unsigned char ch = (unsigned char)c;
    unsigned i = 0;
    while (i < n) {
        if (p[i] == ch) return (void *)(p + i);
        i = i + 1;
    }
    return (void *)0;
}

unsigned strspn(const char *s, const char *accept) {
    unsigned count;
    const char *a;
    count = 0;
    while (*s) {
        a = accept;
        while (*a) {
            if (*s == *a) break;
            a = a + 1;
        }
        if (*a == 0) return count;
        count = count + 1;
        s = s + 1;
    }
    return count;
}

unsigned strcspn(const char *s, const char *reject) {
    unsigned count;
    const char *r;
    count = 0;
    while (*s) {
        r = reject;
        while (*r) {
            if (*s == *r) return count;
            r = r + 1;
        }
        count = count + 1;
        s = s + 1;
    }
    return count;
}

char *strpbrk(const char *s, const char *accept) {
    const char *a;
    while (*s) {
        a = accept;
        while (*a) {
            if (*s == *a) return (char *)s;
            a = a + 1;
        }
        s = s + 1;
    }
    return (char *)0;
}

int strcoll(const char *a, const char *b) {
    while (*a && *a == *b) { a++; b++; }
    return (unsigned char)*a - (unsigned char)*b;
}

char *strerror(int errnum) {
    return "error";
}
