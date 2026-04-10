#include "stdio.h"
#include "string.h"

int main() {
    int arr1[2];
    int arr2[2];

    
    arr1[0] = 99;
    arr2[0] = 77;
    int z = memcmp(arr1, arr2, 0);
    if (z != 0) {
        putchar(88); 
        return 1;
    }

    
    arr1[0] = 65;
    arr1[1] = 66;
    arr2[0] = 65;
    arr2[1] = 66;
    int eq = memcmp(arr1, arr2, 8);
    if (eq != 0) {
        putchar(89); 
        return 1;
    }

    
    arr2[1] = 67;
    int diff = memcmp(arr1, arr2, 8);
    if (diff == 0) {
        putchar(90); 
        return 1;
    }

    putchar(69); 
    putchar(10);
    return 0;
}
