/*
 * signal.h, Minimal signal handling for TPCPU-CC.
 *
 * TPCPU has no signal delivery mechanism. signal() is a no-op.
 */

#ifndef _TPCPU_SIGNAL_H
#define _TPCPU_SIGNAL_H

#define SIGINT  2
#define SIG_DFL ((void(*)(int))0)
#define SIG_IGN ((void(*)(int))1)

typedef int sig_atomic_t;
typedef void (*sighandler_t)(int);
sighandler_t signal(int sig, sighandler_t handler);

#endif /* _TPCPU_SIGNAL_H */
