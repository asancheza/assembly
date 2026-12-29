#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    print_uint((uint64_t)checked(syscall(SYS_time, NULL)));
    return 0;
}
