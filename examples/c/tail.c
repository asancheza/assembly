#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char buffer[65537];
    size_t length = read_bounded(buffer, 65536), start = 0;
    size_t i = length;
    if (i && buffer[i - 1] == '\n') i--;
    unsigned remaining = 10;
    while (i) {
        if (buffer[--i] == '\n' && !--remaining) { start = i + 1; break; }
    }
    write_all(1, buffer + start, length - start);
    return 0;
}
