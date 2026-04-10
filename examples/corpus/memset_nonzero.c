#include "stdio.h"
#include "string.h"

int main() {
    int val;
    val = 0;

    memset(&val, 65, 1);

    if (val != 0) {
        putchar(78);
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
