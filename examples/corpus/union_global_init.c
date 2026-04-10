#include "stdio.h"

union U { int a; int b; };

union U g1 = { 0x42 };
union U g2;

int main() {
    int ok = 1;

    if (g1.a != 0x42) ok = 0;
    if (g2.a != 0) ok = 0;

    g2.b = 55;
    if (g2.a != 55) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
