#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    checked(syscall(SYS_rmdir, argv[1]));
    return 0;
}
