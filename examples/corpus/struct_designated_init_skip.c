#include "stdio.h"

struct S { int x; int y; int z; };

int main(void) {
    
    struct S s = { .z = 65 };

    
    int ok = 1;
    if (s.x != 0) ok = 0;
    if (s.y != 0) ok = 0;
    if (s.z != 65) ok = 0;

    if (ok) {
        putchar(s.z);   
    }
    putchar(10);
    return 0;
}
