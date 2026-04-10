#include <stdio.h>

int main(int argc, char **argv) {
    if (argc == 1 && argv != 0 && argv[0] != 0 && argv[1] == 0 && argv[0][0] == 0) {
        putchar('A');
        putchar('\n');
        return 0;
    }

    putchar('B');
    putchar('\n');
    return 1;
}
