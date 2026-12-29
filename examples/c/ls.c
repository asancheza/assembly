#include "common.h"
int main(int argc, char **argv) {
    require(argc <= 2);
    int fd = (int)checked(syscall(SYS_open, argc == 2 ? argv[1] : ".",
                                  O_RDONLY | O_DIRECTORY, 0));
    unsigned char buffer[8192];
    for (;;) {
        long n;
        do { n = syscall(SYS_getdents64, fd, buffer, sizeof buffer); }
        while (n < 0 && errno == EINTR);
        checked(n);
        if (!n) break;
        for (size_t offset = 0; offset < (size_t)n;) {
            uint16_t length;
            memcpy(&length, buffer + offset + 16, sizeof length);
            if (length < 20 || length > (size_t)n - offset) report(1);
            char *name = (char *)buffer + offset + 19;
            if (*name != '.') { text(name); text("\n"); }
            offset += length;
        }
    }
    close_fd(fd);
    return 0;
}
