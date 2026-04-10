#include "stdio.h"

int main() {
    int x = 79;
    int *p = &x;
    *p = *p + 1;
    putchar(x);
    putchar(10);
    return 0;
}
