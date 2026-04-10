#include <stdlib.h>

extern int putchar(int c);

void puts_simple(const char *s) {
    while (*s) {
        putchar(*s);
        s = s + 1;
    }
}

int main(void) {
    char buf[64];

    
    int v0 = atof("0.0");
    if (v0 != 0) { putchar('!'); return 1; }

    
    int v1 = atof("1.0");
    if (v1 != 32768) { putchar('!'); return 1; }

    
    int v2 = atof("2.5");
    if (v2 != 81920) { putchar('!'); return 1; }

    
    int vm = atof("-1.0");
    if (vm != -32768) { putchar('!'); return 1; }

    
    ftoa(v2, buf, 1);
    if (buf[0] != '2' || buf[1] != '.' || buf[2] != '5') {
        putchar('?');
        puts_simple(buf);
        putchar('\n');
        return 1;
    }

    
    int v3 = atof("3.14");
    
    ftoa(v3, buf, 2);
    if (buf[0] != '3' || buf[1] != '.') {
        putchar('?');
        puts_simple(buf);
        putchar('\n');
        return 1;
    }

    
    if (atof("") != 0) { putchar('!'); return 1; }

    
    if (atof("abc") != 0) { putchar('!'); return 1; }

    
    int v1e3 = atof("1e3");
    if (v1e3 != 32768000) { putchar('!'); return 1; }

    putchar('O');
    putchar('K');
    putchar('\n');
    return 0;
}
