/*
 * time.h, time functions for TPCPU-CC.
 * clock() and time() use TPCPU time syscalls.
 * Calendar functions (localtime, gmtime, etc.) are stubs returning NULL/0.
 */

#ifndef _TPCPU_STD_TIME_H
#define _TPCPU_STD_TIME_H

typedef unsigned int clock_t;
typedef unsigned int time_t;
#define CLOCKS_PER_SEC 1000

clock_t clock(void);
time_t  time(time_t *t);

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

struct tm *localtime(const time_t *t);
struct tm *gmtime(const time_t *t);
time_t     mktime(struct tm *t);
unsigned   strftime(char *s, unsigned n, const char *fmt, const struct tm *t);
int        difftime(time_t t1, time_t t0);

#endif /* _TPCPU_STD_TIME_H */
