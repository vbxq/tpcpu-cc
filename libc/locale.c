/*
 * locale.c, minimal locale stubs for TPCPU-CC.
 */

#include "locale.h"

static char __lc_dot[] = ".";
static char __lc_empty[] = "";

static struct lconv __lc = {
    __lc_dot,
    __lc_empty,
    __lc_empty
};

char *setlocale(int category, const char *locale) {
    if (locale == 0) return "C";
    return "C";
}

struct lconv *localeconv(void) {
    return &__lc;
}
