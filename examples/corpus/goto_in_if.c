#include "stdio.h"

int main(void) {
    int v = 1;
    if (v) goto yes;
    printf("no\n");
    goto done;
yes:
    printf("yes\n");
done:
    return 0;
}
