#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    char buffer[4096];
    long n = checked(syscall(SYS_readlink, argv[1], buffer, sizeof buffer));
    if ((size_t)n == sizeof buffer) report(1);
    write_all(1, buffer, (size_t)n);
    text("\n");
    return 0;
}
