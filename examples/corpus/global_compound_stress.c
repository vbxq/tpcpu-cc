#include "stdio.h"

int x = 3;
int y = 7;
int z = 100;

int tab[5] = {10, 20, 30, 40, 50};

struct entry {
    int key;
    int val;
};

struct entry table[4] = {
    {1, 100},
    {2, 200},
    {3, 300},
    {4, 400}
};

static int counter = 0;

int check(int expected, int got) {
    counter = counter + 1;
    if (expected == got) {
        return 1;
    }
    return 0;
}

int main(void) {
    int ok = 1;

    
    ok = ok & check(110, x + y + z);

    
    ok = ok & check(33, x + tab[0] + tab[1]);

    
    ok = ok & check(100, tab[0] + tab[1] + tab[2] + tab[3]);

    
    ok = ok & check(103, table[0].val + x);

    
    ok = ok & check(300, table[0].val + table[1].val);

    
    ok = ok & check(113, table[0].val + tab[0] + x);

    
    ok = ok & check(21, x + y + tab[0] + table[0].key);

    
    ok = ok & check(200, table[tab[0] / 10].val);

    
    ok = ok & check(400, table[x].val);

    
    ok = ok & check(9, counter);

    if (ok) {
        putchar(83);
    } else {
        putchar(88);
    }
    putchar(10);
    return 0;
}
