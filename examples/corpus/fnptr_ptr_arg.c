#include "stdio.h"

static int accepts_ptr(void *p) {
    return p != (void *)0;
}

int main() {
    int (*fp)(void *) = accepts_ptr;
    int ok = fp((void *)0x1234);
    if (ok) {
        putchar(65);
    } else {
        putchar(90);
    }
    putchar(10);
    return 0;
}
