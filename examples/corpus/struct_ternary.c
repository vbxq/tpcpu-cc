#include "stdio.h"

struct Point { int x; int y; };

int main() {
    struct Point a = {30, 35};
    struct Point b = {40, 25};

    
    struct Point c = 1 ? a : b;
    int sum1 = c.x + c.y;  

    
    struct Point d = 0 ? a : b;
    int sum2 = d.x + d.y;  

    
    if (sum1 == 65 && sum2 == 65) {
        putchar(65);   
    }
    putchar(10);
    return 0;
}
