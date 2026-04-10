#include "stdio.h"

int main(void) {
    int arr[] = {10, 20, 30};

    
    if (arr[0] != 10) { putchar('F'); putchar(10); return 1; }
    if (arr[1] != 20) { putchar('F'); putchar(10); return 1; }
    if (arr[2] != 30) { putchar('F'); putchar(10); return 1; }

    
    int *p = arr;
    p += 2;
    if (*p != 30) { putchar('F'); putchar(10); return 1; }

    putchar('N');  
    putchar(10);
    return 0;
}
