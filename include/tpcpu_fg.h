/*
 * tpcpu_fg.h, TPCPU foreground and provider system.
 * Phobos: syscalls 0x400-0x405.
 * Standalone: stubs (claim/relinquish return 1, others return 0).
 */

#ifndef _TPCPU_FG_H
#define _TPCPU_FG_H

unsigned int tpcpu_claim_foreground(void);
unsigned int tpcpu_relinquish_foreground(void);
unsigned int tpcpu_get_foreground_pid(void);
unsigned int tpcpu_become_provider(unsigned int id);
unsigned int tpcpu_get_provider(unsigned int id);
unsigned int tpcpu_stop_providing(void);

#endif /* _TPCPU_FG_H */
