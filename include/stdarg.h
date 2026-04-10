/*
 * stdarg.h, Variadic function support for TPCPU-CC.
 *
 * TPCPU ABI: all arguments are 4-byte stack slots, pushed right-to-left.
 * Parameters at decreasing addresses from sbp:
 *   param 0 at sbp-12, param 1 at sbp-16, ...
 * Variadic args continue at the same stride.
 *
 * va_list is a char* pointing into the argument area.
 * va_start sets it to the first variadic arg (4 bytes below last fixed param).
 * va_arg reads 4 bytes and advances by -4 (toward lower addresses).
 * va_end is a no-op.
 */

#ifndef _TPCPU_STDARG_H
#define _TPCPU_STDARG_H

typedef char *va_list;

#define va_start(ap, last)  ((ap) = (va_list)((unsigned int)(&(last)) - 4))
#define va_arg(ap, type)    (*(type*)(((ap) -= 4) + 4))
#define va_end(ap)          ((void)0)

#endif /* _TPCPU_STDARG_H */
