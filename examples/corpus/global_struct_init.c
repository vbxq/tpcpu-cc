#include "stdio.h"

struct P {
    int x;
    int y;
};

struct P g = {30, 45};

int main(void) {
    int sum = g.x + g.y;
    putchar(sum);
    putchar('\n');
    return 0;
}
