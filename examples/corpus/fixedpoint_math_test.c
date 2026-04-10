#include <math.h>

extern int putchar(int c);

#define FP_ONE 32768

int main(void) {
    
    int s0 = tpcpu_sin(0);
    if (s0 != 0) { putchar('1'); return 1; }

    
    int c0 = tpcpu_cos(0);
    int diff = c0 - FP_ONE;
    if (diff < 0) diff = -diff;
    if (diff > 3000) { putchar('2'); return 1; }

    
    if (tpcpu_abs_f(-FP_ONE) != FP_ONE) { putchar('3'); return 1; }

    
    if (tpcpu_abs_f(0) != 0) { putchar('4'); return 1; }

    
    int sq = tpcpu_sqrt(4 * FP_ONE);
    int sq_diff = sq - (2 * FP_ONE);
    if (sq_diff < 0) sq_diff = -sq_diff;
    if (sq_diff > 2000) { putchar('5'); return 1; }

    
    int sq1 = tpcpu_sqrt(FP_ONE);
    int sq1_diff = sq1 - FP_ONE;
    if (sq1_diff < 0) sq1_diff = -sq1_diff;
    if (sq1_diff > 2000) { putchar('6'); return 1; }

    putchar('O');
    putchar('K');
    putchar('\n');
    return 0;
}
