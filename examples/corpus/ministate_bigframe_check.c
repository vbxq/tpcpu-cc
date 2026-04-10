#include "stdio.h"
#include <stddef.h>

struct CI {
    int *func;
};

struct L {
    int *top;
    struct CI *ci;
};

static int gettop(struct L *L) {
    return (int)(L->top - (L->ci->func + 1));
}

static void check(struct L *L, float ver, size_t sz) {
    int pad[64];
    pad[0] = (int)ver;
    pad[63] = (int)sz;
    fprintf(stderr, "%d %d %u\n", gettop(L), (int)ver, (unsigned)sz);
    printf("%d\n", gettop(L));
    printf("%d\n", pad[0] + pad[63]);
}

int main(void) {
    int stack[8] = {0};
    struct CI ci = { &stack[0] };
    struct L L = { &stack[2], &ci };
    check(&L, 504.0f, 68);
    printf("%d\n", gettop(&L));
    return 0;
}
