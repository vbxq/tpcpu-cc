#include "stdio.h"

static int preserve_local(void) {
    int marker = 0x12345678;
    putchar('Z');
    return marker == 0x12345678;
}

int main(void) {
    if (preserve_local()) {
        putchar('A');
        putchar('\n');
        return 0;
    }

    putchar('B');
    putchar('\n');
    return 1;
}
