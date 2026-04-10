int putchar(int c);
void abort(void);

struct __tpcpu_file {
    int tag;
    int offset;
    int error;
    int eof;
    int mode;
    char *path;
};
typedef struct __tpcpu_file FILE;

#define STDOUT ((FILE *)2)
#define STDERR ((FILE *)3)

int puts(const char *s);
int fputs(const char *s, FILE *stream);
int fputc(int c, FILE *stream);
FILE *fopen(const char *path, const char *mode);
int fclose(FILE *fp);
unsigned fwrite(const void *ptr, unsigned size, unsigned nmemb, FILE *fp);
int fseek(FILE *fp, int offset, int whence);
int ftell(FILE *fp);
void rewind(FILE *fp);
int feof(FILE *fp);
int ferror(FILE *fp);

void check(int cond) {
    if (!cond) abort();
}

int main() {
    
    puts("Hi");

    
    fputc('!', STDOUT);

    
    fputs("OK", STDERR);

    
    char *msg = "YZ";
    fwrite((void *)msg, 1, 2, STDOUT);

    
    FILE *fp = fopen("test.txt", "w");

    if (fp != (FILE *)0) {
        
        check(ftell(fp) == 0);

        fseek(fp, 100, 0);
        check(ftell(fp) == 100);

        rewind(fp);
        check(ftell(fp) == 0);
        check(feof(fp) == 0);
        check(ferror(fp) == 0);

        check(fclose(fp) == 0);
    }

    
    check(fclose((FILE *)0) == -1);

    
    check(feof((FILE *)0) == 0);
    check(ferror((FILE *)0) == 0);

    putchar('I');
    putchar(10);
    return 0;
}
