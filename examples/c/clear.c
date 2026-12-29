#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    text("\033[2J\033[H");
    return 0;
}
