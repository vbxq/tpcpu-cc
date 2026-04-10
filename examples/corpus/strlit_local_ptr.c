#include "stdio.h"
#include "string.h"

int main() {
    
    char *s = "hello";
    if (strlen(s) != 5) {
        putchar(49); 
        return 1;
    }

    
    const char *t = "world";
    if (strlen(t) != 5) {
        putchar(50); 
        return 1;
    }

    
    if (strcmp(s, "hello") != 0) {
        putchar(51); 
        return 1;
    }

    
    if (strcmp(s, t) >= 0) {
        
        putchar(52); 
        return 1;
    }

    putchar(80); 
    putchar(10);
    return 0;
}
