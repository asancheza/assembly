#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    checked(syscall(SYS_mkdir, argv[1], 0755));
    return 0;
}
