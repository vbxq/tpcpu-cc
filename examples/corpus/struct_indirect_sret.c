#include "stdio.h"

struct Point { int x; int y; };

struct Point make_point(int x, int y) {
    struct Point p;
    p.x = x;
    p.y = y;
    return p;
}

int main() {
    struct Point (*fp)(int, int) = make_point;
    
    struct Point r = fp(30, 35);
    putchar(r.x + r.y);   
    putchar(10);
    return 0;
}
