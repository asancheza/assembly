#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    int fd = (int)checked(syscall(SYS_open, argv[1],
                                 O_WRONLY | O_CREAT | O_EXCL, 0644));
    unsigned char buffer[4096];
    size_t n;
    while ((n = read_retry(0, buffer, sizeof buffer))) {
        write_all(fd, buffer, n);
        write_all(1, buffer, n);
    }
    close_fd(fd);
    return 0;
}
