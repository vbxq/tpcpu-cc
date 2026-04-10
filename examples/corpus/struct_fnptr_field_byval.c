#include "stdio.h"

int add_one(int x) {
    return x + 1;
}

struct Op {
    int (*fn)(int);
    int val;
};

int dispatch(struct Op op) {
    return op.fn(op.val);
}

int main(void) {
    struct Op op;
    op.fn = add_one;
    op.val = 64;

    
    int result = dispatch(op);

    if (result == 65) {
        putchar(result);  
    }
    putchar(10);
    return 0;
}
