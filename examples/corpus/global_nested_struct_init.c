#include "stdio.h"

struct Inner { int a; int b; };
struct Outer { struct Inner x; int y; };

struct Outer g = { {30, 20}, 15 };

int main(void) {
    int sum = g.x.a + g.x.b + g.y;  

    
    int ok = 1;
    if (g.x.a != 30) ok = 0;
    if (g.x.b != 20) ok = 0;
    if (g.y != 15) ok = 0;
    if (sum != 65) ok = 0;

    if (ok) {
        putchar(sum);   
    }
    putchar(10);
    return 0;
}
