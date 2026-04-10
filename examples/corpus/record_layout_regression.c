#include "stdio.h"
#include "stdlib.h"

struct CallInfoLike {
    int func;
    int top;
    int *previous;
    int *next;
    union {
        struct {
            int savedpc;
            int trap;
            int nextraargs;
        } l;
        struct {
            int k;
            int old_errfunc;
            int ctx;
        } c;
    } u;
    union {
        int funcidx;
        int nyield;
        int nres;
    } u2;
    short nresults;
    unsigned short callstatus;
};

struct FrameLike {
    char header[6];
    char status;
    char allowhook;
    unsigned short nci;
    int top;
    int *l_G;
    int *ci;
};

static void check(int cond) {
    if (!cond) abort();
}

int main(void) {
    struct CallInfoLike ci;
    struct FrameLike frame;

    check(sizeof(struct CallInfoLike) == 36);
    check((unsigned)((char *)&ci.u - (char *)&ci) == 16);
    check((unsigned)((char *)&ci.u2 - (char *)&ci) == 28);
    check((unsigned)((char *)&ci.nresults - (char *)&ci) == 32);

    check(sizeof(struct FrameLike) == 24);
    check((unsigned)((char *)&frame.top - (char *)&frame) == 12);
    check((unsigned)((char *)&frame.l_G - (char *)&frame) == 16);
    check((unsigned)((char *)&frame.ci - (char *)&frame) == 20);

    putchar('A');
    putchar(10);
    return 0;
}
