#include "stdio.h"
#include "string.h"

int main() {
    int src;
    int dst;
    src = 42;
    dst = 0;

    void *p = memcpy(&dst, &src, 4);

    if (p == &dst && dst == 42) {
        putchar(82);
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
