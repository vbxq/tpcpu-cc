#include "stdio.h"

int counter(void) {
    static int count = 0;
    count += 1;
    return count;
}

int accumulator(int val) {
    static int sum = 0;
    sum += val;
    return sum;
}

int main(void) {
    
    int a = counter();
    int b = counter();
    int c = counter();
    if (a != 1) { putchar('F'); putchar(10); return 1; }
    if (b != 2) { putchar('F'); putchar(10); return 1; }
    if (c != 3) { putchar('F'); putchar(10); return 1; }

    
    int x = accumulator(10);
    int y = accumulator(20);
    int z = accumulator(5);
    if (x != 10) { putchar('F'); putchar(10); return 1; }
    if (y != 30) { putchar('F'); putchar(10); return 1; }
    if (z != 35) { putchar('F'); putchar(10); return 1; }

    
    int d = counter();
    if (d != 4) { putchar('F'); putchar(10); return 1; }
    int w = accumulator(0);
    if (w != 35) { putchar('F'); putchar(10); return 1; }

    putchar('T');  
    putchar(10);
    return 0;
}
