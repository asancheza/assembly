#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    struct utsname info;
    checked(syscall(SYS_uname, &info));
    text(info.nodename);
    text("\n");
    return 0;
}
