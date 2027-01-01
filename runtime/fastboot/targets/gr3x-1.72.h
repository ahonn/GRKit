/* GR IIIx 1.72: the RTOS calls of the fast-boot loader. The file calls are those
   of the file-system task, which the RTOS serves for every task. */
#ifndef GRKIT_FASTBOOT_TARGET_H
#define GRKIT_FASTBOOT_TARGET_H

#define RT_PRINTF 0x536bb7c8  /* printf to the serial console */
#define RT_LOG 0x536bb94c  /* the RTOS log: (0, 0, 0, 0, format, ...) */
#define RT_BF_OPEN 0x53841088  /* BF_Fs_If_Open(name, mode) -> fNo, 0 on failure */
#define RT_BF_READ 0x538410f4  /* BF_Fs_If_Read(fNo, address, count, &length) -> 0 */
#define RT_BF_CLOSE 0x538410c4  /* BF_Fs_If_Close(fNo) */
#define RT_FS_STAT_SIZE 0x53841b8c  /* BF_Fs_If_Stat(name, out) -> 0; out[2] is the size */
#define RT_FS_OPEN 0x53845854  /* open(name, mode, 0) -> fNo >= 0 */
#define RT_FS_CLOSE 0x53845908  /* close(fNo) */
#define RT_FS_READ 0x53845970  /* read(fNo, address, count, &length) -> 0 */
#define RT_FS_WRITE 0x538459e4  /* write(fNo, address, count, &length) -> 0 */
#define RT_FS_CREATE 0x53845a58  /* create(name, 0) -> fNo >= 0 */
#define RT_FS_REMOVE 0x53845b04  /* remove(name) -> 0 */
#define RT_FS_MKDIR 0x53845ba0  /* mkdir(name) -> 0 */
#define RT_FS_OPENDIR 0x53845cd8  /* opendir(name, &dNo) -> 0 */
#define RT_FS_READDIR 0x53845d7c  /* readdir(dNo, entry) -> 0, 1 after the last entry */
#define RT_FS_CLOSEDIR 0x538460e8  /* closedir(dNo) */
#define RT_FS_RENAME 0x538461cc  /* rename(source, destination) -> 0 */

#endif
