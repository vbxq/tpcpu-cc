#include "stdio.h"

union U { int a; char b; };

int main() {
    int ok = 1;

    union U arr[4];
    arr[0].a = 10;
    arr[1].a = 20;
    arr[2].a = 30;
    arr[3].a = 40;

    if (arr[0].a != 10) ok = 0;
    if (arr[2].a != 30) ok = 0;
    if (arr[3].a != 40) ok = 0;

    
    arr[1].a = 99;
    if (arr[0].a != 10) ok = 0;
    if (arr[2].a != 30) ok = 0;

    if (ok) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
