/*
 * tpcpu_fs.h, TPCPU directory operations.
 * Phobos: syscalls 0x106/0x10B/0x250-0x252.
 * Standalone: stubs returning 0.
 */

#ifndef _TPCPU_FS_H
#define _TPCPU_FS_H

unsigned int tpcpu_mkdir(const char *path);
unsigned int tpcpu_rmdir(const char *path);
unsigned int tpcpu_dir_nentries(const char *path);
unsigned int tpcpu_dir_entry(const char *path, unsigned int idx,
                             char *buf, unsigned int bufsz);
unsigned int tpcpu_dir_exists(const char *path);

#endif /* _TPCPU_FS_H */
