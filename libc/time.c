/*
 * time.c Time function implementations for TPCPU-CC.
 * Uses TPCPU time ASM stubs (tpcpu_time_millis, tpcpu_time_seconds).
 */

/* ASM stubs real on Phobos (syscalls 0x300/0x301), return 0 on standalone */
extern unsigned int tpcpu_time_millis(void);
extern unsigned int tpcpu_time_seconds(void);

typedef unsigned int clock_t;
typedef unsigned int time_t;

struct tm {
    int tm_sec;
    int tm_min;
    int tm_hour;
    int tm_mday;
    int tm_mon;
    int tm_year;
    int tm_wday;
    int tm_yday;
    int tm_isdst;
};

clock_t clock(void) {
    return (clock_t)tpcpu_time_millis();
}

time_t time(time_t *t) {
    time_t s;
    s = (time_t)tpcpu_time_seconds();
    if (t) *t = s;
    return s;
}

/* Calendar stubs not implementable without full OS support */
struct tm *localtime(const time_t *t) { return (struct tm *)0; }
struct tm *gmtime(const time_t *t) { return (struct tm *)0; }
time_t mktime(struct tm *t) { return 0; }
unsigned strftime(char *s, unsigned n, const char *fmt, const struct tm *t) { return 0; }

/* difftime returns float (TPCPU has no double) */
float difftime(time_t t1, time_t t0) {
    return (float)(t1 - t0);
}
