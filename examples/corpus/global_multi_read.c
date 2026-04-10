#include "stdio.h"

int a = 10;
int b = 20;
int c = 30;
int d = 11;

int arr[4] = {1, 2, 3, 4};

struct pair {
    int x;
    int y;
};

struct pair pairs[3] = {{5, 6}, {7, 8}, {9, 10}};

int main(void) {
    int result;
    int ok = 1;

    
    result = a + b + c;
    if (result != 60) {
        ok = 0;
    }

    
    result = a + b + c + d;
    if (result != 71) {
        ok = 0;
    }

    
    result = a + arr[0] + arr[1];
    if (result != 13) {
        ok = 0;
    }

    
    result = pairs[0].x + pairs[1].x + a;
    if (result != 22) {
        ok = 0;
    }

    
    result = c - b + d;
    if (result != 21) {
        ok = 0;
    }

    
    result = arr[0] + arr[1] + arr[2] + arr[3];
    if (result != 10) {
        ok = 0;
    }

    if (ok) {
        putchar(71);
    } else {
        putchar(88);
    }
    putchar(10);
    return 0;
}
