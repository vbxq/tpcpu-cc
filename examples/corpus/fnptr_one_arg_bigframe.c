#include "stdio.h"

typedef struct Box {
    int pad0;
    int pad1;
    int pad2;
    int pad3;
    int marker;
} Box;

static int ret_zero(Box *b) {
    (void)b;
    return 0;
}

static int caller(Box *b) {
    int (*fp)(Box *) = ret_zero;
    int keep0 = 111;
    int keep1 = 222;
    int keep2 = 333;
    int keep3 = 444;
    int big[128];
    int i;
    for (i = 0; i < 128; i++) {
        big[i] = i + 1000;
    }
    int n = fp(b);
    if (n == 0 &&
        keep0 == 111 &&
        keep1 == 222 &&
        keep2 == 333 &&
        keep3 == 444 &&
        big[0] == 1000 &&
        big[127] == 1127 &&
        b->marker == 777) {
        return 65;
    }
    return 66;
}

int main(void) {
    Box box;
    box.pad0 = 1;
    box.pad1 = 2;
    box.pad2 = 3;
    box.pad3 = 4;
    box.marker = 777;
    putchar(caller(&box));
    putchar(10);
    return 0;
}
