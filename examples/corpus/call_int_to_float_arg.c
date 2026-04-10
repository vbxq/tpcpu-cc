#include "stdio.h"

static float echo_float(float x) {
    return x;
}

int main() {
    int value = (int)echo_float(504);
    if (value == 504) {
        putchar(65);
    } else {
        putchar(90);
    }
    putchar(10);
    return 0;
}
