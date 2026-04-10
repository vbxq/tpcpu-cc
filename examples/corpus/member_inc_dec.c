#include "stdio.h"

struct Box { int val; int pad; };

int main() {
    struct Box s;
    s.val = 10;
    s.pad = 0;

    struct Box *p = &s;

    int a = p->val++;   
    int b = ++p->val;   
    int c = p->val--;   
    int d = --p->val;   
    int e = (*p).val++; 

    int sum = a + b + c + d + e;  
    int result = sum + 23;        
    putchar(result);
    putchar(10);
    return 0;
}
