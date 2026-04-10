#include "stdio.h"

int main() {
    int ok = 1;

    
    int x = 65;
    int *p = &x;
    int **pp = &p;
    if (**pp != 65) { ok = 0; }

    
    **pp = 66;
    if (x != 66) { ok = 0; }

    
    int *q = *pp;
    if (*q != 66) { ok = 0; }

    
    int y = 67;
    int *r = &y;
    int **rr = &r;
    if (**rr != 67) { ok = 0; }

    if (ok) {
        putchar(68); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
