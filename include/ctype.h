/*
 * ctype.h, character classification for TPCPU-CC.
 *
 * functions implemented in libc/ctype.c.
 * all functions take int (to accommodate EOF) and return int (0 or nonzero).
 * passing EOF (-1) to classification functions returns 0 (false). toupper/tolower return the character unchanged if not applicable.
 */

#ifndef _TPCPU_CTYPE_H
#define _TPCPU_CTYPE_H

int isspace(int c);
int isdigit(int c);
int isalpha(int c);
int isalnum(int c);
int isupper(int c);
int islower(int c);
int toupper(int c);
int tolower(int c);
int isprint(int c);
int isgraph(int c);
int iscntrl(int c);
int isxdigit(int c);
int ispunct(int c);

#endif /* _TPCPU_CTYPE_H */
