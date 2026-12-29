#include "common.h"
struct line { unsigned char *start; size_t length; };
static int compare(struct line a, struct line b) {
    size_t n = a.length < b.length ? a.length : b.length;
    int order = memcmp(a.start, b.start, n);
    return order ? order : (a.length > b.length) - (a.length < b.length);
}
int main(int argc, char **argv) {
    (void)argv;
    require(argc == 1);
    unsigned char input[65537];
    struct line lines[256];
    size_t length = read_bounded(input, 65536), count = 0, start = 0;
    for (size_t i = 0; i <= length; i++) {
        if (i < length && input[i] != '\n') continue;
        if (i == length && start == length) break;
        require(count < 256);
        lines[count++] = (struct line){ input + start, i - start };
        start = i + 1;
    }
    for (size_t end = count; end > 1; end--) {
        for (size_t i = 0; i + 1 < end; i++) {
            if (compare(lines[i], lines[i + 1]) > 0) {
                struct line temporary = lines[i];
                lines[i] = lines[i + 1];
                lines[i + 1] = temporary;
            }
        }
    }
    for (size_t i = 0; i < count; i++) {
        write_all(1, lines[i].start, lines[i].length);
        text("\n");
    }
    return 0;
}
