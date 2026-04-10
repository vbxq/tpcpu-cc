#include "stdio.h"
#include "string.h"

void greet(void) { putchar('H'); }
void farewell(void) { putchar('B'); }

typedef void (*Action)(void);

struct Command { const char *name; Action fn; };

struct Command commands[] = {
    { "hi", greet },
    { "bye", farewell },
};

int main() {
    if (strcmp(commands[0].name, "hi") == 0) {
        commands[0].fn();
    }
    if (strcmp(commands[1].name, "bye") == 0) {
        commands[1].fn();
    }
    putchar(10);
    return 0;
}
