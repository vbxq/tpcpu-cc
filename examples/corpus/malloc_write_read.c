#include "stdio.h"
#include "stdlib.h"

int main() {
    unsigned char *buf = (unsigned char *)malloc(8);
    if (buf == 0) {
        putchar(70);
        putchar(10);
        return 1;
    }
    
    int i = 0;
    while (i < 8) {
        *(buf + i) = (unsigned char)(i + 10);
        i = i + 1;
    }
    
    int ok = 1;
    i = 0;
    while (i < 8) {
        if (*(buf + i) != (unsigned char)(i + 10)) {
            ok = 0;
        }
        i = i + 1;
    }
    free(buf);
    if (ok) {
        putchar(87); 
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
