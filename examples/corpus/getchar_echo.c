#include "stdio.h"

int main() {
    int c = getchar();
    if (c == -1) {
        putchar(69);
    } else {
        putchar(c);
    }
    putchar(10);
    return 0;
}
