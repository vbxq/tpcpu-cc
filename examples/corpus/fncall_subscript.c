#include "stdio.h"

int idx(int x) { return x; }

int main(void) {
    int a[] = {65, 66, 67};
    int ok = 0;

    
    int v1 = a[idx(0)];
    if (v1 == 65) { ok = ok + 1; }

    
    int v2 = 0;
    v2 = a[idx(1)];
    if (v2 == 66) { ok = ok + 1; }

    
    int indices[] = {2, 0, 1};
    int v3 = a[indices[idx(0)]]; 
    if (v3 == 67) { ok = ok + 1; }

    if (ok == 3) {
        putchar(82); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
