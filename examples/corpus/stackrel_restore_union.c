#include "stdio.h"

typedef struct StackValue {
    int v;
    int tt;
} StackValue;

typedef StackValue *StkId;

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

typedef struct lua_State {
    int header0;
    int header1;
    int header2;
    StkIdRel top;
    int *l_G;
    CallInfo *ci;
    StkIdRel stack_last;
    StkIdRel stack;
    void *openupval;
    StkIdRel tbclist;
} lua_State;

static int savestack(lua_State *L, StkId pt) {
    return (int)((char *)pt - (char *)L->stack.p);
}

static StkId restorestack(lua_State *L, int n) {
    return (StkId)((char *)L->stack.p + n);
}

static void relstack(lua_State *L) {
    CallInfo *ci;
    L->top.offset = savestack(L, L->top.p);
    L->tbclist.offset = savestack(L, L->tbclist.p);
    for (ci = L->ci; ci != 0; ci = ci->previous) {
        ci->top.offset = savestack(L, ci->top.p);
        ci->func.offset = savestack(L, ci->func.p);
    }
}

static void correctstack(lua_State *L) {
    CallInfo *ci;
    L->top.p = restorestack(L, L->top.offset);
    L->tbclist.p = restorestack(L, L->tbclist.offset);
    for (ci = L->ci; ci != 0; ci = ci->previous) {
        ci->top.p = restorestack(L, ci->top.offset);
        ci->func.p = restorestack(L, ci->func.offset);
    }
}

int main(void) {
    StackValue old_stack[64];
    StackValue new_stack[64];
    CallInfo base_ci;
    CallInfo cur_ci;
    lua_State L;

    base_ci.func.p = old_stack + 1;
    base_ci.top.p = old_stack + 10;
    base_ci.previous = 0;
    base_ci.next = &cur_ci;
    base_ci.nresults = 2;
    base_ci.callstatus = 3;

    cur_ci.func.p = old_stack + 2;
    cur_ci.top.p = old_stack + 20;
    cur_ci.previous = &base_ci;
    cur_ci.next = 0;
    cur_ci.nresults = 4;
    cur_ci.callstatus = 5;

    L.top.p = old_stack + 3;
    L.ci = &cur_ci;
    L.stack.p = old_stack;
    L.stack_last.p = old_stack + 40;
    L.tbclist.p = old_stack + 4;

    relstack(&L);
    L.stack.p = new_stack;
    L.stack_last.p = new_stack + 40;
    correctstack(&L);

    if (L.top.p == new_stack + 3 &&
        L.tbclist.p == new_stack + 4 &&
        cur_ci.func.p == new_stack + 2 &&
        cur_ci.top.p == new_stack + 20 &&
        base_ci.func.p == new_stack + 1 &&
        base_ci.top.p == new_stack + 10 &&
        cur_ci.previous == &base_ci &&
        base_ci.next == &cur_ci &&
        cur_ci.nresults == 4 &&
        base_ci.callstatus == 3) {
        putchar(65);
    } else {
        putchar(66);
    }
    putchar(10);
    return 0;
}
