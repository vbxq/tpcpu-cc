#include "stdio.h"
#include "stdlib.h"

int isspace(int c);
int isdigit(int c);
int isalpha(int c);
int isalnum(int c);
int isupper(int c);
int islower(int c);
int toupper(int c);
int tolower(int c);
int isprint(int c);
int iscntrl(int c);
int isxdigit(int c);
int ispunct(int c);

void check(int cond) {
    if (!cond) abort();
}

int main() {
    
    check(isspace(' '));
    check(isspace('\t'));
    check(isspace('\n'));
    check(isspace('\r'));
    check(!isspace('a'));
    check(!isspace('0'));
    check(!isspace(-1));

    
    check(isdigit('0'));
    check(isdigit('9'));
    check(isdigit('5'));
    check(!isdigit('/'));
    check(!isdigit(':'));
    check(!isdigit('a'));
    check(!isdigit(-1));

    
    check(isalpha('a'));
    check(isalpha('z'));
    check(isalpha('A'));
    check(isalpha('Z'));
    check(isalpha('m'));
    check(!isalpha('0'));
    check(!isalpha(' '));
    check(!isalpha(-1));

    
    check(isalnum('a'));
    check(isalnum('Z'));
    check(isalnum('0'));
    check(isalnum('9'));
    check(!isalnum(' '));
    check(!isalnum('!'));
    check(!isalnum(-1));

    
    check(isupper('A'));
    check(isupper('Z'));
    check(!isupper('a'));
    check(!isupper('0'));
    check(!isupper(-1));

    
    check(islower('a'));
    check(islower('z'));
    check(!islower('A'));
    check(!islower('0'));
    check(!islower(-1));

    
    check(toupper('a') == 'A');
    check(toupper('z') == 'Z');
    check(toupper('A') == 'A');
    check(toupper('5') == '5');
    check(toupper(-1) == -1);

    
    check(tolower('A') == 'a');
    check(tolower('Z') == 'z');
    check(tolower('a') == 'a');
    check(tolower('5') == '5');
    check(tolower(-1) == -1);

    
    check(isprint(' '));
    check(isprint('~'));
    check(isprint('A'));
    check(isprint('0'));
    check(!isprint(0));
    check(!isprint(31));
    check(!isprint(127));
    check(!isprint(-1));

    
    check(iscntrl(0));
    check(iscntrl(31));
    check(iscntrl(127));
    check(!iscntrl(' '));
    check(!iscntrl('A'));
    check(!iscntrl(-1));

    
    check(isxdigit('0'));
    check(isxdigit('9'));
    check(isxdigit('a'));
    check(isxdigit('f'));
    check(isxdigit('A'));
    check(isxdigit('F'));
    check(!isxdigit('g'));
    check(!isxdigit('G'));
    check(!isxdigit(-1));

    
    check(ispunct('!'));
    check(ispunct('.'));
    check(ispunct('@'));
    check(!ispunct('A'));
    check(!ispunct('0'));
    check(!ispunct(' '));
    check(!ispunct(-1));

    putchar('Y');
    putchar(10);
    return 0;
}
