#include "stdio.h"

struct Pair { int x; int y; };

void test_sizeof(void) {
    static int ptr_size = sizeof(int *);
    static int struct_size = sizeof(struct Pair);
    static int int_size = sizeof(int);
    static int char_size = sizeof(char);

    
    if (ptr_size != 4) { putchar('F'); putchar(10); return; }
    if (struct_size != 8) { putchar('F'); putchar(10); return; }
    if (int_size != 4) { putchar('F'); putchar(10); return; }
    if (char_size != 1) { putchar('F'); putchar(10); return; }

    
    static int buf_slots = 16 / sizeof(int);
    if (buf_slots != 4) { putchar('F'); putchar(10); return; }

    putchar('W');  
}

int main(void) {
    test_sizeof();
    putchar(10);
    return 0;
}
