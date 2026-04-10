/*
 * tpcpu_syscalls.c C wrappers for path-based Phobos syscalls.
 * On Phobos: real syscalls via ASM stubs.
 * On standalone: ASM stubs return 0 (no filesystem).
 */

extern unsigned int __sys_spawn_task(const char *path);
extern unsigned int __sys_mkdir(const char *path);
extern unsigned int __sys_rmdir(const char *path);
extern unsigned int __sys_get_dir_nentries(const char *path);
extern unsigned int __sys_get_dir_entry(const char *path, unsigned int idx,
                                         char *buf, unsigned int bufsz);
extern unsigned int __sys_dir_exists(const char *path);

unsigned int tpcpu_spawn(const char *path) {
    return __sys_spawn_task(path);
}

unsigned int tpcpu_mkdir(const char *path) {
    return __sys_mkdir(path);
}

unsigned int tpcpu_rmdir(const char *path) {
    return __sys_rmdir(path);
}

unsigned int tpcpu_dir_nentries(const char *path) {
    return __sys_get_dir_nentries(path);
}

unsigned int tpcpu_dir_entry(const char *path, unsigned int idx,
                             char *buf, unsigned int bufsz) {
    return __sys_get_dir_entry(path, idx, buf, bufsz);
}

unsigned int tpcpu_dir_exists(const char *path) {
    return __sys_dir_exists(path);
}
