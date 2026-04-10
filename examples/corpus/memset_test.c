#include "stdio.h"
#include "string.h"

int main() {
    int arr[4];

    arr[0] = 1;
    arr[1] = 2;
    arr[2] = 3;
    arr[3] = 4;

    memset(arr, 0, 16);

    if (arr[0] == 0 && arr[1] == 0 && arr[2] == 0 && arr[3] == 0) {
        putchar(90);
    } else {
        putchar(70);
    }
    putchar(10);
    return 0;
}
