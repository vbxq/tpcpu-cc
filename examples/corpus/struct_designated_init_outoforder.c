#include "stdio.h"

struct Point { int x; int y; };

int main(void) {
    struct Point p = { .y = 65, .x = 30 };
    
    
    putchar(p.y);
    putchar(10);
    return 0;
}
