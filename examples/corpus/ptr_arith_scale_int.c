#include "stdio.h"

int main(void) {
    int arr[6] = {10, 20, 30, 40, 50, 60};
    int *p = arr;

    
    p += 2;
    if (*p != 30) { putchar('F'); return 1; }

    
    p -= 1;
    if (*p != 20) { putchar('F'); return 1; }

    
    int *q = p + 3;
    if (*q != 50) { putchar('F'); return 1; }

    
    int diff = q - p;
    if (diff != 3) { putchar('F'); return 1; }

    
    int *old = p++;
    if (*old != 20) { putchar('F'); return 1; }
    if (*p != 30) { putchar('F'); return 1; }

    
    --p;
    if (*p != 20) { putchar('F'); return 1; }

    putchar('I');  
    putchar(10);
    return 0;
}
