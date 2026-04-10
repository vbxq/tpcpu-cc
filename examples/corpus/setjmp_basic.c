#include "setjmp.h"
#include "stdio.h"

jmp_buf buf;

void risky(int x) {
    if (x < 0) longjmp(buf, 1);
    printf("ok: %d\n", x);
}

int main(void) {
    int r = setjmp(buf);
    if (r == 0) {
        risky(5);
        risky(-1);
    } else {
        printf("caught: %d\n", r);
    }
    return 0;
}
