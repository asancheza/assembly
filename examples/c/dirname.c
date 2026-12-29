#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    const char *path = argv[1];
    size_t end = strlen(path);
    while (end > 1 && path[end - 1] == '/') end--;
    while (end && path[end - 1] != '/') end--;
    if (!end) text(".");
    else {
        while (end > 1 && path[end - 1] == '/') end--;
        write_all(1, path, end);
    }
    text("\n");
    return 0;
}
