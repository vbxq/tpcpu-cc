#include "stdio.h"

struct Pair {
    int a;
    int b;
};

int main() {
    int ok = sizeof(int) == 4;
    if (ok && sizeof(struct Pair) == 8) {
        putchar(90);
    } else {
        putchar(88);
    }
    putchar(10);
    return 0;
}
