#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    uint64_t blocks = parse_uint(argv[1], 1024);
    unsigned char buffer[4096];
    while (blocks--) {
        size_t used = 0;
        while (used < sizeof buffer) {
            size_t n = read_retry(0, buffer + used, sizeof buffer - used);
            if (!n) break;
            used += n;
        }
        if (!used) break;
        write_all(1, buffer, used);
    }
    return 0;
}
