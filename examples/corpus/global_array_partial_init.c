#include "stdio.h"

int arr[5] = {10, 20, 30};

int main(void) {
    int i;
    int sum = 0;
    for (i = 0; i < 5; i++) {
        sum = sum + arr[i];
    }
    putchar(sum);   
    putchar('\n');
    return 0;
}
