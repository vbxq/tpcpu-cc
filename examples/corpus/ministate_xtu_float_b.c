#include "stdio.h"
#include <stddef.h>

struct L;

int gettop(struct L *L);
float verfn(struct L *L);

static void check(struct L *L, float ver, size_t sz) {
    fprintf(stderr, "%d %d %u\n", gettop(L), (int)ver, (unsigned)sz);
    printf("%d\n", gettop(L));
    printf("%d\n", (int)verfn(L));
}
