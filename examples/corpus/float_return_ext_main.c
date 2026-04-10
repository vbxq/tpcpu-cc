#include "stdio.h"

float retf(int *p);

int main(void) {
    int x = 2;
    float v = retf(&x);
    printf("%d\n", x);
    printf("%d\n", (int)v);
    return 0;
}
