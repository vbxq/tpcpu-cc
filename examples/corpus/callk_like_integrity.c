#include "stdio.h"

typedef struct Slot {
    int v;
    int tt;
} Slot;

typedef Slot *StkId;

typedef union {
    StkId p;
    int offset;
} StkIdRel;

typedef struct CallInfo {
    StkIdRel func;
    StkIdRel top;
    struct CallInfo *previous;
    struct CallInfo *next;
    short nresults;
    unsigned short callstatus;
} CallInfo;

typedef struct State {
    int pad0;
    int pad1;
    int pad2;
    StkIdRel top;
    int *g;
    CallInfo *ci;
    StkIdRel stack_last;
    StkIdRel stack;
    void *openupval;
    StkIdRel tbclist;
} State;

static CallInfo *next_ci(State *L) {
    return L->ci->next;
}

static CallInfo *prep_callinfo(State *L, StkId func, int nret, int mask, StkId top) {
    CallInfo *ci = L->ci = next_ci(L);
    ci->func.p = func;
    ci->nresults = (short)nret;
    ci->callstatus = (unsigned short)mask;
    ci->top.p = top;
    return ci;
}

static int worker(State *L) {
    L->top.p = L->top.p + 1;
    return 0;
}

typedef int (*KFun)(State *, int, int);

static void callk_like(State *L, StkId func, int nargs, int nresults, int ctx, KFun k) {
    CallInfo *ci = prep_callinfo(L, func, nresults, 2, L->top.p + 20);
    int n = worker(L);
    if (k != 0) {
        n += k(L, ctx, nresults);
    }
    if (n == 12345) {
        putchar(88);
    }
    L->ci = ci->previous;
    (void)nargs;
}

static int cont(State *L, int ctx, int nresults) {
    (void)L;
    return ctx + nresults;
}

int main(void) {
    Slot stack[64];
    CallInfo base_ci;
    CallInfo cur_ci;
    State L;
    int sentinel = 123;

    base_ci.func.p = stack + 1;
    base_ci.top.p = stack + 8;
    base_ci.previous = 0;
    base_ci.next = &cur_ci;
    base_ci.nresults = 2;
    base_ci.callstatus = 3;

    cur_ci.func.p = stack + 2;
    cur_ci.top.p = stack + 12;
    cur_ci.previous = &base_ci;
    cur_ci.next = 0;
    cur_ci.nresults = 4;
    cur_ci.callstatus = 5;

    L.top.p = stack + 3;
    L.ci = &base_ci;
    L.stack.p = stack;
    L.stack_last.p = stack + 40;
    L.tbclist.p = stack + 4;

    callk_like(&L, stack + 3, 0, 1, 7, cont);

    if (sentinel == 123 &&
        L.top.p == stack + 4 &&
        L.ci == &base_ci &&
        cur_ci.func.p == stack + 3 &&
        cur_ci.top.p == stack + 23 &&
        cur_ci.previous == &base_ci &&
        cur_ci.nresults == 1 &&
        cur_ci.callstatus == 2) {
        putchar(65);
    } else {
        putchar(66);
    }
    putchar(10);
    return 0;
}
