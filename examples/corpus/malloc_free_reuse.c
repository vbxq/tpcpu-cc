#include "stdio.h"
#include "stdlib.h"

int main() {
    int *p1 = (int *)malloc(4);
    if (p1 == 0) {
        putchar(70);
        putchar(10);
        return 1;
    }
    *p1 = 99;
    free(p1);

    
    int *p2 = (int *)malloc(4);
    if (p2 == 0) {
        putchar(70);
        putchar(10);
        return 1;
    }
    *p2 = 77;
    int v = *p2;
    free(p2);

    if (v == 77) {
        putchar(82); 
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
