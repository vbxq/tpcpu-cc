#include "stdio.h"

struct Pair { int a; int b; };

int sum_via_ptr(int *arr, int n) {
    int total = 0;
    int i = 0;
    while (i < n) {
        total += *(arr + i);
        i++;
    }
    return total;
}

int main() {
    int data[3];
    data[0] = 10;
    data[1] = 20;
    data[2] = 30;

    int s = sum_via_ptr(data, 3); 

    struct Pair p;
    p.a = 3;
    p.b = 3;
    struct Pair *pp = &p;
    int field_sum = pp->a + pp->b; 

    int c = s + field_sum; 
    putchar(c);
    putchar(10);
    return 0;
}
