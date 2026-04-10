#include "stdio.h"

struct Pair {
    int a;
    int b;
};

int main() {
    struct Pair p;
    p.a = 40;
    p.b = 43;
    putchar(p.a + p.b);
    putchar(10);
    return 0;
}
