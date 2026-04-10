#include "stdio.h"
#include "stdlib.h"
#include "string.h"

struct node {
    struct node *next;
    int value;
};

int main(void) {
    
    struct node **buckets;
    buckets = (struct node **)malloc(16);
    if (buckets == 0) { putchar(79); putchar(10); return 1; }
    memset(buckets, 0, 16);

    
    struct node *a;
    a = (struct node *)malloc(8);
    if (a == 0) { putchar(79); putchar(10); return 1; }
    a->value = 111;
    a->next = buckets[1];  
    buckets[1] = a;

    
    if (a->value == 111) {
        putchar(49); 
    } else {
        putchar(88); 
    }

    
    struct node *p;
    p = buckets[1];
    if (p != 0 && p->value == 111) {
        putchar(50); 
    } else {
        putchar(88); 
    }

    
    struct node *b;
    b = (struct node *)malloc(8);
    if (b == 0) { putchar(79); putchar(10); return 1; }
    b->value = 222;
    b->next = buckets[1];  
    buckets[1] = b;

    
    if (b->value == 222) {
        putchar(51); 
    } else {
        putchar(88); 
    }

    
    if (b->next != 0 && b->next->value == 111) {
        putchar(52); 
    } else {
        putchar(88); 
    }

    
    p = buckets[1];
    if (p != 0) {
        
        if (p->value == 222) {
            putchar(53); 
        } else {
            putchar(88);
        }
        p = p->next;
        if (p != 0 && p->value == 111) {
            putchar(54); 
        } else {
            putchar(88);
        }
    } else {
        putchar(88);
        putchar(88);
    }

    putchar(10);
    return 0;
}
