#include "stdio.h"

static int counter = 42;
static int x;
static int arr[3] = {10, 20, 30};

int main(void) {
    x = 11;
    int a = counter;
    int b = arr[0];
    int c = arr[1];
    int d = x;
    int sum = a + b;
    sum = sum + c;
    sum = sum + d;
    putchar(sum);
    putchar('\n');
    return 0;
}
