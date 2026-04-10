#include "stdio.h"
#include "../ports/lua54/lua.h"
#include "../ports/lua54/lauxlib.h"

static int ret_one(lua_State *L) {
    putchar(67);
    putchar('\n');
    lua_pushinteger(L, 65);
    return 1;
}

int main(void) {
    lua_State *L = luaL_newstate();
    int top_before;
    if (L == 0) {
        putchar(88);
        putchar(10);
        return 1;
    }
    top_before = lua_gettop(L);
    lua_pushcfunction(L, ret_one);
    printf("%d\n", top_before);
    printf("%d\n", lua_gettop(L));
    lua_call(L, 0, 1);
    printf("%d\n", lua_gettop(L));
    if (lua_tointeger(L, -1) == 65) {
        putchar(65);
    } else {
        putchar(90);
    }
    putchar(10);
    lua_close(L);
    return 0;
}
