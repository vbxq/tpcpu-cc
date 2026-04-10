#include "stdio.h"

static void sink(int *p, float x) {
    *p += (int)x;
}

int main(void) {
    int a = 2;
    sink(&a, 504.0f);
    printf("%d\n", a);
    return 0;
}
