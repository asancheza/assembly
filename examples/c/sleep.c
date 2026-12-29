#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    struct timespec request = { .tv_sec = (time_t)parse_uint(argv[1], 86400) };
    struct timespec remaining;
    while (syscall(SYS_nanosleep, &request, &remaining) < 0) {
        if (errno != EINTR) report(1);
        request = remaining;
    }
    return 0;
}
