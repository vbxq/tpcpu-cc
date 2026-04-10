#include "setjmp.h"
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

struct JumpNode;

typedef struct State {
    struct JumpNode *errorJmp;
    StkIdRel top;
    CallInfo *ci;
    StkIdRel stack;
    StkIdRel tbclist;
} State;

typedef void (*Pfunc)(State *L, void *ud);

typedef struct JumpNode {
    struct JumpNode *previous;
    jmp_buf b;
    volatile int status;
} JumpNode;

static void touch(State *L, void *ud) {
    (void)ud;
    L->top.p = L->top.p + 1;
}

static int rawrunprotected(State *L, Pfunc f, void *ud) {
    JumpNode lj;
    lj.status = 0;
    lj.previous = L->errorJmp;
    L->errorJmp = &lj;
    if (setjmp(lj.b) == 0) {
        (*f)(L, ud);
    }
    L->errorJmp = lj.previous;
    return lj.status;
}

int main(void) {
    Slot stack[16];
    CallInfo base_ci;
    CallInfo cur_ci;
    State L;
    int status;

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

    L.errorJmp = 0;
    L.top.p = stack + 3;
    L.ci = &cur_ci;
    L.stack.p = stack;
    L.tbclist.p = stack + 4;

    status = rawrunprotected(&L, touch, 0);

    if (status == 0 &&
        L.errorJmp == 0 &&
        L.top.p == stack + 4 &&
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
