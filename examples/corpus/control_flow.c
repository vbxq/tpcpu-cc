#include "stdio.h"

int main() {
    int i = 0;
    int sum = 0;
    int ready = 1;

    for (i = 0; i < 3; i = i + 1) {
        sum = sum + i;
    }

    if (sum == 3 && ready) {
        putchar(67);
    } else {
        putchar(88);
    }

    putchar(10);
    return 0;
}
