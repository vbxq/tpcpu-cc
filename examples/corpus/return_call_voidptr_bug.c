#include "stdio.h"
#include "stdlib.h"

void *wrap(void *ud, void *ptr, unsigned osize, unsigned nsize) {
    (void)ud;
    (void)osize;
    if (nsize == 0) {
        free(ptr);
        return (void *)0;
    } else {
        return realloc(ptr, nsize);
    }
}

int main() {
    char *p = (char *)wrap((void *)0, (void *)0, 8, 851);
    if ((unsigned)p == 851u) {
        putchar(89);
    } else if (p != (char *)0) {
        p[0] = 65;
        putchar(p[0]);
    } else {
        putchar(88);
    }
    putchar(10);
    return 0;
}
