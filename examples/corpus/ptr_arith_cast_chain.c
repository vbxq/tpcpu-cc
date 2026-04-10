#include "stdio.h"

int main(void) {
    int arr[4] = {0x41, 0x42, 0x43, 0x44};

    
    int *ip = arr;
    ip += 2;
    if (*ip != 0x43) { putchar('F'); return 1; }

    
    int *base = arr;
    unsigned char *cp = (unsigned char *)base;
    
    cp += 4;
    
    int *ip2 = (int *)cp;
    if (*ip2 != 0x42) { putchar('F'); return 1; }

    putchar('X');  
    putchar(10);
    return 0;
}
