#include "multifile_shared.h"

int data[10] = {5, 3, 8, 1, 9, 2, 7, 4, 6, 0};
int n_data = 10;

void selection_sort(void) {
    int i;
    int j;
    int min_idx;
    int tmp;
    for (i = 0; i < n_data - 1; i = i + 1) {
        min_idx = i;
        for (j = i + 1; j < n_data; j = j + 1) {
            if (data[j] < data[min_idx])
                min_idx = j;
        }
        if (min_idx != i) {
            tmp = data[i];
            data[i] = data[min_idx];
            data[min_idx] = tmp;
        }
    }
}
