#include "stdio.h"

struct Holder {
    int guard_before;
    int grid[3][2];
    int guard_after;
};

int main() {
    struct Holder h;
    int i;
    int j;

    h.guard_before = 11;
    h.guard_after = 22;

    for (i = 0; i < 3; i++) {
        for (j = 0; j < 2; j++) {
            h.grid[i][j] = i * 10 + j;
        }
    }

    if (h.guard_before == 11 &&
        h.guard_after == 22 &&
        h.grid[2][1] == 21) {
        putchar('A');
        putchar('\n');
        return 0;
    }

    putchar('X');
    putchar('\n');
    return 1;
}
