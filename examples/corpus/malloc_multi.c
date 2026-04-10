#include "stdio.h"
#include "stdlib.h"

int main() {
    int *a = (int *)malloc(4);
    int *b = (int *)malloc(4);
    int *c = (int *)malloc(4);
    if (a == 0 || b == 0 || c == 0) {
        putchar(70); 
        putchar(10);
        return 1;
    }
    *a = 10;
    *b = 20;
    *c = 30;
    int sum = *a + *b + *c;
    free(a);
    free(b);
    free(c);
    if (sum == 60) {
        putchar(77); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
