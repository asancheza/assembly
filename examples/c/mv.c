#include "common.h"
int main(int argc, char **argv) {
    require(argc == 3);
    checked(syscall(SYS_rename, argv[1], argv[2]));
    return 0;
}
