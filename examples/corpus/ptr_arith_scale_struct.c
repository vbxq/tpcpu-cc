#include "stdio.h"

struct Pair { int x; int y; };

int main(void) {
    struct Pair arr[4];
    arr[0].x = 1;  arr[0].y = 2;
    arr[1].x = 10; arr[1].y = 20;
    arr[2].x = 100; arr[2].y = 200;
    arr[3].x = 1000; arr[3].y = 2000;

    struct Pair *p = arr;

    
    p += 2;
    if (p->x != 100) { putchar('F'); return 1; }
    if (p->y != 200) { putchar('F'); return 1; }

    
    int diff = p - arr;
    if (diff != 2) { putchar('F'); return 1; }

    
    struct Pair *old = p++;
    if (old->x != 100) { putchar('F'); return 1; }
    if (p->x != 1000) { putchar('F'); return 1; }

    
    --p;
    if (p->y != 200) { putchar('F'); return 1; }

    
    struct Pair *q = p + 1;
    if (q->y != 2000) { putchar('F'); return 1; }

    putchar('S');  
    putchar(10);
    return 0;
}
