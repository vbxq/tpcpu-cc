/*
 * signal.c Signal stub for TPCPU-CC.
 */

typedef void (*sighandler_t)(int);

sighandler_t signal(int sig, sighandler_t handler) {
    return (sighandler_t)0;
}
