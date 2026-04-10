#include "stdio.h"

int identity(int x) { return x; }
int inc(int x) { return x + 1; }

int apply(int (*f)(int), int x) {
    return f(x);
}

int main() {
    int (*fp)(int) = identity;
    int result = fp(65);

    
    fp = inc;
    result = fp(result);

    
    result = apply(fp, result);

    
    fp = identity;
    int i = 0;
    while (i < 3) {
        result = fp(result);
        i = i + 1;
    }

    putchar(result);
    putchar(10);
    return 0;
}
