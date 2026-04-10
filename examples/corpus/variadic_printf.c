#include "stdio.h"
#include "string.h"

int printf(const char *fmt, ...);
int sprintf(char *buf, const char *fmt, ...);
int snprintf(char *buf, unsigned n, const char *fmt, ...);

int main() {
    
    char buf[32];
    sprintf(buf, "%d+%d=%d", 3, 4, 7);
    

    
    char small[4];
    snprintf(small, 4, "abcdef");
    

    int ok = 1;
    if (strlen(buf) != 5) ok = 0;
    if (buf[0] != '3') ok = 0;
    if (buf[4] != '7') ok = 0;
    if (strlen(small) != 3) ok = 0;
    if (small[0] != 'a') ok = 0;
    if (small[2] != 'c') ok = 0;

    if (ok) {
        putchar(80); 
    }
    return 0;
}
