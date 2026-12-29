#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    struct stat metadata;
    checked(syscall(SYS_stat, argv[1], &metadata));
    if (metadata.st_size < 0) report(1);
    print_uint((uint64_t)metadata.st_size);
    return 0;
}
