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
    fprintf(stderr, "%d %d %u\n", gettop(L), (int)ver, (unsigned)sz);
    printf("%d\n", gettop(L));
}

int main(void) {
    int stack[8] = {0};
    struct CI ci = { &stack[0] };
    struct L L = { &stack[2], &ci };
    check(&L, 504.0f, 68);
    printf("%d\n", gettop(&L));
    return 0;
}
