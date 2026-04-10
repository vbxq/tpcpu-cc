/*
 * The Phobos handshake protocol, mirrors CBAS __HANDSHAKE_PROTOCOL exactly.
 *
 * On Phobos, the shell sends argc/argv to child processes via IPC mailbox.
 * And on standalone, sys_declare_mailbox returns 0, so we bail out immediately and leave argc=0, argv=NULL.
 *
 * **IMPORTANT**:
 *
 * The kmailbox struct uses packed layout in the kernel (CBAS).
 * But our C compiler uses standard alignment.... so we access fields via raw byte offsets instead of struct members to match the kernel's layout:
 *   offset 0:  u8    flags         (1 byte)
 *   offset 1:  u32   message_size  (4 bytes)
 *   offset 5:  u32   sender        (4 bytes)
 *   offset 9:  u8[]  contents      (KMESSAGE_SZ bytes)
 */

#define KMESSAGE_SZ 0x10000
#define KM_TOTAL_SZ (9 + KMESSAGE_SZ)  /* 65545 bytes */

/* packed offsets matching the kernel's kmailbox layout */
#define KM_FLAGS    0
#define KM_MSGSZ    1
#define KM_SENDER   5
#define KM_CONTENTS 9

/* access helpers for the packed kmailbox buffer */
#define KM_GET_FLAGS(km)   (*(unsigned char *)((km) + KM_FLAGS))
#define KM_SET_FLAGS(km,v) (*(unsigned char *)((km) + KM_FLAGS) = (unsigned char)(v))
#define KM_GET_SENDER(km)  (*(unsigned int *)((km) + KM_SENDER))
#define KM_CONTENTS_PTR(km) ((char *)((km) + KM_CONTENTS))

/* ASM stubs (real on Phobos, no-op on standalone) */
unsigned int __sys_declare_mailbox(void *m);
unsigned int __sys_sendmail(unsigned int pid, void *msgptr, unsigned int msgsz);
void         __sys_undeclare_mailbox(void);

#include "stdlib.h"
#include "string.h"

/* Globals written by this function, read by the entry stub */
int    __c32__argc;
char **__c32__argv;
static char  __c32__argv0_fallback[] = "";
static char *__c32__argv_fallback[] = { __c32__argv0_fallback, 0 };

/* Environment: array of sequential name/value pairs. */
int    __c32__nenv;
char **__c32__env;

/* Parent PID, saved from handshake header for sender verification */
int    __c32__parent_pid;

/* Check if str starts with prefix. Returns 1 if yes, 0 if no. */
static int strprefix(const char *prefix, const char *str)
{
    unsigned int i;
    i = 0;
    while (prefix[i] != 0) {
        if (str[i] != prefix[i])
            return 0;
        i = i + 1;
    }
    return 1;
}

void __c32__phobos_handshake(void)
{
    char *km;  /* raw byte buffer, NOT a struct pointer */
    unsigned int r;
    unsigned int i;
    char *v;
    unsigned int which;

    km = (char *)malloc(KM_TOTAL_SZ);
    if (km == 0) goto launchmain_fail;
    memset((void *)km, 0, KM_TOTAL_SZ);

    r = __sys_declare_mailbox((void *)km);
    if (r == 0) goto launchmain_fail_cleanup_mailbox;

    /* Yield to let the parent shell send the HAND header. */
    __asm__("ctxswitch");

    /* Poll 20 times for header (matches CBAS) */
    i = 20;
    while (i != 0) {
        __asm__("ctxswitch");
        i = i - 1;
        if (KM_GET_FLAGS(km)) {
            if (!strprefix("HAND", KM_CONTENTS_PTR(km))) {
                KM_SET_FLAGS(km, 0);
                continue;
            }
            goto HAND_recvd;
        }
    }
    goto launchmain_fail_cleanup_mailbox;

HAND_recvd:
    __c32__parent_pid = KM_GET_SENDER(km);
    {
        unsigned int *cw = (unsigned int *)KM_CONTENTS_PTR(km);
        __c32__argc = cw[1];
        __c32__nenv = cw[2];
    }
    KM_SET_FLAGS(km, 0);

    if (__c32__argc > 0xFFFF || __c32__nenv > 0xFFFF)
        goto launchmain_fail_cleanup_argv_env;

    /* +1 for NULL sentinel so argv[argc] == NULL (required by standard) */
    __c32__argv = (char **)malloc(sizeof(char *) * (__c32__argc + 1));
    __c32__env = (char **)malloc(sizeof(char *) * (__c32__nenv + 1));

    if ((__c32__argc != 0 && __c32__argv == 0) || __c32__env == 0)
        goto launchmain_fail_cleanup_argv_env;

    memset((void *)__c32__argv, 0, sizeof(char *) * (__c32__argc + 1));
    memset((void *)__c32__env, 0, sizeof(char *) * (__c32__nenv + 1));

    /* Receive argv */
    for (which = 0; which < (unsigned int)__c32__argc; which++) {
        i = 1000;
        while (i != 0) {
            __asm__("ctxswitch");
            i = i - 1;
            if (KM_GET_FLAGS(km)) {
                if (KM_GET_SENDER(km) != (unsigned int)__c32__parent_pid) {
                    KM_SET_FLAGS(km, 0);
                    continue;
                }
                break;
            }
        }
        if (KM_GET_FLAGS(km) == 0) goto launchmain_fail_cleanup_argv_env;
        *(KM_CONTENTS_PTR(km) + KMESSAGE_SZ - 1) = 0;
        v = strdup(KM_CONTENTS_PTR(km));
        KM_SET_FLAGS(km, 0);
        if (v == 0) goto launchmain_fail_cleanup_argv_env;
        __c32__argv[which] = v;
    }

    /* Receive env */
    for (which = 0; which < (unsigned int)__c32__nenv; which++) {
        i = 1000;
        while (i != 0) {
            __asm__("ctxswitch");
            i = i - 1;
            if (KM_GET_FLAGS(km)) {
                if (KM_GET_SENDER(km) != (unsigned int)__c32__parent_pid) {
                    KM_SET_FLAGS(km, 0);
                    continue;
                }
                break;
            }
        }
        if (KM_GET_FLAGS(km) == 0) goto launchmain_fail_cleanup_argv_env;
        *(KM_CONTENTS_PTR(km) + KMESSAGE_SZ - 1) = 0;
        v = strdup(KM_CONTENTS_PTR(km));
        KM_SET_FLAGS(km, 0);
        if (v == 0) goto launchmain_fail_cleanup_argv_env;
        __c32__env[which] = v;
    }

    /* Success */
    __sys_undeclare_mailbox();
    free((void *)km);
    return;

launchmain_fail_cleanup_argv_env:
    if (__c32__argv) {
        for (i = 0; (int)i < __c32__argc; i++) {
            if (__c32__argv[i]) free((void *)__c32__argv[i]);
        }
        free((void *)__c32__argv);
    }
    if (__c32__env) {
        for (i = 0; (int)i < __c32__nenv; i++) {
            if (__c32__env[i]) free((void *)__c32__env[i]);
        }
        free((void *)__c32__env);
    }
    __c32__argv = 0;
    __c32__env = 0;

launchmain_fail_cleanup_mailbox:
    __sys_undeclare_mailbox();
    free((void *)km);

launchmain_fail:
    __c32__argc = 1;
    __c32__argv = __c32__argv_fallback;
    __c32__env = 0;
    __c32__nenv = 0;
}

/*
 * getenv: look up an environment variable by name.
 * Uses __c32__env populated by the handshake protocol.
 */
char *getenv(const char *name) {
    int i;
    if (name == (const char *)0) return (char *)0;
    if (__c32__env == (char **)0) return (char *)0;
    for (i = 0; (i + 1) < __c32__nenv; i = i + 2) {
        if (__c32__env[i] == (char *)0)
            continue;
        if (strcmp(__c32__env[i], name) == 0)
            return __c32__env[i + 1];
    }
    return (char *)0;
}
