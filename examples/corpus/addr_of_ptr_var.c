#include "stdio.h"

void set_ptr(char **pp, char *val) {
    *pp = val;
}

int strtol_simple(const char *s, char **endptr) {
    int result = 0;
    while (*s >= '0' && *s <= '9') {
        result = result * 10 + (*s - '0');
        s++;
    }
    if (endptr) *endptr = (char *)s;
    return result;
}

int main(void) {
    
    char buf[] = "hello";
    char *p = buf;
    set_ptr(&p, buf + 2);
    if (*p != 'l') { putchar('!'); return 1; }

    
    char num[] = "42 rest";
    char *end;
    int val = strtol_simple(num, &end);
    if (val != 42) { putchar('!'); return 1; }
    if (*end != ' ') { putchar('!'); return 1; }

    putchar('A');
    putchar(10);
    return 0;
}
