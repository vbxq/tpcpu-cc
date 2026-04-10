#include "stdio.h"
#include "../ports/lua54/lua.h"
#include "../ports/lua54/lauxlib.h"

static int ret_zero(lua_State *L) {
    putchar(67);
    putchar('\n');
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
    printf("%d\n", lua_gettop(L));
    lua_pushcfunction(L, ret_zero);
    printf("%d\n", lua_gettop(L));
    lua_call(L, 0, 0);
    printf("%d\n", lua_gettop(L));
    putchar(10);
    lua_close(L);
    return 0;
}
