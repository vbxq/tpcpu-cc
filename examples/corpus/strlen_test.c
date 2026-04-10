#include "stdio.h"
#include "string.h"

int main() {
    
    unsigned len0 = strlen("");
    if (len0 != 0) {
        putchar(88); 
        return 1;
    }

    
    unsigned len3 = strlen("abc");
    if (len3 != 3) {
        putchar(89); 
        return 1;
    }

    
    unsigned len5 = strlen("hello");
    if (len5 != 5) {
        putchar(90); 
        return 1;
    }

    putchar(76); 
    putchar(10);
    return 0;
}
