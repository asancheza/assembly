#include "common.h"
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    for (char **entry = environ; *entry; entry++) { text(*entry); text("\n"); }
    return 0;
}
