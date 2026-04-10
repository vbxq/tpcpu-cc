#include "stdio.h"

int data[5] = {10, 20, 15, 5, 30};

int main(void) {
    int i;
    int sum = 0;
    for (i = 0; i < 5; i++) {
        sum = sum + data[i];
    }
    putchar(sum);   
    putchar('\n');
    return 0;
}
