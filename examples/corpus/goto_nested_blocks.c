#include "stdio.h"

int main(void) {
    int i;
    for (i = 0; i < 10; i++) {
        if (i == 3) goto found;
    }
    printf("not found\n");
    goto end;
found:
    printf("found\n");
end:
    return 0;
}
