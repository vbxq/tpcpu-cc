#include "stdio.h"
#include "stdlib.h"
#include "string.h"
#include "time.h"

typedef unsigned int size_t_u32;

static unsigned int repro_hash(const char *str, size_t_u32 l, unsigned int seed) {
    unsigned int h = seed ^ l;
    for (; l > 0; l--) {
        h ^= ((h << 5) + (h >> 2) + (unsigned char)str[l - 1]);
    }
    return h;
}

#define addbuff(b, p, e)                    \
    {                                       \
        size_t_u32 t = (size_t_u32)(e);     \
        memcpy((b) + (p), &t, sizeof(t));   \
        (p) += sizeof(t);                   \
    }

static void mark(char c) {
    putchar(c);
    putchar('\n');
}

int main() {
    char *heap = (char *)malloc(1);
    char buff[3 * sizeof(size_t_u32)];
    unsigned int h = (unsigned int)time((time_t *)0);
    int p = 0;

    mark('A');
    addbuff(buff, p, heap);
    mark('B');
    addbuff(buff, p, &h);
    mark('C');
    addbuff(buff, p, &main);
    mark('D');

    if (p != (int)sizeof(buff)) {
        mark('X');
        return 1;
    }

    h = repro_hash(buff, (size_t_u32)p, h);
    if (h || p == 12) {
        mark('E');
    }

    free(heap);
    return 0;
}
