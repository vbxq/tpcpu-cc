#include "stdio.h"
#include "stdlib.h"

int main(void) {
    int ok = 1;

    
    int *a = (int *)malloc(64);
    int *b = (int *)malloc(64);
    int *c = (int *)malloc(64);

    if (a == 0 || b == 0 || c == 0) {
        putchar(79); 
        putchar(10);
        return 1;
    }

    a[0] = 111;
    b[0] = 222;
    c[0] = 333;

    
    if (a[0] != 111) { ok = 0; }
    if (b[0] != 222) { ok = 0; }
    if (c[0] != 333) { ok = 0; }

    
    free(b);

    
    if (a[0] != 111) { ok = 0; }
    if (c[0] != 333) { ok = 0; }

    
    int *d = (int *)malloc(32);
    if (d == 0) {
        putchar(79);
        putchar(10);
        return 1;
    }
    d[0] = 444;

    
    if (a[0] != 111) { ok = 0; }
    if (c[0] != 333) { ok = 0; }
    if (d[0] != 444) { ok = 0; }

    
    free(a);
    free(c);

    
    if (d[0] != 444) { ok = 0; }

    
    int *e = (int *)malloc(128);
    if (e == 0) {
        putchar(79);
        putchar(10);
        return 1;
    }
    e[0] = 555;
    e[31] = 999;

    if (d[0] != 444) { ok = 0; }
    if (e[0] != 555) { ok = 0; }
    if (e[31] != 999) { ok = 0; }

    if (ok) {
        putchar(82); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
