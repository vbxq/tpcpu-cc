#ifndef PHOBOS_H
#define PHOBOS_H

#define KMESSAGE_SZ     0x10000

struct kmailbox {
    unsigned char  flags;
    unsigned int   message_size;
    unsigned int   sender;
    char           contents[KMESSAGE_SZ];
};

/* IPC syscalls, implemented as ASM stubs in c32_libc_tpcpu.
 * Declared with void* to avoid struct-pointer lowering issues. */
unsigned int __sys_declare_mailbox(void *m);
unsigned int __sys_sendmail(unsigned int pid, void *msgptr, unsigned int msgsz);
void         __sys_undeclare_mailbox(void);

/* Handshake result stored in globals, read by entry stub */
extern int __c32__argc;
extern char **__c32__argv;

/* Called by entry stub before main() on Phobos target */
void __c32__phobos_handshake(void);

#endif
