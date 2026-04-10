#include "stdio.h"
#include "string.h"

int main(void) {
    char buf[10] = "Hi";

    
    if (buf[0] != 'H') { putchar('F'); putchar(10); return 1; }
    if (buf[1] != 'i') { putchar('F'); putchar(10); return 1; }
    if (buf[2] != 0)   { putchar('F'); putchar(10); return 1; }

    
    if (buf[3] != 0) { putchar('F'); putchar(10); return 1; }
    if (buf[4] != 0) { putchar('F'); putchar(10); return 1; }
    if (buf[5] != 0) { putchar('F'); putchar(10); return 1; }
    if (buf[9] != 0) { putchar('F'); putchar(10); return 1; }

    
    unsigned len = strlen(buf);
    if (len != 2) { putchar('F'); putchar(10); return 1; }

    putchar('P');  
    putchar(10);
    return 0;
}
