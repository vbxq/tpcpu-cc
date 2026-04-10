#include "stdio.h"
#include "stdlib.h"
#include "string.h"

struct thing {
    int x;
    char *name;
};

int main(void) {
    struct thing *p;
    p = (struct thing *)malloc(8);
    if (p == 0) { putchar(79); putchar(10); return 1; }

    unsigned len;
    len = strlen("hello");
    char *nm;
    nm = (char *)malloc(len + 1);
    memcpy(nm, "hello", len + 1);
    p->x = 42;
    p->name = nm;

    
    char *rn;
    rn = p->name;
    if ((int)*rn == 104) { 
        putchar(49); 
    } else {
        putchar(88);
    }

    
    int ch;
    ch = (int)*(p->name);
    if (ch == 104) {
        putchar(50); 
    } else {
        putchar(88);
    }

    
    putchar((int)*(p->name));

    putchar(10);
    return 0;
}
