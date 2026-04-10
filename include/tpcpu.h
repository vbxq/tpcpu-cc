/*
 * tpcpu.h, canonical libc header for TPCPU-CC programs.
 * Declares all runtime functions available via --runtime minimal.
 * Include this instead of writing manual extern declarations.
 * For extended libc functions, include the specific headers:
 *   <stddef.h>  -- size_t, ptrdiff_t, NULL, offsetof
 *   <limits.h>  -- INT_MIN, INT_MAX, UINT_MAX, etc.
 *   <stdarg.h>  -- va_list, va_start, va_arg, va_end
 *   <ctype.h>   -- isspace, isdigit, toupper, etc. (needs libc/ctype.c)
 *   <string.h>  -- strcpy, strstr, memmove, etc. (needs libc/string.c)
 *   <stdlib.h>  -- atoi, realloc, rand, etc. (needs libc/stdlib.c)
 *   <stdio.h>   -- printf, puts, fopen, etc. (needs libc/printf.c + libc/stdio.c)
 */

#ifndef TPCPU_H
#define TPCPU_H

/* I/O */
int putchar(int c);
int getchar(void);

/* String operations */
unsigned strlen(const char *s);
int strcmp(const char *a, const char *b);
int memcmp(const void *a, const void *b, unsigned n);

/* Memory operations */
void *memcpy(void *dst, const void *src, unsigned n);
void *memset(void *s, int c, unsigned n);

/* Dynamic allocation */
void *malloc(unsigned size);
void free(void *ptr);

/* Control flow */
void abort(void);

/* Inline assembly -- emits TPCPU instruction(s) verbatim.
 * Usage: __tpcpu_asm("1 syscall");  // voluntary context switch
 * The string is emitted as raw TPCPU assembly at the call site. */
void __tpcpu_asm(const char *code);

#endif /* TPCPU_H */
