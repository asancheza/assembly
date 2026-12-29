#include "common.h"
int main(int argc, char **argv) {
    require(argc == 2);
    const char *path = argv[1];
    size_t end = strlen(path), start;
    while (end > 1 && path[end - 1] == '/') end--;
    start = end;
    if (end == 1 && path[0] == '/') start = 0;
    else while (start && path[start - 1] != '/') start--;
    write_all(1, path + start, end - start);
    text("\n");
    return 0;
}
