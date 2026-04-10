#include "stdio.h"

union U { int a; char b[8]; };

int main() {
    int ok = 1;

    
    if (sizeof(union U) != 8) ok = 0;

    
    union U u;
    u.a = 0x41;
    if (u.a != 0x41) ok = 0;

    

    u.a = 0x41424344;
    if (u.b[0] != 0x41) ok = 0;
    if (u.b[3] != 0x44) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
