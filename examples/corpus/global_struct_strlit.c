#include "stdio.h"
#include "string.h"

struct Entry { const char *name; int value; };

struct Entry table[] = {
    { "hello", 1 },
    { "world", 2 },
};

int main() {
    int ok = 1;
    if (strcmp(table[0].name, "hello") != 0) ok = 0;
    if (table[0].value != 1) ok = 0;
    if (strcmp(table[1].name, "world") != 0) ok = 0;
    if (table[1].value != 2) ok = 0;

    if (ok) putchar('A');
    putchar(10);
    return 0;
}
