#include "stdio.h"
#include "../ports/lua54/lua.h"
#include "../ports/lua54/lauxlib.h"
#include "../ports/lua54/lualib.h"

int main(void) {
    lua_State *L = luaL_newstate();
    int status;
    if (L == 0) {
        putchar(88);
        putchar(10);
        return 1;
    }
    luaL_openlibs(L);
    status = luaL_dostring(L, "return 40+2");
    if (status != LUA_OK) {
        putchar(69);
        putchar(10);
        lua_close(L);
        return 1;
    }
    printf("%d\n", (int)lua_tointeger(L, -1));
    lua_close(L);
    return 0;
}
