#include "stdio.h"

struct P {
    int x;
    int y;
};

struct P pts[3];

int main(void) {
    pts[0].x = 3;
    pts[0].y = 4;
    pts[1].x = 6;
    pts[1].y = 8;

    int a = pts[0].x;
    int b = pts[1].x;
    putchar('0' + a + b);
    putchar('\n');
    return 0;
}
