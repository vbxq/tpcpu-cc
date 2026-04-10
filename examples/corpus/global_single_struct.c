#include "stdio.h"

struct P {
    int x;
    int y;
};

struct P g;

int main(void) {
    
    int pre = g.x + g.y;
    if (pre != 0) {
        putchar('!');
        return 1;
    }
    g.x = 3;
    g.y = 4;
    int sum = g.x + g.y;
    putchar('0' + sum);
    putchar('\n');
    return 0;
}
