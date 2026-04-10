#include "stdio.h"

int main() {
    int arr[5];
    arr[0] = 10;
    arr[1] = 20;
    arr[2] = 30;
    arr[3] = 40;
    arr[4] = 50;

    int *p = arr;
    p += 3;          
    p -= 1;          
    int sum1 = *p;   

    char buf[5];
    buf[0] = 65;  
    buf[1] = 66;  
    buf[2] = 67;  
    buf[3] = 68;  
    buf[4] = 69;  

    char *q = buf;
    q += 2;                   
    int sum2 = *q - 65;       

    int result = sum1 + sum2 + 45;  
    putchar(result);
    putchar(10);
    return 0;
}
