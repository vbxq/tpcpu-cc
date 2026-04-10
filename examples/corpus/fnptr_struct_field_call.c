#include "stdio.h"

void print_A(void) {
    putchar(65);
    putchar(10);
}

void print_B(void) {
    putchar(66);
    putchar(10);
}

struct Handler {
    void (*fn)(void);
    int id;
};

int main(void) {
    struct Handler table[2];
    table[0].fn = print_A;
    table[0].id = 1;
    table[1].fn = print_B;
    table[1].id = 2;

    
    table[0].fn();
    return 0;
}
