/*
 * locale.h, minimal locale stub for TPCPU-CC.
 *
 * TPCPU has no locale support. localeconv() returns a static struct with '.' as decimal point.
 */

#ifndef _TPCPU_LOCALE_H
#define _TPCPU_LOCALE_H

#define LC_ALL      0
#define LC_COLLATE  1
#define LC_CTYPE    2
#define LC_MONETARY 3
#define LC_NUMERIC  4
#define LC_TIME     5

struct lconv {
    char *decimal_point;
    char *thousands_sep;
    char *grouping;
};

char *setlocale(int category, const char *locale);
struct lconv *localeconv(void);

#endif /* _TPCPU_LOCALE_H */
