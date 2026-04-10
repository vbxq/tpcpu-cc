/*
 * stdlib.h, general utilities for TPCPU-CC.
 * Existing runtime: malloc, free (ASM-level).
 */

#ifndef _TPCPU_STDLIB_H
#define _TPCPU_STDLIB_H

typedef unsigned int size_t;

#define NULL ((void *)0)
#define RAND_MAX 32767
#define EXIT_SUCCESS 0
#define EXIT_FAILURE 1

/* Existing runtime */
void *malloc(unsigned size);
void free(void *ptr);

/* New functions (libc/stdlib.c) */
void *realloc(void *ptr, unsigned new_size);
void *calloc(unsigned count, unsigned size);
int atoi(const char *s);
int atol(const char *s);
int strtol(const char *s, char **endptr, int base);
int abs(int x);
void exit(int code);
void abort(void);
int rand(void);
void srand(unsigned seed);
char *itoa(int value, char *buf, int base);
char *utoa(unsigned value, char *buf, int base);
char *getenv(const char *name);

/* Fixed-point conversion (libc/atof.c) */
int atof(const char *s);
char *ftoa(int value, char *buf, int decimal_places);

/* IEEE 754 float string conversion (libc/strtof.c) */
float strtof(const char *s, char **endptr);
float strtod(const char *s, char **endptr);

/* Additional functions (libc/stdlib.c) */
int   system(const char *cmd);
void *bsearch(const void *key, const void *base, unsigned nmemb,
              unsigned size, int (*cmp)(const void *, const void *));
void  qsort(void *base, unsigned nmemb, unsigned size,
            int (*cmp)(const void *, const void *));

#endif /* _TPCPU_STDLIB_H */
