#include <stdarg.h>
#include "stdio.h"

int sum_ints(int count, ...) {
    va_list ap;
    va_start(ap, count);
    int total = 0;
    int i = 0;
    while (i < count) {
        total = total + va_arg(ap, int);
        i = i + 1;
    }
    va_end(ap);
    return total;
}

int main() {
    
    int a = sum_ints(5, 10, 11, 12, 13, 19);
    int b = sum_ints(1, 21);
    putchar(a + b);
    return 0;
}
