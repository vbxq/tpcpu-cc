#include "stdio.h"
#include "stdlib.h"
#include "string.h"

void *realloc(void *ptr, unsigned new_size);
void *calloc(unsigned count, unsigned size);
int atoi(const char *s);
int strtol(const char *s, char **endptr, int base);
int abs(int x);
int rand(void);
void srand(unsigned seed);
char *itoa(int value, char *buf, int base);

void check(int cond) {
    if (!cond) abort();
}

int main() {
    

    
    int *p = (int *)realloc((void *)0, 16);
    check(p != (int *)0);
    *p = 42;
    check(*p == 42);

    
    int *p2 = (int *)realloc((void *)p, 32);
    check(p2 != (int *)0);
    check(*p2 == 42);

    
    *p2 = 99;
    int *p3 = (int *)realloc((void *)p2, 4);
    check(p3 != (int *)0);
    check(*p3 == 99);

    
    void *p4 = realloc((void *)p3, 0);
    check(p4 == (void *)0);

    
    int *c = (int *)calloc(4, 4);
    check(c != (int *)0);
    check(c[0] == 0);
    check(c[1] == 0);
    check(c[2] == 0);
    check(c[3] == 0);
    free((void *)c);

    
    check(atoi("42") == 42);
    check(atoi("-42") == -42);
    check(atoi("  -42abc") == -42);
    check(atoi("") == 0);
    check(atoi("0") == 0);
    check(atoi("+7") == 7);
    check(atoi("  \t 123") == 123);

    
    char *end;

    
    check(strtol("42", &end, 10) == 42);
    check(*end == 0);

    
    check(strtol("0xff", &end, 0) == 255);
    check(*end == 0);

    
    check(strtol("ff", &end, 16) == 255);
    check(*end == 0);

    
    check(strtol("010", &end, 0) == 8);
    check(*end == 0);

    
    check(strtol("-10", &end, 10) == -10);
    check(*end == 0);

    
    check(strtol("123abc", &end, 10) == 123);
    check(*end == 'a');

    
    check(abs(5) == 5);
    check(abs(-5) == 5);
    check(abs(0) == 0);

    
    srand(1);
    int r1 = rand();
    int r2 = rand();
    
    check(r1 != r2);

    
    srand(1);
    int r3 = rand();
    int r4 = rand();
    check(r1 == r3);
    check(r2 == r4);

    
    check(r1 >= 0 && r1 <= 32767);
    check(r2 >= 0 && r2 <= 32767);

    
    char ibuf[34];
    itoa(255, ibuf, 16);
    check(strcmp(ibuf, "ff") == 0);

    itoa(-1, ibuf, 10);
    check(strcmp(ibuf, "-1") == 0);

    itoa(0, ibuf, 10);
    check(strcmp(ibuf, "0") == 0);

    itoa(42, ibuf, 10);
    check(strcmp(ibuf, "42") == 0);

    itoa(7, ibuf, 2);
    check(strcmp(ibuf, "111") == 0);

    putchar('L');
    putchar(10);
    return 0;
}
