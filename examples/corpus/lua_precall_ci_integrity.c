#include "string.h"

#include "lua.h"
#include "lstate.h"
#include "lobject.h"

static int worker(lua_State *L) {
    lua_pushboolean(L, 1);
    return 1;
}

static int precall_like(lua_State *L, StkId func, int nresults, lua_CFunction f) {
    CallInfo *ci = L->ci = L->ci->next;
    ci->func.p = func;
    ci->nresults = (short)nresults;
    ci->callstatus = CIST_C;
    ci->top.p = L->top.p + LUA_MINSTACK;

    if ((*f)(L) != 1) return 66;
    if (ci != L->ci) return 67;
    if (ci->func.p != func) return 68;
    if (ci->top.p != func + 1 + LUA_MINSTACK) return 69;
    if (ci->previous == 0) return 70;
    if (ci->nresults != nresults) return 71;
    if (ci->callstatus != CIST_C) return 72;
    return 65;
}

int main(void) {
    StackValue stack[64];
    lua_State L;
    CallInfo base_ci;
    CallInfo cur_ci;
    int result;

    memset(stack, 0, sizeof(stack));
    memset(&L, 0, sizeof(L));
    memset(&base_ci, 0, sizeof(base_ci));
    memset(&cur_ci, 0, sizeof(cur_ci));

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
    return result == 65 ? 0 : 1;
}
