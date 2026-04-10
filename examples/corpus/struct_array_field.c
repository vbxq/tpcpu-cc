#include "stdio.h"

struct Vec3 { int v[3]; };

int sum_vec(struct Vec3 vec) {
    return vec.v[0] + vec.v[1] + vec.v[2];
}

int main() {
    struct Vec3 a;
    a.v[0] = 20;
    a.v[1] = 25;
    a.v[2] = 20;

    
    int sum = sum_vec(a);  

    
    struct Vec3 b = a;
    b.v[0] = 0;
    int sum_a = sum_vec(a);  
    int sum_b = sum_vec(b);  

    if (sum == 65 && sum_a == 65 && sum_b == 45) {
        putchar(65);  
    }
    putchar(10);
    return 0;
}
