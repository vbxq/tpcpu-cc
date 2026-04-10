#include "stdio.h"

int main(void) {
    char buf[] = "ABCDEF";
    char *p = buf;

    
    p += 2;
    if (*p != 'C') { putchar('F'); return 1; }

    
    int diff = p - buf;
    if (diff != 2) { putchar('F'); return 1; }

    
    char *old = p++;
    if (*old != 'C') { putchar('F'); return 1; }
    if (*p != 'D') { putchar('F'); return 1; }

    
    char *q = p + 2;
    if (*q != 'F') { putchar('F'); return 1; }

    putchar('C');  
    putchar(10);
    return 0;
}
