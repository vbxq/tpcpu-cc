#include "stdio.h"

int main() {
    int ok = 1;
    int arr[5] = {10, 20, 30, 40, 50};

    
    int sum = arr[0] + arr[1] + arr[2];
    if (sum != 60) { ok = 0; }

    
    int doubled = arr[3] * 2;
    if (doubled != 80) { ok = 0; }

    
    int diff = arr[4] - arr[0];
    if (diff != 40) { ok = 0; }

    
    int complex = (arr[1] + arr[2]) * 2;
    if (complex != 100) { ok = 0; }

    if (ok) {
        putchar(86);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
