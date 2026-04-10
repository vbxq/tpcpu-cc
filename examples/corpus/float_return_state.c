#include "stdio.h"

static float retf(int *p) {
    *p = 7;
    return 504.0f;
}

int main(void) {
    int x = 2;
    float v = retf(&x);
    printf("%d\n", x);
    printf("%d\n", (int)v);
    return 0;
}
