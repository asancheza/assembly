#include "common.h"
int main(int argc, char **argv) {
    require(argc <= 2);
    int fd = argc == 2 ? (int)checked(syscall(SYS_open, argv[1], O_RDONLY, 0)) : 0;
    copy_stream(fd, 1);
    if (argc == 2) close_fd(fd);
    return 0;
}
