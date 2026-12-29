#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char byte;
    unsigned remaining = 10;
    while (remaining && read_retry(0, &byte, 1)) {
        write_all(1, &byte, 1);
        if (byte == '\n') remaining--;
    }
    return 0;
}
