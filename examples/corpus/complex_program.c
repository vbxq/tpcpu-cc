#include "stdio.h"

struct Vec2 { int x; int y; };

int dot(struct Vec2 *a, struct Vec2 *b) {
    return a->x * b->x + a->y * b->y;
}

int array_sum(int *arr, int count) {
    int total = 0;
    int i = 0;
    while (i < count) {
        total += *(arr + i);
        i++;
    }
    return total;
}

int clamp(int val, int lo, int hi) {
    return (val < lo) ? lo : ((val > hi) ? hi : val);
}

int main() {
    
    struct Vec2 v1;
    v1.x = 3;
    v1.y = 4;
    struct Vec2 v2;
    v2.x = 5;
    v2.y = 6;
    int d = dot(&v1, &v2); 

    
    int data[4];
    data[0] = 10;
    data[1] = 20;
    data[2] = 5;
    data[3] = 15;
    int s = array_sum(data, 4); 

    
    int result = d + clamp(s, 0, 48); 

    
    int check = 0;
    do {
        result--;
        check++;
    } while (check < 0);
    
    result++; 

    putchar(result);
    putchar(10);
    return 0;
}
