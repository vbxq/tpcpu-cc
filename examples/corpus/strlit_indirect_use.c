#include "stdio.h"
#include "string.h"

int main() {
    
    char *s = "abc";
    unsigned len = strlen(s);
    if (len != 3) {
        putchar(49); 
        return 1;
    }

    
    const char *t = "abc";
    int cmp = strcmp(s, t);
    if (cmp != 0) {
        putchar(50); 
        return 1;
    }

    
    int cmp2 = strcmp(t, "xyz");
    if (cmp2 >= 0) {
        putchar(51); 
        return 1;
    }

    putchar(73); 
    putchar(10);
    return 0;
}
