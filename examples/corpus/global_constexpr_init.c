#include "stdio.h"

int g_add  = 10 + 3;          
int g_sub  = 20 - 7;          
int g_mul  = 3 * 7;           
int g_div  = 42 / 6;          
int g_mod  = 17 % 10;         
int g_lt   = 1 < 2;           
int g_gt   = 5 > 3;           
int g_eq   = 7 == 7;          
int g_ne   = 7 != 8;          
int g_and  = 3 && 5;          
int g_or   = 0 || 5;          
int g_bor  = 5 | 2;           
int g_band = 7 & 3;           
int g_xor  = 5 ^ 3;           
int g_shl  = 1 << 3;          
int g_shr  = 16 >> 2;         
int g_par  = (2 + 3) * 4;     
int g_szof = sizeof(int);     
int g_combo = (1 + 2) * 3 - 1;

int main() {
    int ok = 1;

    if (g_add != 13) { ok = 0; }
    if (g_sub != 13) { ok = 0; }
    if (g_mul != 21) { ok = 0; }
    if (g_div != 7)  { ok = 0; }
    if (g_mod != 7)  { ok = 0; }
    if (g_lt  != 1)  { ok = 0; }
    if (g_gt  != 1)  { ok = 0; }
    if (g_eq  != 1)  { ok = 0; }
    if (g_ne  != 1)  { ok = 0; }
    if (g_and != 1)  { ok = 0; }
    if (g_or  != 1)  { ok = 0; }
    if (g_bor != 7)  { ok = 0; }
    if (g_band != 3) { ok = 0; }
    if (g_xor != 6)  { ok = 0; }
    if (g_shl != 8)  { ok = 0; }
    if (g_shr != 4)  { ok = 0; }
    if (g_par != 20) { ok = 0; }
    if (g_szof != 4) { ok = 0; }
    if (g_combo != 8){ ok = 0; }

    if (ok) {
        putchar(67);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
