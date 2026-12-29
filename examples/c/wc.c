#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char buffer[4096];
    uint64_t total = 0;
    size_t n;
    while ((n = read_retry(0, buffer, sizeof buffer))) {
        if (UINT64_MAX - total < n) report(1);
        total += n;
    }
    print_uint(total);
    return 0;
}
