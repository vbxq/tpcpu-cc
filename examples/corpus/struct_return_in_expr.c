#include "stdio.h"

struct Pair {
    int a;
    int b;
};

struct Pair make_pair(int a, int b) {
    struct Pair p;
    p.a = a;
    p.b = b;
    return p;
}

int main(void) {
    
    struct Pair p1 = make_pair(20, 15);
    struct Pair p2 = make_pair(10, 20);

    int sum = p1.a + p1.b + p2.a + p2.b;  

    
    int ok = 1;
    if (p1.a != 20) ok = 0;
    if (p1.b != 15) ok = 0;
    if (p2.a != 10) ok = 0;
    if (p2.b != 20) ok = 0;
    if (sum != 65) ok = 0;

    if (ok) {
        putchar(sum);   
    }
    putchar(10);
    return 0;
}
