#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char line[8192], previous[8192], byte;
    size_t length = 0, previous_length = 0;
    int have_previous = 0;
    for (;;) {
        size_t n = read_retry(0, &byte, 1);
        if (!n && !length) break;
        if (n && byte != '\n') {
            require(length < sizeof line);
            line[length++] = byte;
            continue;
        }
        if (!have_previous || length != previous_length ||
            memcmp(line, previous, length)) {
            write_all(1, line, length);
            text("\n");
            memcpy(previous, line, length);
            previous_length = length;
            have_previous = 1;
        }
        length = 0;
        if (!n) break;
    }
    return 0;
}
