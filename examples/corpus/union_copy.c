#include "stdio.h"

union Big { int a; char b[8]; };

int main() {
    int ok = 1;

    union Big u1;
    u1.b[0] = 1;
    u1.b[1] = 2;
    u1.b[2] = 3;
    u1.b[3] = 4;
    u1.b[4] = 5;
    u1.b[5] = 6;
    u1.b[6] = 7;
    u1.b[7] = 8;

    
    union Big u2;
    u2 = u1;

    
    if (u2.b[0] != 1) ok = 0;
    if (u2.b[4] != 5) ok = 0;
    if (u2.b[7] != 8) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
