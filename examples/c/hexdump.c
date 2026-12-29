#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    const char digits[] = "0123456789abcdef";
    unsigned char input[4096];
    char row[48];
    size_t n, used = 0;
    while ((n = read_retry(0, input, sizeof input))) {
        for (size_t i = 0; i < n; i++) {
            row[used++] = digits[input[i] >> 4];
            row[used++] = digits[input[i] & 15];
            row[used++] = ' ';
            if (used == sizeof row) {
                row[used - 1] = '\n';
                write_all(1, row, used);
                used = 0;
            }
        }
    }
    if (used) { row[used - 1] = '\n'; write_all(1, row, used); }
    return 0;
}
