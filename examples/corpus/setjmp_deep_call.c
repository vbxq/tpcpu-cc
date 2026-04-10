#include "setjmp.h"
#include "stdio.h"

jmp_buf buf2;

void c(void) {
    longjmp(buf2, 42);
}

void b(void) {
    c();
}

void a(void) {
    b();
}

int main(void) {
    if (setjmp(buf2) == 0) {
        a();
    } else {
        printf("deep: 42\n");
    }
    return 0;
}
