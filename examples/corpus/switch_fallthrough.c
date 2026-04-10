#include "stdio.h"

int group(int x) {
    int result = 0;
    switch (x) {
        case 1:
        case 2:
            result = 10;
            break;
        case 3:
            result = 30;
            break;
        default:
            result = 0;
            break;
    }
    return result;
}

int nested(int x, int y) {
    switch (x) {
        case 1:
            switch (y) {
                case 10:
                    return 110;
                default:
                    return 100;
            }
        case 2:
            return 200;
        default:
            return 0;
    }
}

int main() {
    int a = group(1);
    int b = group(2);
    int c = group(3);
    int d = group(99);

    int n1 = nested(1, 10);
    int n2 = nested(1, 99);
    int n3 = nested(2, 0);
    int n4 = nested(99, 0);

    

    if (a == 10 && b == 10 && c == 30 && d == 0 &&
        n1 == 110 && n2 == 100 && n3 == 200 && n4 == 0) {
        putchar(78);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
