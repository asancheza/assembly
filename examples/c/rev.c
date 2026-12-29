#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char line[8192], byte;
    size_t length = 0;
    while (read_retry(0, &byte, 1)) {
        if (byte == '\n') {
            while (length) write_all(1, &line[--length], 1);
            text("\n");
        } else {
            require(length < sizeof line);
            line[length++] = byte;
        }
    }
    while (length) write_all(1, &line[--length], 1);
    return 0;
}
