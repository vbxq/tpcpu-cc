#include "stdio.h"
#include <stddef.h>

struct Box {
    int value;
};

static void f(struct Box *box, float ver, size_t sz) {
    fprintf(stderr, "%d %d %u\n", box->value, (int)ver, (unsigned)sz);
    box->value += 1;
}

int main(void) {
    struct Box box = {2};
    f(&box, 504.0f, 68);
    printf("%d\n", box.value);
    return 0;
}
