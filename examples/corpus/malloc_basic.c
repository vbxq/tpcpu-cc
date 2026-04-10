#include "stdio.h"
#include "stdlib.h"

int main() {
    int *p = (int *)malloc(4);
    if (p == 0) {
        putchar(70); 
        putchar(10);
        return 1;
    }
    *p = 42;
    int v = *p;
    free(p);
    if (v == 42) {
        putchar(65); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
