#include "common.h"
int main(int argc, char **argv) {
    require(argc == 3);
    uint64_t length = parse_uint(argv[1], 1073741824);
    int fd = (int)checked(syscall(SYS_open, argv[2],
                                 O_WRONLY | O_CREAT | O_NONBLOCK, 0600));
    checked(syscall(SYS_ftruncate, fd, (long)length));
    close_fd(fd);
    return 0;
}
