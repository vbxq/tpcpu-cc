#include "stdio.h"
#include "stdlib.h"
#include "string.h"

int main(void) {
    int i;
    int ok = 1;

    
    int *ptrs[20];

    i = 0;
    while (i < 20) {
        ptrs[i] = (int *)malloc(32);
        if (ptrs[i] == 0) {
            putchar(79); 
            putchar(10);
            return 1;
        }
        
        ptrs[i][0] = i * 100;
        ptrs[i][1] = i * 100 + 1;
        ptrs[i][2] = i * 100 + 2;
        ptrs[i][3] = i * 100 + 3;
        i = i + 1;
    }

    
    i = 0;
    while (i < 20) {
        if (ptrs[i][0] != i * 100) { ok = 0; }
        if (ptrs[i][1] != i * 100 + 1) { ok = 0; }
        if (ptrs[i][2] != i * 100 + 2) { ok = 0; }
        if (ptrs[i][3] != i * 100 + 3) { ok = 0; }
        i = i + 1;
    }

    if (ok) {
        putchar(83); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
