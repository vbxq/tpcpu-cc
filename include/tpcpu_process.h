/*
 * tpcpu_process.h, TPCPU process management.
 * Phobos: real process management via syscall.
 * Standalone: stubs (getpid returns 1, others return 0).
 */

#ifndef _TPCPU_PROCESS_H
#define _TPCPU_PROCESS_H

unsigned int tpcpu_spawn(const char *path);
unsigned int tpcpu_murder(unsigned int pid);
unsigned int tpcpu_getpid(void);
unsigned int tpcpu_ntasks(void);
unsigned int tpcpu_pidstat(unsigned int pid);

#endif /* _TPCPU_PROCESS_H */
