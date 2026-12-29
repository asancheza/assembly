#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char buffer[4096];
    size_t n;
    while ((n = read_retry(0, buffer, sizeof buffer))) {
        for (size_t i = 0; i < n; i++)
            if (buffer[i] >= 'a' && buffer[i] <= 'z') buffer[i] -= 32;
        write_all(1, buffer, n);
    }
    return 0;
}
