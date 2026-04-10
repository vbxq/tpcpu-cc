#include "stdio.h"

int main(void) {
    int i = 0;
loop:
    if (i >= 5) goto end;
    i++;
    goto loop;
end:
    printf("%d\n", i);
    return 0;
}
