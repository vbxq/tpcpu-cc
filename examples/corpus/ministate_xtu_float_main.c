#include "stdio.h"
#include <stddef.h>

struct CI {
    int *func;
};

struct L {
    int *top;
    struct CI *ci;
};

void check(struct L *L, float ver, size_t sz);

int main(void) {
    int stack[8] = {0};
    struct CI ci = { &stack[0] };
    struct L L = { &stack[2], &ci };
    check(&L, 504.0f, 68);
    printf("%d\n", 1);
    return 0;
}
