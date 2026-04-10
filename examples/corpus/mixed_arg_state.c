#include "stdio.h"
#include <stddef.h>

struct Box {
    int value;
};

static void check(struct Box *box, float ver, size_t sz) {
    if (box->value != 2) {
        putchar('X');
    }
    if ((int)ver != 504) {
        putchar('Y');
    }
    if (sz != 68) {
        putchar('Z');
    }
}

int main(void) {
    struct Box box = {2};
    check(&box, 504.0f, 68);
    printf("%d\n", box.value);
    return 0;
}
