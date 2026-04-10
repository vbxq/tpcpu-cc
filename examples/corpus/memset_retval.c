#include "stdio.h"
#include "string.h"

int main() {
    int val;
    val = 0;

    void *p = memset(&val, 0, 4);

    if (p == &val) {
        putchar(82);
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
