#include "multifile_shared.h"

int main(void) {
    int i;
    selection_sort();
    for (i = 0; i < n_data; i = i + 1) {
        putchar('0' + data[i]);
    }
    putchar('\n');
    return 0;
}
