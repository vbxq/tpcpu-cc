#include "stdio.h"

int double_it(int x) { return x + x; }

int apply(int (*f)(int), int x) {
    return f(x);
}

int main() {
    int result = apply(double_it, 33);
    putchar(result);
    putchar(10);
    return 0;
}
