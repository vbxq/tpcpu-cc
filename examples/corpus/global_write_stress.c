#include "stdio.h"

int vals[8] = {10, 20, 30, 40, 50, 60, 70, 80};
int idx = 2;

struct entry {
    int key;
    int val;
};

struct entry table[4] = {
    {0, 100},
    {1, 200},
    {2, 300},
    {3, 400}
};

int counter = 0;

int main(void) {
    int ok = 1;

    
    vals[idx] = 99;
    if (vals[2] != 99) {
        ok = 0;
    }

    
    vals[idx + 1] = 77;
    if (vals[3] != 77) {
        ok = 0;
    }

    
    table[idx].val = 555;
    if (table[2].val != 555) {
        ok = 0;
    }

    
    table[idx + 1].key = 42;
    if (table[3].key != 42) {
        ok = 0;
    }

    
    {
        int tmp = vals[0];
        vals[0] = vals[1];
        vals[1] = tmp;
    }
    if (vals[0] != 20) {
        ok = 0;
    }
    if (vals[1] != 10) {
        ok = 0;
    }

    
    {
        int i;
        for (i = 0; i < 5; i++) {
            counter = counter + vals[i];
        }
    }
    
    if (counter != 256) {
        ok = 0;
    }

    
    table[0].val = table[0].val + table[1].val;
    if (table[0].val != 300) {
        ok = 0;
    }

    if (ok) {
        putchar(87);
    } else {
        putchar(88);
    }
    putchar(10);
    return 0;
}
