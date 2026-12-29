#include "common.h"
int main(int argc, char **argv) {
    require(argc == 3);
    int source = (int)checked(syscall(SYS_open, argv[1], O_RDONLY, 0));
    int destination = (int)checked(syscall(SYS_open, argv[2],
                                          O_WRONLY | O_CREAT | O_EXCL, 0644));
    copy_stream(source, destination);
    close_fd(source);
    close_fd(destination);
    return 0;
}
