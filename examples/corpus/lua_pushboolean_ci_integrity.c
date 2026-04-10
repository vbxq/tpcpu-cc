#include "string.h"

#include "lua.h"
#include "lstate.h"
#include "lobject.h"

static void fail(void) {
    for (;;) {
    }
}

int main(void) {
    StackValue stack[8];
    lua_State L;
    CallInfo ci;

    memset(stack, 0, sizeof(stack));
    memset(&L, 0, sizeof(L));
    memset(&ci, 0, sizeof(ci));

    L.top.p = stack + 1;
    L.ci = &ci;
    L.stack.p = stack;
    L.stack_last.p = stack + 7;
    L.tbclist.p = stack;

    ci.func.p = stack;
    ci.top.p = stack + 6;
    ci.previous = 0;
    ci.next = 0;
    ci.nresults = 1;
    ci.callstatus = 2;

    lua_pushboolean(&L, 1);

    if (L.top.p == stack + 2 &&
        ci.func.p == stack &&
        ci.top.p == stack + 6 &&
        ci.previous == 0 &&
        ci.next == 0 &&
        ci.nresults == 1 &&
        ci.callstatus == 2) {
        return 0;
    }

    fail();
    return 1;
}
