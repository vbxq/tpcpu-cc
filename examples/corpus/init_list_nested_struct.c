#include "stdio.h"

struct Inner { int a; int b; };
struct Outer { struct Inner in; int c; };

int main(void) {
    struct Outer o = { {10, 20}, 30 };

    if (o.in.a != 10) { putchar('F'); putchar(10); return 1; }
    if (o.in.b != 20) { putchar('F'); putchar(10); return 1; }
    if (o.c != 30) { putchar('F'); putchar(10); return 1; }

    
    o.in.a = 100;
    o.c = 300;
    if (o.in.a != 100) { putchar('F'); putchar(10); return 1; }
    if (o.in.b != 20) { putchar('F'); putchar(10); return 1; }
    if (o.c != 300) { putchar('F'); putchar(10); return 1; }

    putchar('L');  
    putchar(10);
    return 0;
}
