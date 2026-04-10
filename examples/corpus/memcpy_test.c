#include "stdio.h"
#include "string.h"

int main() {
    int src_arr[4];
    int dst_arr[4];

    src_arr[0] = 77;
    src_arr[1] = 10;
    src_arr[2] = 0;
    src_arr[3] = 0;

    memcpy(dst_arr, src_arr, 8);

    putchar(dst_arr[0]);
    putchar(dst_arr[1]);
    return 0;
}
