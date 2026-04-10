#include "stdio.h"

struct Point { int x; int y; };

int main() {
    
    struct Point p = { .x = 30, .y = 35 };

    
    int ok = 1;
    if (p.x != 30) ok = 0;
    if (p.y != 35) ok = 0;

    
    struct Point q = { .x = 65 };
    if (q.x != 65) ok = 0;
    

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
