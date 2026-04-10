#include "stdio.h"

struct Point { int x; int y; };

int sum_point(struct Point p) {
    return p.x + p.y;
}

int main() {
    int (*fp)(struct Point) = sum_point;
    struct Point p = {30, 35};
    
    int result = fp(p);
    putchar(result);   
    putchar(10);
    return 0;
}
