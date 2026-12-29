#include "common.h"
static int emit_match(const unsigned char *line, size_t length, const char *pattern) {
    size_t payload = length - (line[length - 1] == '\n'), wanted = strlen(pattern);
    if (wanted > payload) return 0;
    for (size_t i = 0; i <= payload - wanted; i++) {
        if (!memcmp(line + i, pattern, wanted)) {
            write_all(1, line, length);
            return 1;
        }
    }
    return 0;
}
int main(int argc, char **argv) {
    require(argc == 2);
    unsigned char line[8192], byte;
    size_t length = 0;
    int matched = 0;
    while (read_retry(0, &byte, 1)) {
        require(length < sizeof line);
        line[length++] = byte;
        if (byte == '\n') {
            matched |= emit_match(line, length, argv[1]);
            length = 0;
        }
    }
    if (length) matched |= emit_match(line, length, argv[1]);
    return !matched;
}
