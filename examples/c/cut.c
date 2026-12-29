#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char byte;
    int skip = 0;
    while (read_retry(0, &byte, 1)) {
        if (byte == '\n') { skip = 0; write_all(1, &byte, 1); }
        else if (byte == '\t') skip = 1;
        else if (!skip) write_all(1, &byte, 1);
    }
    return 0;
}
