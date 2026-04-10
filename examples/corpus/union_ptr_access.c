#include "stdio.h"
#include "stdlib.h"

union U { int a; int b; };

void set_via_ptr(union U *p, int val) {
    p->a = val;
}

int read_via_ptr(union U *p) {
    return p->b;
}

int main() {
    int ok = 1;

    union U u;
    set_via_ptr(&u, 77);
    if (read_via_ptr(&u) != 77) ok = 0;

    
    union U *hp = (union U *)malloc(sizeof(union U));
    hp->a = 0x42;
    if (hp->b != 0x42) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
