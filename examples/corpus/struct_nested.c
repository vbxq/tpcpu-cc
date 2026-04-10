#include "stdio.h"

struct Inner { int a; int b; };
struct Outer { struct Inner x; int y; };

struct Outer make_outer(int a, int b, int y) {
    struct Outer o;
    o.x.a = a;
    o.x.b = b;
    o.y = y;
    return o;
}

int sum_outer(struct Outer o) {
    return o.x.a + o.x.b + o.y;
}

int main() {
    
    struct Outer o1 = {{10, 20}, 35};

    
    int sum1 = o1.x.a + o1.x.b + o1.y;  

    
    struct Outer o2 = make_outer(5, 25, 35);
    int sum2 = sum_outer(o2);  

    if (sum1 == 65 && sum2 == 65) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
