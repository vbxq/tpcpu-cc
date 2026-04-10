#include "stdio.h"

int count_digits(char *s) {
    int ch;
    int count;
    count = 0;
    ch = (int)*s;
    while (ch >= 48 && ch <= 57) {
        count = count + 1;
        s = s + 1;
        ch = (int)*s;
    }
    return count;
}

int main(void) {
    int ok;
    ok = 1;
    if (count_digits("42x") != 2) { ok = 0; }
    if (count_digits("7") != 1) { ok = 0; }
    if (count_digits("abc") != 0) { ok = 0; }
    if (count_digits("123456") != 6) { ok = 0; }
    if (ok == 1) {
        putchar(87); 
    } else {
        putchar(70); 
    }
    putchar(10);
    return 0;
}
