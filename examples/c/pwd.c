#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    char buffer[4096];
    long n = checked(syscall(SYS_getcwd, buffer, sizeof buffer));
    write_all(1, buffer, (size_t)n - 1);
    text("\n");
    return 0;
}
