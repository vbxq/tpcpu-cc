#include "stdio.h"

int compute() {
    int x = 10;
    x += 50;     
    x -= 3;      
    x *= 2;      
    x /= 2;      

    int i = 0;
    for (;;) {
        if (i >= 8) break;
        x++;
        i++;
    }
    

    return x;
}

int main() {
    int c = compute();
    putchar(c);
    putchar(10);
    return 0;
}
