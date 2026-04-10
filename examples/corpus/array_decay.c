#include "stdio.h"

int sum(int *p) {
    return p[0] + p[1];
}

int main() {
    int a[2];
    a[0] = 75;
    a[1] = 1;
    putchar(sum(a));
    putchar(10);
    return 0;
}
