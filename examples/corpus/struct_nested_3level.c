#include "stdio.h"

struct C { int x; };
struct B { struct C c; int y; };
struct A { struct B b; int z; };

int main(void) {
    
    struct A a = { { {20}, 25 }, 20 };

    
    int cx = a.b.c.x;   
    int by = a.b.y;     
    int az = a.z;       

    int sum = cx + by + az;  

    
    int ok = 1;
    if (cx != 20) ok = 0;
    if (by != 25) ok = 0;
    if (az != 20) ok = 0;
    if (sum != 65) ok = 0;

    if (ok) {
        putchar(sum);   
    }
    putchar(10);
    return 0;
}
