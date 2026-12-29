#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    checked(syscall(SYS_mknod, argv[1], S_IFIFO | 0600, 0));
    return 0;
}
