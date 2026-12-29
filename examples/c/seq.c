#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    uint64_t last = parse_uint(argv[1], 1000);
    for (uint64_t i = 1; i <= last; i++) print_uint(i);
    return 0;
}
