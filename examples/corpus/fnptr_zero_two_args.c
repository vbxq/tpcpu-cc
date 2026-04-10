#include "stdio.h"

static int ret_a(void) { return 65; }
static int sum_ascii(int a, int b) { return a + b; }

int main(void) {
    int (*fp0)(void) = ret_a;
    int (*fp2)(int, int) = sum_ascii;

    int a0 = ret_a();
    int a1 = fp0();
    int b0 = sum_ascii(30, 36);
    int b1 = fp2(31, 35);

    if (a0 == 65 && a1 == 65 && b0 == 66 && b1 == 66) {
        putchar(65);
    } else {
        putchar(66);
    }
    putchar(10);
    return 0;
}
