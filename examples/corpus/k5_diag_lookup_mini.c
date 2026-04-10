#include "stdio.h"
#include "stdlib.h"
#include "string.h"

struct node {
    struct node *next;
    char *name;
    int val;
};

unsigned hash(char *s) {
    unsigned hashval = 0;
    while ((int)*s != 0) {
        hashval = (unsigned)*s + 31 * hashval;
        s++;
    }
    return hashval % 31;
}

int find_a(struct node **table, char *s) {
    unsigned h;
    h = hash(s);
    struct node *np;
    np = table[h];
    if (np != 0) {
        int cmp;
        cmp = strcmp(s, np->name);
        if (cmp == 0) {
            return np->val;
        }
    }
    return -1;
}

int find_b(struct node **table, char *s) {
    unsigned h;
    h = hash(s);
    struct node *np;
    np = table[h];
    while (np != 0) {
        if (strcmp(s, np->name) == 0) {
            return np->val;
        }
        np = np->next;
    }
    return -1;
}

int main(void) {
    struct node **table;
    table = (struct node **)malloc(124);
    if (table == 0) { putchar(79); putchar(10); return 1; }
    memset(table, 0, 124);

    
    struct node *a;
    a = (struct node *)malloc(12);
    unsigned len = strlen("alpha");
    char *name = (char *)malloc(len + 1);
    memcpy(name, "alpha", len + 1);
    a->name = name;
    a->val = 42;
    a->next = 0;
    unsigned ha = hash("alpha");
    table[ha] = a;

    
    int r1;
    r1 = find_a(table, "alpha");
    if (r1 == 42) {
        putchar(49); 
    } else {
        putchar(88);
    }

    
    int r2;
    r2 = find_b(table, "alpha");
    if (r2 == 42) {
        putchar(50); 
    } else {
        putchar(88);
    }

    
    struct node *b;
    b = (struct node *)malloc(12);
    unsigned len2 = strlen("beta");
    char *name2 = (char *)malloc(len2 + 1);
    memcpy(name2, "beta", len2 + 1);
    b->name = name2;
    b->val = 99;
    b->next = table[ha];
    table[ha] = b;

    
    int r3;
    r3 = find_a(table, "alpha");
    
    if (r3 == 42) {
        putchar(51); 
    } else if (r3 == -1) {
        putchar(45); 
    } else {
        putchar(88);
    }

    
    int r4;
    r4 = find_b(table, "alpha");
    if (r4 == 42) {
        putchar(52); 
    } else {
        putchar(88);
    }

    
    int r5;
    r5 = find_b(table, "beta");
    if (r5 == 99) {
        putchar(53); 
    } else {
        putchar(88);
    }

    putchar(10);
    return 0;
}
