#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char byte;
    unsigned column = 0;
    while (read_retry(0, &byte, 1)) {
        if (byte == '\n') column = 0;
        else {
            if (column == 40) { text("\n"); column = 0; }
            column++;
        }
        write_all(1, &byte, 1);
    }
    return 0;
}
