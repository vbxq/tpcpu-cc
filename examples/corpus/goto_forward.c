#include "stdio.h"

int main(void) {
    int x = 0;
    goto done;
    x = 99;
done:
    printf("%d\n", x);
    return 0;
}
