#include "stdio.h"
#include "string.h"

int check_lengths() {
    char *a = "x";
    char *b = "xy";
    char *c = "xyz";
    if (strlen(a) != 1) return 1;
    if (strlen(b) != 2) return 2;
    if (strlen(c) != 3) return 3;
    return 0;
}

int check_compare() {
    const char *p = "alpha";
    const char *q = "beta";
    if (strcmp(p, q) >= 0) return 4;
    if (strcmp(q, p) <= 0) return 5;
    if (strcmp(p, "alpha") != 0) return 6;
    return 0;
}

int main() {
    int r1 = check_lengths();
    if (r1 != 0) {
        putchar(48 + r1); 
        return 1;
    }

    int r2 = check_compare();
    if (r2 != 0) {
        putchar(48 + r2);
        return 1;
    }

    
    if (strcmp("same", "same") != 0) {
        putchar(55); 
        return 1;
    }

    putchar(77); 
    putchar(10);
    return 0;
}
