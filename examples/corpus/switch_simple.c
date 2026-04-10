#include "stdio.h"

int classify(int x) {
    switch (x) {
        case 1:
            return 10;
        case 2:
            return 20;
        case 3:
            return 30;
        default:
            return 0;
    }
}

int main() {
    int a = classify(1);
    int b = classify(2);
    int c = classify(3);
    int d = classify(99);

    
    if (a == 10 && b == 20 && c == 30 && d == 0) {
        putchar(83);
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
