#include "stdio.h"

int main() {
    int a = -1;
    int b = -1;
    int i = 0;

    for (a = 0, b = 1; i < 1; i++, b *= 2) {
    }

    if (a == 0 && b == 2 && i == 1) {
        putchar('C');
        putchar('\n');
        return 0;
    }

    putchar('X');
    putchar('\n');
    return 1;
}
