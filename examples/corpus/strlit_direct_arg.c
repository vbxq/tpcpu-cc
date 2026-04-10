#include "stdio.h"
#include "string.h"

int main() {
    
    if (strlen("abc") != 3) {
        putchar(49); 
        return 1;
    }

    
    if (strcmp("abc", "abc") != 0) {
        putchar(50); 
        return 1;
    }
    if (strcmp("abc", "abd") >= 0) {
        putchar(51); 
        return 1;
    }

    
    if (memcmp("abc", "abc", 3) != 0) {
        putchar(52); 
        return 1;
    }

    
    if (strlen("") != 0) {
        putchar(53); 
        return 1;
    }

    putchar(68); 
    putchar(10);
    return 0;
}
