#include "common.h"
int main(int argc, char **argv) {
    require(argc <= 2);
    for (;;) { text(argc == 2 ? argv[1] : "y"); text("\n"); }
}
