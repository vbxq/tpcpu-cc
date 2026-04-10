#include <string.h>

extern int putchar(int c);

void print_ok(void) {
    putchar('O');
    putchar('K');
    putchar('\n');
}

int main(void) {
    char buf[16];

    
    char src[8];
    src[0] = 'A'; src[1] = 'B'; src[2] = 'C'; src[3] = 'D';
    src[4] = 'E'; src[5] = 0;
    memmove(buf, src, 6);
    if (buf[0] != 'A' || buf[4] != 'E') { putchar('1'); return 1; }

    
    buf[0] = '1'; buf[1] = '2'; buf[2] = '3'; buf[3] = '4'; buf[4] = '5';
    memmove(buf + 2, buf, 5);
    
    if (buf[0] != '1') { putchar('2'); return 1; }
    if (buf[2] != '1') { putchar('3'); return 1; }
    if (buf[3] != '2') { putchar('4'); return 1; }
    if (buf[4] != '3') { putchar('5'); return 1; }

    
    buf[0] = 'X'; buf[1] = 'Y'; buf[2] = 'A'; buf[3] = 'B'; buf[4] = 'C';
    memmove(buf, buf + 2, 3);
    
    if (buf[0] != 'A') { putchar('6'); return 1; }
    if (buf[1] != 'B') { putchar('7'); return 1; }
    if (buf[2] != 'C') { putchar('8'); return 1; }

    
    memmove(buf, buf, 5);
    if (buf[0] != 'A') { putchar('9'); return 1; }

    
    memmove(buf, buf + 3, 0);
    if (buf[0] != 'A') { putchar('a'); return 1; }

    print_ok();
    return 0;
}
