#include "stdio.h"

struct Box {
    int value;
};

static void f(struct Box *box, float ver, unsigned int sz) {
    printf("%d %d %u\n", box->value, (int)ver, sz);
    box->value += 1;
}

int main(void) {
    struct Box box = {2};
    f(&box, 504.0f, 68);
    printf("%d\n", box.value);
    return 0;
}
