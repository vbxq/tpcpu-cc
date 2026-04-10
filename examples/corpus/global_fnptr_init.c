#include "stdio.h"

int add(int a, int b) { return a + b; }
int sub(int a, int b) { return a - b; }

struct Op {
    int (*fn)(int, int);
    int id;
};

struct Op ops[2] = { {add, 1}, {sub, 2} };

int main(void) {
    int result = ops[0].fn(40, 25);
    putchar(result);
    putchar(10);
    return 0;
}
