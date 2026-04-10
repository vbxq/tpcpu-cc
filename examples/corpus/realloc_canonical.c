#include <stdlib.h>
#include <string.h>

extern int putchar(int c);

void print_ok(void) {
    putchar('O');
    putchar('K');
    putchar('\n');
}

int main(void) {
    
    void *p = realloc((void *)0, 0);
    if (p != (void *)0) { putchar('!'); return 1; }

    
    char *s = (char *)realloc((void *)0, 16);
    if (s == (char *)0) { putchar('!'); return 1; }

    
    memcpy(s, "hello", 6);
    s = (char *)realloc(s, 64);
    if (s == (char *)0) { putchar('!'); return 1; }
    
    if (s[0] != 'h' || s[4] != 'o') { putchar('!'); return 1; }

    
    char *s2 = (char *)realloc(s, 64);
    if (s2 != s) { putchar('?'); } 

    
    char *s3 = (char *)realloc(s2, 4);
    if (s3 == (char *)0) { putchar('!'); return 1; }
    
    if (s3[0] != 'h') { putchar('!'); return 1; }

    
    void *s4 = realloc(s3, 0);
    if (s4 != (void *)0) { putchar('!'); return 1; }

    
    char *buf = (char *)malloc(4);
    memcpy(buf, "AB", 3);
    int i = 0;
    while (i < 20) {
        buf = (char *)realloc(buf, 4 + (i + 1) * 8);
        if (buf == (char *)0) { putchar('!'); return 1; }
        i = i + 1;
    }
    
    if (buf[0] != 'A' || buf[1] != 'B') { putchar('!'); return 1; }
    free(buf);

    print_ok();
    return 0;
}
