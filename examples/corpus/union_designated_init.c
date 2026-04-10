#include "stdio.h"

union V { int x; int y; };

int main() {
    int ok = 1;

    
    union V v1 = { 42 };
    if (v1.x != 42) ok = 0;

    
    union V v2 = { .y = 99 };
    if (v2.y != 99) ok = 0;

    
    union V v3 = { 0 };
    if (v3.x != 0) ok = 0;
    if (v3.y != 0) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
