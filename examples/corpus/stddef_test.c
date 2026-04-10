#include "stdio.h"
#include "stdlib.h"

typedef unsigned int size_t;
typedef int ptrdiff_t;
#define NULL ((void *)0)

struct Point {
    int x;
    int y;
    int z;
};

void check(int cond) {
    if (!cond) abort();
}

int main() {
    
    size_t s = 42;
    check(s == 42);

    
    int *p = NULL;
    check(p == (int *)0);

    
    int arr[4] = {10, 20, 30, 40};
    int *a = arr;
    int *b = a + 3;
    ptrdiff_t diff = b - a;
    check(diff == 3);

    
    
    struct Point pt;
    pt.x = 10;
    pt.y = 20;
    pt.z = 30;
    char *base = (char *)&pt;
    
    int *py = (int *)(base + 4);
    check(*py == 20);
    
    int *pz = (int *)(base + 8);
    check(*pz == 30);

    putchar('D');
    putchar(10);
    return 0;
}
