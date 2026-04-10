/*
 * tpcpu_term.h, TPCPU terminal control.
 *
 * Phobos: syscalls 0x109 (flush) and 0x10A (clear).
 * Standalone: no-ops.
 */

#ifndef _TPCPU_TERM_H
#define _TPCPU_TERM_H

void tpcpu_flush_stdout(void);
void tpcpu_clear_term(void);

#endif /* _TPCPU_TERM_H */
