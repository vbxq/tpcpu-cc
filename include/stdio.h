/*
 * stdio.h, standard I/O for TPCPU-CC.
 *
 * Provides:
 *   - printf family (printf, sprintf, snprintf, fprintf + v-variants)
 *   - Character I/O (putc, fputc, getc, fgetc, puts, fputs, fgets)
 *   - FILE* abstraction with static pool
 *   - fopen/fclose/fread/fwrite/fseek/ftell/rewind/feof/ferror
 * On standalone: fopen always returns NULL (no filesystem).
 * On Phobos: full file I/O via syscalls 0x104-0x108.
 * printf family implemented in libc/printf.c.
 * FILE layer implemented in libc/stdio.c.
 */

#ifndef _TPCPU_STDIO_H
#define _TPCPU_STDIO_H

#include <stdarg.h>

typedef unsigned int size_t;

#define EOF     (-1)
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#define FOPEN_MAX 8
#define BUFSIZ   1024
#define _IONBF   0
#define _IOLBF   1
#define _IOFBF   2
#define L_tmpnam 20
#define FILENAME_MAX 256
#define TMP_MAX  25

/*
 * FILE structure.
 * tag: 0=unused, 1=stdin, 2=stdout, 3=stderr, 4+=file
 * mode: 0=read, 1=write, 2=append
 * path: malloc'd copy of the file path (NULL for std streams)
 */
struct __tpcpu_file {
    int tag;
    int offset;
    int error;
    int eof;
    int mode;
    char *path;
};

typedef struct __tpcpu_file FILE;

/*
 * Standard streams as magic pointer constants.
 * These are not dereferenced,  stdio functions detect them by value.
 * Using macros avoids global pointer init (not supported by compiler).
 */
#define stdin  ((FILE *)1)
#define stdout ((FILE *)2)
#define stderr ((FILE *)3)

/* printf family (libc/printf.c) */
int printf(const char *fmt, ...);
int sprintf(char *buf, const char *fmt, ...);
int snprintf(char *buf, unsigned n, const char *fmt, ...);
int fprintf(FILE *stream, const char *fmt, ...);
int vprintf(const char *fmt, va_list ap);
int vsprintf(char *buf, const char *fmt, va_list ap);
int vsnprintf(char *buf, unsigned n, const char *fmt, va_list ap);
int vfprintf(FILE *stream, const char *fmt, va_list ap);

/* Character I/O (runtime) */
int putchar(int c);
int getchar(void);

/* Character I/O (libc/stdio.c) */
int fputc(int c, FILE *stream);
int putc(int c, FILE *stream);
int fgetc(FILE *stream);
int getc(FILE *stream);
int puts(const char *s);
int fputs(const char *s, FILE *stream);
char *fgets(char *s, int n, FILE *stream);

/* File I/O (libc/stdio.c) */
FILE *fopen(const char *path, const char *mode);
int fclose(FILE *fp);
unsigned fread(void *ptr, unsigned size, unsigned nmemb, FILE *fp);
unsigned fwrite(const void *ptr, unsigned size, unsigned nmemb, FILE *fp);
int fseek(FILE *fp, int offset, int whence);
int ftell(FILE *fp);
void rewind(FILE *fp);
int feof(FILE *fp);
int ferror(FILE *fp);

/* Additional functions (libc/stdio.c) */
int   fflush(FILE *f);
int   ungetc(int c, FILE *f);
void  clearerr(FILE *f);
FILE *freopen(const char *path, const char *mode, FILE *f);
int   remove(const char *path);
int   rename(const char *oldpath, const char *newpath);

/* Temporary file (stub) */
FILE *tmpfile(void);
char *tmpnam(char *s);

/* Buffering (stubs on TPCPU) */
int setvbuf(FILE *stream, char *buf, int mode, unsigned int size);
int setbuf(FILE *stream, char *buf);

#endif /* _TPCPU_STDIO_H */
