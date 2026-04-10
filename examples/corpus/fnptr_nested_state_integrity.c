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

static void touch(State *L) {
    L->top.p = L->top.p + 1;
}

static int wrapper(State *L) {
    touch(L);
    return 1;
}

int main(void) {
    Slot stack[16];
    CallInfo base_ci;
    CallInfo cur_ci;
    State L;
    int (*fp)(State *) = wrapper;
    int r0;
    int r1;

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
    L.ci = &cur_ci;
    L.stack.p = stack;
    L.stack_last.p = stack + 15;
    L.tbclist.p = stack + 4;

    r0 = wrapper(&L);
    r1 = fp(&L);

    if (r0 == 1 &&
        r1 == 1 &&
        L.top.p == stack + 5 &&
        cur_ci.func.p == stack + 2 &&
        cur_ci.top.p == stack + 12 &&
        cur_ci.previous == &base_ci &&
        base_ci.next == &cur_ci &&
        cur_ci.nresults == 4 &&
        cur_ci.callstatus == 5) {
        putchar(65);
    } else {
        putchar(66);
    }
    putchar(10);
    return 0;
}
