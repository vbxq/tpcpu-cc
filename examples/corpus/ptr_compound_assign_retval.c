#include "stdio.h"

int main() {
    int arr[4];
    arr[0] = 10;
    arr[1] = 20;
    arr[2] = 30;
    arr[3] = 40;

    int *p = arr;
    int *q = (p += 2);   
    *q += 5;             

    int result = *p + 40; 
    putchar(result);
    putchar(10);
    return 0;
}
