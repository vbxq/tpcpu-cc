#include "stdio.h"

struct Vec { int v[3]; };

int main(void) {
    struct Vec a = { {10, 20, 30} };

    if (a.v[0] != 10) { putchar('F'); putchar(10); return 1; }
    if (a.v[1] != 20) { putchar('F'); putchar(10); return 1; }
    if (a.v[2] != 30) { putchar('F'); putchar(10); return 1; }

    
    int sum = a.v[0] + a.v[1] + a.v[2];
    if (sum != 60) { putchar('F'); putchar(10); return 1; }

    putchar('V');  
    putchar(10);
    return 0;
}
