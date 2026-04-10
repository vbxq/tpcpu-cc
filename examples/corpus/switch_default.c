#include "stdio.h"

int test(int x) {
    int result = 0;
    switch (x) {
        case 1:
            result = 1;
            break;
        case 2:
            result = 2;
            break;
        default:
            result = 99;
            break;
    }
    return result;
}

int main() {
    int a = test(1);
    int b = test(2);
    int c = test(42);

    
    if (a == 1 && b == 2 && c == 99) {
        putchar(68);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
