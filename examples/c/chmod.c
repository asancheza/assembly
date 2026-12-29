#include "common.h"
int main(int argc, char **argv) {
    require(argc == 3 && strlen(argv[1]) == 3);
    unsigned mode = 0;
    for (size_t i = 0; i < 3; i++) {
        unsigned digit = (unsigned char)argv[1][i] - '0';
        require(digit <= 7);
        mode = mode * 8 + digit;
    }
    checked(syscall(SYS_chmod, argv[2], mode));
    return 0;
}
