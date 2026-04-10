#include "stdio.h"

struct Point { int x; int y; };

struct Point transform(struct Point p) {
    struct Point r;
    r.x = p.x + 5;
    r.y = p.y + 10;
    return r;
}

int main() {
    struct Point (*fp)(struct Point) = transform;
    struct Point a = {20, 30};
    
    struct Point b = fp(a);
    
    putchar(b.x + b.y);
    putchar(10);
    return 0;
}
