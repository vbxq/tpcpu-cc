#include "stdio.h"

int ret_and(int a, int b) {
    return a && b;
}

int ret_or(int a, int b) {
    return a || b;
}

int identity(int x) {
    return x;
}

int main() {
    int ok = 1;

    
    int r1 = 3 && 5;       
    if (r1 != 1) { ok = 0; }

    int r2 = 0 && 5;       
    if (r2 != 0) { ok = 0; }

    int r3 = 5 && 0;       
    if (r3 != 0) { ok = 0; }

    int r4 = 0 && 0;       
    if (r4 != 0) { ok = 0; }

    
    int r5 = 0 || 5;       
    if (r5 != 1) { ok = 0; }

    int r6 = 3 || 0;       
    if (r6 != 1) { ok = 0; }

    int r7 = 0 || 0;       
    if (r7 != 0) { ok = 0; }

    int r8 = 3 || 5;       
    if (r8 != 1) { ok = 0; }

    
    if (ret_and(3, 5) != 1) { ok = 0; }
    if (ret_and(0, 5) != 0) { ok = 0; }
    if (ret_or(0, 5)  != 1) { ok = 0; }
    if (ret_or(0, 0)  != 0) { ok = 0; }

    
    if (identity(3 && 5) != 1) { ok = 0; }
    if (identity(0 || 7) != 1) { ok = 0; }
    if (identity(0 && 1) != 0) { ok = 0; }
    if (identity(0 || 0) != 0) { ok = 0; }

    
    int r9 = 42 && 99;
    if (r9 != 1) { ok = 0; }

    int r10 = 0 || 255;
    if (r10 != 1) { ok = 0; }

    
    int r11 = (3 && 5) + (0 || 1);  
    if (r11 != 2) { ok = 0; }

    
    int side = 0;
    int dummy = 0 && (side = 1);    
    if (side != 0) { ok = 0; }
    if (dummy != 0) { ok = 0; }

    int side2 = 0;
    int dummy2 = 1 || (side2 = 1);  
    if (side2 != 0) { ok = 0; }
    if (dummy2 != 1) { ok = 0; }

    if (ok) {
        putchar(76);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
