#include "stdio.h"
#include <stddef.h>

struct CI;
struct L;

int gettop(struct L *L);

static void check(struct L *L, float ver, size_t sz) {
    fprintf(stderr, "%d %d %u\n", gettop(L), (int)ver, (unsigned)sz);
    printf("%d\n", gettop(L));
}
