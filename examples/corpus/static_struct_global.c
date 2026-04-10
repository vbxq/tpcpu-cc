#include "stdio.h"

struct P {
    int x;
    int y;
};

static struct P init_g = {30, 45};
static struct P zero_g;

int main(void) {
    zero_g.x = 7;
    zero_g.y = 4;
    int a = init_g.x;
    int b = init_g.y;
    int c = zero_g.x;
    int d = zero_g.y;
    int sum = a + b;
    sum = sum + c;
    sum = sum + d;
    putchar(sum);
    putchar('\n');
    return 0;
}
