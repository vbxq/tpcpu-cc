#include <stdlib.h>
#include <string.h>

extern int putchar(int c);

void puts_simple(const char *s) {
    while (*s) { putchar(*s); s = s + 1; }
}

int main(void) {
    char buf[40];

    
    utoa(0, buf, 10);
    if (buf[0] != '0' || buf[1] != 0) { putchar('1'); return 1; }

    
    utoa(255, buf, 16);
    if (buf[0] != 'f' || buf[1] != 'f' || buf[2] != 0) { putchar('2'); return 1; }

    
    utoa(42, buf, 10);
    if (buf[0] != '4' || buf[1] != '2' || buf[2] != 0) { putchar('3'); return 1; }

    
    utoa(4294967295u, buf, 16);
    if (strlen(buf) != 8) { putchar('4'); return 1; }
    if (buf[0] != 'f') { putchar('5'); return 1; }

    putchar('O');
    putchar('K');
    putchar('\n');
    return 0;
}
