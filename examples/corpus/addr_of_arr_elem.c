#include "stdio.h"

struct P { int x; int y; };

struct P gpts[3];

int main(void) {
    
    struct P *p = &gpts[1];
    p->x = 30;

    
    struct P lpts[3];
    lpts[0].x = 0;
    lpts[1].x = 0;
    lpts[2].x = 0;
    struct P *q = &lpts[2];
    q->x = 35;

    
    int sum = gpts[1].x + lpts[2].x;
    putchar(sum);
    putchar('\n');
    return 0;
}
