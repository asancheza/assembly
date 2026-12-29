#include "common.h"
struct mapping { const unsigned char *bytes; size_t length; };
static long cmp_checked(long result) {
    if (result < 0) {
        const char message[] = "assembly: operation failed\n";
        (void)syscall(SYS_write, 2, message, sizeof message - 1);
        syscall(SYS_exit, 2);
        __builtin_unreachable();
    }
    return result;
}
static struct mapping map_file(const char *path) {
    int fd = (int)cmp_checked(syscall(SYS_open, path, O_RDONLY | O_NONBLOCK, 0));
    struct stat metadata;
    cmp_checked(syscall(SYS_fstat, fd, &metadata));
    if (!S_ISREG(metadata.st_mode) || metadata.st_size < 0 ||
        metadata.st_size > 67108864) cmp_checked(-1);
    struct mapping m = { NULL, (size_t)metadata.st_size };
    if (m.length)
        m.bytes = (const unsigned char *)cmp_checked(syscall(
            SYS_mmap, NULL, m.length, PROT_READ, MAP_PRIVATE, fd, 0L));
    cmp_checked(syscall(SYS_close, fd));
    return m;
}
int main(int argc, char **argv) {
    require(argc == 3);
    struct mapping left = map_file(argv[1]), right = map_file(argv[2]);
    size_t common = left.length < right.length ? left.length : right.length;
    int different = left.length != right.length;
    for (size_t i = 0; i < common; i++)
        if (left.bytes[i] != right.bytes[i]) { different = 1; break; }
    if (left.length) cmp_checked(syscall(SYS_munmap, left.bytes, left.length));
    if (right.length) cmp_checked(syscall(SYS_munmap, right.bytes, right.length));
    return different;
}
