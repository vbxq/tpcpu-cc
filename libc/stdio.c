/*
 * stdio.c FILE* layer and character I/O for TPCPU-CC.
 *
 * stdin/stdout/stderr are magic pointer values (1, 2, 3).
 * They are not dereferenced functions check the pointer value directly
 * fopen'd files use malloc'd FILE structs
 *
 * On Phobos: real file I/O via syscalls 0x103-0x108.
 * On standalone: fopen returns NULL (no filesystem).
 */

extern int putchar(int c);
extern int getchar(void);
extern unsigned strlen(const char *s);
extern void *malloc(unsigned size);
extern void free(void *ptr);

/* Phobos file syscall wrappers (platform-dependent; standalone stubs return 0). */
extern unsigned __sys_freadbytes(const char *path, unsigned offset, void *buf, unsigned size);
extern unsigned __sys_fwritebytes(const char *path, unsigned offset, const void *buf, unsigned size);
extern unsigned __sys_fsize(const char *path);
extern int __sys_fnew(const char *path);
extern int __sys_delete_file(const char *path);

struct __tpcpu_file {
    int tag;
    int offset;
    int error;
    int eof;
    int mode;
    char *path;
};

typedef struct __tpcpu_file FILE;

/* stdin/stdout/stderr are macros in stdio.h: (FILE *)1, (FILE *)2, (FILE *)3 */

/* File pool: array of pointers to malloc'd FILE structs */
static FILE *__file_slots[8];

static int __is_stdout_or_stderr(FILE *s) {
    return (unsigned)s == 2 || (unsigned)s == 3;
}

static int __is_stdin(FILE *s) {
    return (unsigned)s == 1;
}

static int __is_std_stream(FILE *s) {
    unsigned v = (unsigned)s;
    return v >= 1 && v <= 3;
}


int fputc(int c, FILE *stream) {
    if (stream == (FILE *)0) return -1;
    if (__is_stdout_or_stderr(stream)) {
#ifdef __PHOBOS__
        /* Phobos terminal is raw: \n moves down but doesn't return to column 0.
         * Translate \n -> \r\n so text output is properly positioned. */
        if (c == '\n') putchar('\r');
#endif
        putchar(c);
        return c;
    }
    if (!__is_std_stream(stream)) {
        /* Real file: write one byte */
        char buf[1];
        buf[0] = (char)c;
        if (__sys_fwritebytes(stream->path, (unsigned)stream->offset, buf, 1) == 1) {
            stream->offset = stream->offset + 1;
            return c;
        }
        stream->error = 1;
        return -1;
    }
    return -1;
}

int putc(int c, FILE *stream) {
    return fputc(c, stream);
}

int fgetc(FILE *stream) {
    if (stream == (FILE *)0) return -1;
    if (__is_stdin(stream)) {
        return getchar();
    }
    if (!__is_std_stream(stream)) {
        /* Real file: read one byte */
        char buf[1];
        buf[0] = 0;
        if (__sys_freadbytes(stream->path, (unsigned)stream->offset, buf, 1) == 1) {
            stream->offset = stream->offset + 1;
            return (int)(unsigned char)buf[0];
        }
        stream->eof = 1;
        return -1;
    }
    return -1;
}

int getc(FILE *stream) {
    return fgetc(stream);
}

int puts(const char *s) {
    while (*s) {
#ifdef __PHOBOS__
        if (*s == '\n') putchar('\r');
#endif
        putchar((int)*s);
        s = s + 1;
    }
#ifdef __PHOBOS__
    putchar('\r');
#endif
    putchar('\n');
    return 0;
}

int fputs(const char *s, FILE *stream) {
    if (stream == (FILE *)0) return -1;
    while (*s) {
        fputc((int)*s, stream);
        s = s + 1;
    }
    return 0;
}

char *fgets(char *s, int n, FILE *stream) {
    if (stream == (FILE *)0 || n <= 0) return (char *)0;
    int i = 0;
#ifdef __PHOBOS__
    int is_tty = __is_stdin(stream);
#endif
    while (i < n - 1) {
        int ch = fgetc(stream);
        if (ch == -1) {
            if (i == 0) return (char *)0;
            break;
        }
#ifdef __PHOBOS__
        if (is_tty) {
            /* Phobos keyboard sends \r (0x0D) on Enter; treat as \n */
            if (ch == '\r') {
                putchar('\r');
                putchar('\n');
                s[i] = '\n';
                i = i + 1;
                break;
            }
            /* Backspace: erase last character */
            if (ch == 0x08 || ch == 0x7f) {
                if (i > 0) {
                    i = i - 1;
                    putchar(0x08);
                    putchar(' ');
                    putchar(0x08);
                }
                continue;
            }
            /* Echo printable characters */
            if (ch >= 0x20 && ch <= 0x7e) {
                putchar(ch);
            }
        }
#endif
        s[i] = (char)ch;
        i = i + 1;
        if (ch == '\n') break;
    }
    s[i] = 0;
    return s;
}

FILE *fopen(const char *path, const char *mode) {
    int m = 0;
    if (mode[0] == 'w') m = 1;
    if (mode[0] == 'a') m = 2;

    if (m == 0) {
        /* read mode: require fsize > 0 to detect non-existence.
           Note: empty files (fsize==0) cannot be opened for reading -- acceptable
           limitation on TPCPU where fsize returns 0 for both empty and missing. */
        if (__sys_fsize(path) == 0) return (FILE *)0;
    } else if (m == 1) {
        /* write mode: create/truncate */
        if (__sys_fnew(path) == 0) return (FILE *)0;
    } else {
        /* append mode: create if not present, do not truncate if present */
        unsigned sz = __sys_fsize(path);
        if (sz == 0) {
            if (__sys_fnew(path) == 0) return (FILE *)0;
        }
    }

    /* Find a free slot */
    int i = 0;
    while (i < 8) {
        if (__file_slots[i] == (FILE *)0) {
            FILE *fp = (FILE *)malloc(24);
            if (fp == (FILE *)0) return (FILE *)0;

            /* Copy path so the caller's buffer lifetime doesn't matter */
            unsigned plen = strlen(path);
            char *pcopy = (char *)malloc(plen + 1);
            if (pcopy == (char *)0) { free((void *)fp); return (FILE *)0; }
            unsigned j = 0;
            while (j <= plen) {
                pcopy[j] = path[j];
                j = j + 1;
            }

            fp->tag = 4 + i;
            fp->offset = 0;
            fp->error = 0;
            fp->eof = 0;
            fp->mode = m;
            fp->path = pcopy;

            if (m == 2) {
                /* append: seek to end */
                fp->offset = (int)__sys_fsize(path);
            }

            __file_slots[i] = fp;
            return fp;
        }
        i = i + 1;
    }
    return (FILE *)0;
}

int fclose(FILE *fp) {
    if (fp == (FILE *)0) return -1;
    if (__is_std_stream(fp)) return -1;

    int i = 0;
    while (i < 8) {
        if (__file_slots[i] == fp) {
            __file_slots[i] = (FILE *)0;
            free((void *)fp->path);
            free((void *)fp);
            return 0;
        }
        i = i + 1;
    }
    return -1;
}

unsigned fread(void *ptr, unsigned size, unsigned nmemb, FILE *fp) {
    if (fp == (FILE *)0) return 0;

    if (__is_stdin(fp)) {
        unsigned total = size * nmemb;
        char *dst = (char *)ptr;
        unsigned i = 0;
        while (i < total) {
            int ch = getchar();
            if (ch == -1) break;
            dst[i] = (char)ch;
            i = i + 1;
        }
        if (size == 0) return 0;
        return i / size;
    }

    if (!__is_std_stream(fp)) {
        /* Guard against zero-size reads */
        if (size == 0 || nmemb == 0) return 0;
        unsigned total = size * nmemb;
        unsigned got = __sys_freadbytes(fp->path, (unsigned)fp->offset, ptr, total);
        fp->offset = fp->offset + (int)got;
        if (got < total) fp->eof = 1;
        return got / size;
    }

    return 0;
}

unsigned fwrite(const void *ptr, unsigned size, unsigned nmemb, FILE *fp) {
    if (fp == (FILE *)0) return 0;

    if (__is_stdout_or_stderr(fp)) {
        unsigned total = size * nmemb;
        char *src = (char *)ptr;
        unsigned i = 0;
        while (i < total) {
#ifdef __PHOBOS__
            if (src[i] == '\n') putchar('\r');
#endif
            putchar((int)src[i]);
            i = i + 1;
        }
        if (size == 0) return 0;
        return nmemb;
    }

    if (!__is_std_stream(fp)) {
        if (size == 0 || nmemb == 0) return 0;
        unsigned total = size * nmemb;
        unsigned written = __sys_fwritebytes(fp->path, (unsigned)fp->offset, ptr, total);
        fp->offset = fp->offset + (int)written;
        if (written < total) fp->error = 1;
        return written / size;
    }

    return 0;
}

int fseek(FILE *fp, int offset, int whence) {
    if (fp == (FILE *)0) return -1;
    if (__is_std_stream(fp)) return -1;
    if (whence == 0) {
        fp->offset = offset;
    } else if (whence == 1) {
        fp->offset = fp->offset + offset;
    } else if (whence == 2) {
        fp->offset = (int)__sys_fsize(fp->path) + offset;
    } else {
        fp->error = 1;
        return -1;
    }
    fp->eof = 0;
    return 0;
}

int ftell(FILE *fp) {
    if (fp == (FILE *)0) return -1;
    if (__is_std_stream(fp)) return -1;
    return fp->offset;
}

void rewind(FILE *fp) {
    if (fp == (FILE *)0) return;
    if (__is_std_stream(fp)) return;
    fp->offset = 0;
    fp->eof = 0;
    fp->error = 0;
}

int feof(FILE *fp) {
    if (fp == (FILE *)0) return 0;
    if (__is_std_stream(fp)) return 0;
    return fp->eof;
}

int ferror(FILE *fp) {
    if (fp == (FILE *)0) return 0;
    if (__is_std_stream(fp)) return 0;
    return fp->error;
}

int fflush(FILE *f) {
    /* TPCPU I/O is unbuffered; fflush is a no-op */
    return 0;
}

int ungetc(int c, FILE *f) {
    /* Not implementable without a pushback buffer */
    return -1;
}

void clearerr(FILE *f) {
    if (f == (FILE *)0) return;
    if (__is_std_stream(f)) return;
    f->error = 0;
    f->eof = 0;
}

FILE *freopen(const char *path, const char *mode, FILE *f) {
    /* Not supported */
    return (FILE *)0;
}

int remove(const char *path) {
    return __sys_delete_file(path) ? 0 : -1;
}

int rename(const char *oldpath, const char *newpath) {
    /* No rename syscall in TPCPU/Phobos */
    return -1;
}

FILE *tmpfile(void) {
    return (FILE *)0;
}

int setvbuf(void *stream, char *buf, int mode, unsigned size) {
    /* TPCPU has no buffering, all I/O is immediate via putchar/syscalls */
    return 0;
}

char *tmpnam(char *s) {
    /* No temp filesystem on TPCPU */
    return (char *)0;
}
