#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    struct sysinfo info;
    checked(syscall(SYS_sysinfo, &info));
    print_uint((uint64_t)info.uptime);
    return 0;
}
