#include "stdio.h"

int main() {
    int a = 0;
    int b = 1;

    
    int r1 = 0;
    if (a || b) {
        r1 = 1;
    }

    
    int r2 = 0;
    if (b || a) {
        r2 = 1;
    }

    
    int r3 = 1;
    if (a || a) {
        r3 = 0;
    }

    
    
    
    int sum = r1 + r2 + r3;
    putchar(76 + sum);
    putchar(10);
    return 0;
}
