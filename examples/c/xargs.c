#include "common.h"
static void run_child(char *program, char *line) {
    char *arguments[] = { program, line, NULL };
    long pid = checked(syscall(SYS_fork));
    if (!pid) {
        int fd = (int)checked(syscall(SYS_open, "/dev/null", O_RDONLY, 0));
        checked(syscall(SYS_dup2, fd, 0));
        if (fd != 0) close_fd(fd);
        syscall(SYS_execve, program, arguments, environ);
        report(1);
    }
    int status;
    long result;
    do { result = syscall(SYS_wait4, pid, &status, 0, NULL); }
    while (result < 0 && errno == EINTR);
    checked(result);
    if (status != 0) report(1);
}
int main(int argc, char **argv) {
    require(argc == 2 && argv[1][0] == '/');
    char line[4097];
    unsigned char byte;
    size_t length = 0;
    while (read_retry(0, &byte, 1)) {
        require(byte != 0);
        if (byte == '\n') {
            line[length] = '\0';
            run_child(argv[1], line);
            length = 0;
        } else {
            require(length < 4096);
            line[length++] = (char)byte;
        }
    }
    if (length) { line[length] = '\0'; run_child(argv[1], line); }
    return 0;
}
