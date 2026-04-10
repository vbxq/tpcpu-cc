#include "stdio.h"
#include "string.h"

int main() {
    
    int eq = strcmp("abc", "abc");
    if (eq != 0) {
        putchar(88); 
        return 1;
    }

    
    int lt = strcmp("abc", "abd");
    if (lt >= 0) {
        putchar(89); 
        return 1;
    }

    
    int gt = strcmp("abc", "ab");
    if (gt <= 0) {
        putchar(90); 
        return 1;
    }

    
    int ee = strcmp("", "");
    if (ee != 0) {
        putchar(87); 
        return 1;
    }

    putchar(67); 
    putchar(10);
    return 0;
}
