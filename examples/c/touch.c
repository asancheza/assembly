#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    int fd = (int)checked(syscall(SYS_open, argv[1], O_WRONLY | O_CREAT, 0644));
    close_fd(fd);
    return 0;
}
