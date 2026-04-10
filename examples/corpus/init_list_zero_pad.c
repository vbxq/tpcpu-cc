#include "stdio.h"

int main(void) {
    int arr[5] = {1, 2};

    
    if (arr[0] != 1) { putchar('F'); putchar(10); return 1; }
    if (arr[1] != 2) { putchar('F'); putchar(10); return 1; }

    
    if (arr[2] != 0) { putchar('F'); putchar(10); return 1; }
    if (arr[3] != 0) { putchar('F'); putchar(10); return 1; }
    if (arr[4] != 0) { putchar('F'); putchar(10); return 1; }

    putchar('Z');  
    putchar(10);
    return 0;
}
