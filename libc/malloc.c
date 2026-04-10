/*
 * malloc.c, Heap allocator for TPCPU-CC.
 *
 * First-fit linked-list allocator with block splitting and coalescing.
 * Header layout (16 bytes): [sz:4][next:4][prev:4][flags:1][pad:3][data...]
 * HEADER_SIZE = 16, MIN_SPLIT = 144 (128 useful + 16 header).
 *
 * the 16-byte header ensures data pointers are always 4-byte aligned
 * (required by TPCPU which needs 4-byte-aligned 32-bit memory accesses).
 * all requested sizes are also rounded up to multiples of 4.
 *
 * Initialized by __c32__heap_init (ASM stub) which calls heap_init_c()
 * with the computed heap start address and size.
 */

/* storage is provided by the backend (__c32__g.__heap_first_free label).
 * initialized by __c32__heap_init ASM stub before main(). */
extern char *__heap_first_free;

extern void abort(void);
extern int putchar(int);
/* minimal heap validator: checks first_free points to a free block. */
static void heap_check(void) {
    char *f = __heap_first_free;
    if (f == (char *)0) return;
    if (*(unsigned char *)(f + 12) != 0) {
        /* print "HEAP!" as a distinctive marker before aborting */
        putchar('H'); putchar('E'); putchar('A'); putchar('P'); putchar('!');
        putchar('\n');
        abort();
    }
}

void *malloc(unsigned size) {
    char *s;
    unsigned block_sz;
    unsigned remainder;
    char *d;
    char *c;
    char *q;

    heap_check();
    if (size == 0) size = 1;
    /* round up to 4-byte multiple for alignment */
    size = (size + 3) & ~3u;

    s = __heap_first_free;
    while (s != (char *)0) {
        /* skip in-use blocks */
        if (*(unsigned char *)(s + 12) != 0) {
            s = (char *)*(unsigned *)(s + 4);
            continue;
        }

        block_sz = *(unsigned *)s;
        if (block_sz < size) {
            s = (char *)*(unsigned *)(s + 4);
            continue;
        }

        /* block fits. Check if we should split. */
        remainder = block_sz - size;
        if (remainder >= 144) {
            /* split: shrink this block, create new free block after */
            *(unsigned *)s = size;
            *(unsigned char *)(s + 12) = 1;

            d = s + 16 + size;
            c = (char *)*(unsigned *)(s + 4);

            *(unsigned *)d = remainder - 16;
            *(unsigned *)(d + 4) = (unsigned)c;
            *(unsigned *)(d + 8) = (unsigned)s;
            *(unsigned char *)(d + 12) = 0;

            *(unsigned *)(s + 4) = (unsigned)d;

            if (c != (char *)0) {
                *(unsigned *)(c + 8) = (unsigned)d;
            }

            if (s == __heap_first_free) {
                __heap_first_free = d;
            }
        } else {
            /* use whole block without splitting */
            *(unsigned char *)(s + 12) = 1;

            if (s == __heap_first_free) {
                q = (char *)*(unsigned *)(s + 4);
                while (q != (char *)0) {
                    if (*(unsigned char *)(q + 12) == 0) {
                        break;
                    }
                    q = (char *)*(unsigned *)(q + 4);
                }
                __heap_first_free = q;
            }
        }

        return (void *)(s + 16);
    }

    return (void *)0;
}

void free(void *ptr) {
    char *me;
    char *nx;
    char *px;

    if (ptr == (void *)0) return;

    me = (char *)ptr - 16;

    /* mark as free */
    *(unsigned char *)(me + 12) = 0;

    /* update first_free if needed */
    if (__heap_first_free == (char *)0 || me < __heap_first_free) {
        __heap_first_free = me;
    }

    /* right merge */
    nx = (char *)*(unsigned *)(me + 4);
    if (nx != (char *)0 && *(unsigned char *)(nx + 12) == 0) {
        *(unsigned *)me = *(unsigned *)me + 16 + *(unsigned *)nx;
        *(unsigned *)(me + 4) = *(unsigned *)(nx + 4);
        if ((char *)*(unsigned *)(me + 4) != (char *)0) {
            *(unsigned *)((char *)*(unsigned *)(me + 4) + 8) = (unsigned)me;
        }
    }

    /* left merge */
    px = (char *)*(unsigned *)(me + 8);
    if (px != (char *)0 && *(unsigned char *)(px + 12) == 0) {
        *(unsigned *)px = *(unsigned *)px + 16 + *(unsigned *)me;
        *(unsigned *)(px + 4) = *(unsigned *)(me + 4);
        if ((char *)*(unsigned *)(px + 4) != (char *)0) {
            *(unsigned *)((char *)*(unsigned *)(px + 4) + 8) = (unsigned)px;
        }
        /* me is absorbed into px; if first_free pointed to me, update to px */
        if (__heap_first_free == me) {
            __heap_first_free = px;
        }
    }
}
