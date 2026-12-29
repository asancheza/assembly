#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char byte;
    unsigned column = 0;
    while (read_retry(0, &byte, 1)) {
        if (byte == '\t') { write_all(1, "        ", 8 - column); column = 0; }
        else {
            column = byte == '\n' ? 0 : (column + 1) % 8;
            write_all(1, &byte, 1);
        }
    }
    return 0;
}
