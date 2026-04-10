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

static void push_bool(State *L, int b) {
    L->top.p->tt = b ? 17 : 16;
    L->top.p = L->top.p + 1;
}

static int worker(State *L) {
    push_bool(L, 1);
    return 1;
}

static int precall_like(State *L, StkId func, int nresults, int (*f)(State *)) {
    CallInfo *ci = prep_callinfo(L, func, nresults, 2, L->top.p + 20);
    int n = (*f)(L);
    if (n != 1) return 66;
    if (ci != L->ci) return 67;
    if (ci->func.p != func) return 68;
    if (ci->top.p != func + 20) return 69;
    if (ci->previous == 0) return 70;
    if (ci->nresults != nresults) return 71;
    if (ci->callstatus != 2) return 72;
    return 65;
}

int main(void) {
    Slot stack[64];
    CallInfo base_ci;
    CallInfo cur_ci;
    State L;
    int result;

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

    result = precall_like(&L, stack + 3, 1, worker);
    putchar(result);
    putchar(10);
    return 0;
}
