#include "stdio.h"
#include "stdlib.h"
#include "string.h"

char *strcpy(char *dst, const char *src);
char *strncpy(char *dst, const char *src, unsigned n);
char *strcat(char *dst, const char *src);
char *strncat(char *dst, const char *src, unsigned n);
char *strchr(const char *s, int c);
char *strrchr(const char *s, int c);
char *strstr(const char *haystack, const char *needle);
int strncmp(const char *a, const char *b, unsigned n);
unsigned strnlen(const char *s, unsigned maxlen);
void *memmove(void *dst, const void *src, unsigned n);
void *memchr(const void *s, int c, unsigned n);

void check(int cond) {
    if (!cond) abort();
}

void fill_char(char *p, char c, int n) {
    int i = 0;
    while (i < n) {
        p[i] = c;
        i = i + 1;
    }
}

int main() {
    char buf_arr[64];
    char buf2_arr[64];
    char *buf = buf_arr;
    char *buf2 = buf2_arr;

    
    char *r = strcpy(buf, "hello");
    check(r == buf);
    check(strcmp(buf, "hello") == 0);
    check(buf[5] == 0);

    
    strcpy(buf, "");
    check(buf[0] == 0);

    
    
    fill_char(buf, 'X', 10);
    strncpy(buf, "ab", 5);
    check(buf[0] == 'a');
    check(buf[1] == 'b');
    check(buf[2] == 0);
    check(buf[3] == 0);
    check(buf[4] == 0);

    
    fill_char(buf, 'X', 10);
    strncpy(buf, "abcdef", 3);
    check(buf[0] == 'a');
    check(buf[1] == 'b');
    check(buf[2] == 'c');
    check(buf[3] == 'X');

    
    strcpy(buf, "foo");
    strcat(buf, "bar");
    check(strcmp(buf, "foobar") == 0);
    check(strlen(buf) == 6);

    
    strcpy(buf, "abc");
    strcat(buf, "");
    check(strcmp(buf, "abc") == 0);

    
    buf[0] = 0;
    strcat(buf, "xyz");
    check(strcmp(buf, "xyz") == 0);

    
    strcpy(buf, "aa");
    strncat(buf, "bbbb", 2);
    check(strcmp(buf, "aabb") == 0);
    check(buf[4] == 0);

    
    strcpy(buf, "x");
    strncat(buf, "hi", 10);
    check(strcmp(buf, "xhi") == 0);

    
    strcpy(buf, "abcabc");
    check(strchr(buf, 'a') == buf);
    check(strchr(buf, 'c') == buf + 2);
    check(strchr(buf, 'z') == (char *)0);
    
    check(strchr(buf, 0) == buf + 6);

    
    strcpy(buf, "abcabc");
    check(strrchr(buf, 'a') == buf + 3);
    check(strrchr(buf, 'c') == buf + 5);
    check(strrchr(buf, 'z') == (char *)0);
    
    check(strrchr(buf, 0) == buf + 6);

    
    check(strchr(buf, 'b') == buf + 1);
    check(strrchr(buf, 'b') == buf + 4);

    
    strcpy(buf, "hello world");
    check(strstr(buf, "hello") == buf);
    check(strstr(buf, "world") == buf + 6);
    check(strstr(buf, "lo w") == buf + 3);
    check(strstr(buf, "xyz") == (char *)0);
    check(strstr(buf, "") == buf);

    
    check(strstr("ab", "abcd") == (char *)0);

    
    check(strstr(buf, "orld") == buf + 7);

    
    check(strncmp("abc", "abd", 2) == 0);
    check(strncmp("abc", "abd", 3) != 0);
    check(strncmp("abc", "abc", 10) == 0);
    check(strncmp("", "", 5) == 0);
    check(strncmp("a", "", 1) > 0);
    check(strncmp("", "a", 1) < 0);
    check(strncmp("abc", "abc", 0) == 0);

    
    strcpy(buf, "abcde");
    check(strnlen(buf, 10) == 5);
    check(strnlen(buf, 3) == 3);
    check(strnlen(buf, 0) == 0);
    check(strnlen("", 5) == 0);

    
    
    strcpy(buf, "12345");
    memmove((void *)buf2, (void *)buf, 6);
    check(strcmp(buf2, "12345") == 0);

    
    strcpy(buf, "abcdef");
    memmove((void *)buf, (void *)(buf + 2), 4);
    check(buf[0] == 'c');
    check(buf[1] == 'd');
    check(buf[2] == 'e');
    check(buf[3] == 'f');

    
    strcpy(buf, "abcdef");
    memmove((void *)(buf + 2), (void *)buf, 4);
    check(buf[2] == 'a');
    check(buf[3] == 'b');
    check(buf[4] == 'c');
    check(buf[5] == 'd');

    
    strcpy(buf, "hello");
    check(memchr((void *)buf, 'h', 5) == (void *)buf);
    check(memchr((void *)buf, 'o', 5) == (void *)(buf + 4));
    check(memchr((void *)buf, 'z', 5) == (void *)0);
    check(memchr((void *)buf, 'l', 5) == (void *)(buf + 2));
    
    check(memchr((void *)buf, 'h', 0) == (void *)0);

    putchar('S');
    putchar(10);
    return 0;
}
