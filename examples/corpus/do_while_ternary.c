#include "stdio.h"

int abs_val(int x) {
    return (x < 0) ? -x : x;
}

int main() {
    int sum = 0;
    int i = 1;
    do {
        sum += abs_val(i - 5);
        i++;
    } while (i <= 9);
    

    int c = sum + 48; 
    putchar(c);
    putchar(10);
    return 0;
}
