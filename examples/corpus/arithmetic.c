#include "stdio.h"

int add2(int x) {
    return x + 2;
}

int main() {
    int value = 2 + 3;
    value = add2(value);
    putchar(value + 48);
    putchar(10);
    return 0;
}
