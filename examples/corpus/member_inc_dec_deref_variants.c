#include "stdio.h"

struct Node { int val; int pad; };

int main() {
    struct Node s;
    s.val = 5;
    s.pad = 0;
    struct Node *p = &s;

    int a = (*p).val++;  
    int b = (*p).val--;  
    int c = ++(*p).val;  
    int d = --(*p).val;  

    int sum = a + b + c + d;   
    putchar(sum + 54);          
    putchar(10);
    return 0;
}
