#include "stdio.h"

union Data { int i; char c[4]; };
struct Tagged { int tag; union Data data; };

int main() {
    int ok = 1;

    
    if (sizeof(struct Tagged) != 8) ok = 0;
    if (sizeof(union Data) != 4) ok = 0;

    struct Tagged t;
    t.tag = 1;
    t.data.i = 0x41;

    if (t.tag != 1) ok = 0;
    if (t.data.i != 0x41) ok = 0;

    
    if (t.data.c[3] != 0x41) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
