#include "stdio.h"

int main() {
    char buf[6];
    buf[0] = 65;
    buf[1] = 66;
    buf[2] = 67;
    buf[3] = 68;
    buf[4] = 69;
    buf[5] = 70;

    char *q = buf;
    q += 5;   
    q -= 2;   
    q -= 1;   

    putchar(*q + 12); 
    putchar(10);
    return 0;
}
