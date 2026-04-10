/*
 * string.h, string and memory functions for TPCPU-CC.
 * Existing runtime functions (ASM-level): memcpy, memset, strlen, strcmp, memcmp
 */

#ifndef _TPCPU_STRING_H
#define _TPCPU_STRING_H

/* size_t */
typedef unsigned int size_t;

/* Existing runtime functions */
void *memcpy(void *dst, const void *src, unsigned n);
void *memset(void *s, int c, unsigned n);
unsigned strlen(const char *s);
int strcmp(const char *a, const char *b);
int memcmp(const void *a, const void *b, unsigned n);

/* New functions (libc/string.c) */
char *strdup(const char *s);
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

/* Span and search functions (libc/string.c) */
unsigned strspn(const char *s, const char *accept);
unsigned strcspn(const char *s, const char *reject);
char *strpbrk(const char *s, const char *accept);

/* Error string (stub on TPCPU) */
char *strerror(int errnum);

/* Locale-aware comparison (falls back to strcmp on TPCPU) */
int strcoll(const char *s1, const char *s2);

#endif /* _TPCPU_STRING_H */
