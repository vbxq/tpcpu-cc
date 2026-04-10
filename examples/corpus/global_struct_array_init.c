#include "stdio.h"

struct P {
    int x;
    int y;
};

struct P pts[3] = {{10, 20}, {25, 29}};

int main(void) {
    int a = pts[0].x;
    int b = pts[0].y;
    int c = pts[1].x;
    int d = pts[1].y;
    
    int e = pts[2].x;
    int f = pts[2].y;
    if (e != 0) {
        putchar('!');
        return 1;
    }
    if (f != 0) {
        putchar('?');
        return 1;
    }
    int sum = a + b;
    sum = sum + c;
    sum = sum + d;
    putchar(sum);
    putchar('\n');
    return 0;
}
