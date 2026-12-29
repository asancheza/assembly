#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2 && argv[1][0]);
    size_t length = strlen(argv[1]);
    for (char **entry = environ; *entry; entry++) {
        if (!strncmp(*entry, argv[1], length) && (*entry)[length] == '=') {
            text(*entry + length + 1);
            text("\n");
            return 0;
        }
    }
    return 1;
}
