#include "stdio.h"

int identity(int x) { return x; }

int main() {
    int (*fp)(int);
    fp = identity;
    int result = fp(65);
    putchar(result);
    putchar(10);
    return 0;
}
