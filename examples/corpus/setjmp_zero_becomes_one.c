#include "setjmp.h"
#include "stdio.h"

jmp_buf buf3;

int main(void) {
    int r = setjmp(buf3);
    if (r == 0) {
        longjmp(buf3, 0);
    }
    printf("%d\n", r);
    return 0;
}
