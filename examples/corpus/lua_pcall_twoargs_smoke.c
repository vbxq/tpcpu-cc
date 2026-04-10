#include "stdio.h"
#include "../ports/lua54/lua.h"
#include "../ports/lua54/lauxlib.h"

static int check_args(lua_State *L) {
    if (lua_gettop(L) != 2) {
        putchar(84);
        putchar(10);
        return 0;
    }
    if (lua_tointeger(L, 1) != 123) {
        putchar(73);
        putchar(10);
        return 0;
    }
    if (lua_touserdata(L, 2) != (void *)0x1234) {
        putchar(85);
        putchar(10);
        return 0;
    }
    putchar(79);
    putchar(10);
    return 0;
}

int main(void) {
    lua_State *L = luaL_newstate();
    int status;
    if (L == 0) {
        putchar(88);
        putchar(10);
        return 1;
    }
    lua_pushcfunction(L, check_args);
    lua_pushinteger(L, 123);
    lua_pushlightuserdata(L, (void *)0x1234);
    status = lua_pcall(L, 2, 0, 0);
    if (status != LUA_OK) {
        putchar(69);
        putchar(10);
        lua_close(L);
        return 1;
    }
    lua_close(L);
    return 0;
}
