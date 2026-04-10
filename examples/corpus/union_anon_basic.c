#include "stdio.h"

struct S {
    int tag;
    union {
        int i;
        char c;
    };
};

int main(void) {
    struct S s;
    s.tag = 1;
    s.i = 65;  

    
    if (s.i == 65 && s.tag == 1) {
        putchar(65);   
        putchar(10);
    }
    return 0;
}
