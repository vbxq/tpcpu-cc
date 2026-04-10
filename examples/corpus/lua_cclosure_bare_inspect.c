#include "stdio.h"
#include "../ports/lua54/lua.h"
#include "../ports/lua54/lauxlib.h"
#include "../ports/lua54/lstate.h"

extern int __dbg_precallc_enter;
extern int __dbg_precallc_after_f;
extern int __dbg_precallc_exit;
extern int __dbg_poscall_enter;
extern int __dbg_poscall_after;
extern int __dbg_poscall_exit;
extern void *__dbg_precallc_exit_ci;
extern void *__dbg_precallc_exit_top;
extern void *__dbg_poscall_exit_ci;
extern void *__dbg_poscall_exit_top;
extern void *__dbg_precallc_after_f_ci;
extern void *__dbg_precallc_after_f_top;
extern void *__dbg_poscall_prev;
extern void *__dbg_precallc_prepared_prev;
extern void *__dbg_callk_exit_ci;
extern void *__dbg_callk_exit_top;
extern void *__dbg_extendci_old_ci;
extern void *__dbg_extendci_old_next;
extern void *__dbg_extendci_new_ci;
extern void *__dbg_extendci_new_prev;
extern void *__dbg_precallc_before_f_ci;
extern void *__dbg_precallc_before_f_top;

static int ret_zero(lua_State *L) {
    (void)L;
    return 0;
}

int main(void) {
    lua_State *L = luaL_newstate();
    if (L == 0) {
        putchar(88);
        putchar(10);
        return 1;
    }
    if (L->ci == &L->base_ci) {
        putchar(80);
    } else {
        putchar(81);
    }
    if (L->ci->next == 0) {
        putchar(82);
    } else {
        putchar(83);
    }
    putchar(10);
    lua_pushcfunction(L, ret_zero);
    lua_call(L, 0, 0);
    if (__dbg_precallc_enter == 1 &&
        __dbg_precallc_after_f == 1 &&
        __dbg_precallc_exit == 1 &&
        __dbg_poscall_enter == 1 &&
        __dbg_poscall_after == 1 &&
        __dbg_poscall_exit == 1 &&
        __dbg_extendci_old_ci == &L->base_ci &&
        __dbg_extendci_old_next == 0 &&
        __dbg_extendci_new_prev == &L->base_ci &&
        __dbg_precallc_after_f_ci == &L->base_ci &&
        __dbg_poscall_exit_ci == &L->base_ci &&
        __dbg_precallc_exit_ci == &L->base_ci &&
        __dbg_callk_exit_ci == &L->base_ci &&
        __dbg_callk_exit_top == L->stack.p + 1 &&
        L->ci == &L->base_ci &&
        L->top.p == L->ci->func.p + 1) {
        putchar(65);
    } else {
        putchar(66);
        if (__dbg_precallc_enter == 1) putchar(80); else putchar(112);
        if (__dbg_precallc_after_f == 1) putchar(81); else putchar(113);
        if (__dbg_precallc_exit == 1) putchar(82); else putchar(114);
        if (__dbg_poscall_enter == 1) putchar(83); else putchar(115);
        if (__dbg_poscall_after == 1) putchar(84); else putchar(116);
        if (__dbg_poscall_exit == 1) putchar(85); else putchar(117);
        if (__dbg_poscall_exit_ci == &L->base_ci) {
            putchar(71);
        } else {
            putchar(72);
        }
        if (__dbg_precallc_after_f_ci == &L->base_ci) {
            putchar(83);
        } else {
            putchar(84);
        }
        if (__dbg_precallc_prepared_prev == &L->base_ci) {
            putchar(85);
        } else {
            putchar(86);
        }
        if (__dbg_poscall_prev == &L->base_ci) {
            putchar(87);
        } else {
            putchar(88);
        }
        if (__dbg_precallc_exit_ci == &L->base_ci) {
            putchar(73);
        } else {
            putchar(74);
        }
        if (__dbg_callk_exit_ci == &L->base_ci) {
            putchar(75);
        } else {
            putchar(76);
        }
        if (L->ci == &L->base_ci) {
            putchar(67);
        } else {
            putchar(68);
        }
        if (__dbg_poscall_exit_top == L->stack.p + 1) {
            putchar(77);
        } else {
            putchar(78);
        }
        if (__dbg_extendci_old_ci == &L->base_ci) {
            putchar(89);
        } else {
            putchar(90);
        }
        if (__dbg_extendci_old_next == 0) {
            putchar(97);
        } else {
            putchar(98);
        }
        if (__dbg_extendci_new_prev == &L->base_ci) {
            putchar(99);
        } else {
            putchar(100);
        }
        if (__dbg_precallc_exit_top == L->stack.p + 1) {
            putchar(79);
        } else {
            putchar(80);
        }
        if (__dbg_callk_exit_top == L->stack.p + 1) {
            putchar(81);
        } else {
            putchar(82);
        }
        if (L->top.p == L->ci->func.p + 1) {
            putchar(69);
        } else {
            putchar(70);
        }
    }
    printf("h=%d\r\n", (int)L->hookmask);
    printf("%d %d %d %d %d %d\r\n",
        (int)(unsigned)__dbg_extendci_new_prev,
        (int)(unsigned)__dbg_extendci_new_ci,
        (int)(unsigned)__dbg_precallc_prepared_prev,
        (int)(unsigned)__dbg_precallc_after_f_ci,
        (int)(unsigned)__dbg_poscall_exit_ci,
        (int)(unsigned)L->ci,
        (int)(unsigned)&L->base_ci);
    printf("%d %d %d %d\r\n",
        (int)(unsigned)L->stack.p,
        (int)(unsigned)L->top.p,
        (int)(unsigned)L->stack_last.p,
        (int)(unsigned)L->ci->func.p);
    printf("%d %d\r\n",
        (int)(unsigned)__dbg_precallc_before_f_ci,
        (int)(unsigned)__dbg_precallc_before_f_top);
    putchar(10);
    lua_close(L);
    return 0;
}
