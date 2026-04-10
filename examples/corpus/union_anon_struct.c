#include "stdio.h"

struct Obj {
    int kind;
    union {
        int ival;
        int pval;
    };
};

int check_obj(struct Obj *o) {
    if (o->kind == 1) return o->ival;
    if (o->kind == 2) return o->pval;
    return 0;
}

int main(void) {
    struct Obj a;
    a.kind = 1;
    a.ival = 65;  

    struct Obj b;
    b.kind = 2;
    b.pval = 10;  

    putchar(check_obj(&a));
    putchar(check_obj(&b));
    return 0;
}
