#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char input[4096], prefix[4];
    size_t n, run = 0;
    while ((n = read_retry(0, input, sizeof input))) {
        for (size_t i = 0; i < n; i++) {
            unsigned char byte = input[i];
            if (byte < 32 || byte > 126) {
                if (run == 4) text("\n");
                run = 0;
            } else if (run < 4) {
                prefix[run++] = byte;
                if (run == 4) write_all(1, prefix, 4);
            } else write_all(1, &input[i], 1);
        }
    }
    if (run == 4) text("\n");
    return 0;
}
