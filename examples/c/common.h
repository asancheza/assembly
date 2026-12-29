#ifndef ASSEMBLY_C_COMMON_H
#define ASSEMBLY_C_COMMON_H
#define _GNU_SOURCE
#if !defined(__linux__) || !defined(__x86_64__) || !defined(__LP64__)
#error "These comparisons require Linux x86-64, just like the assembly examples."
#endif
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/sysinfo.h>
#include <sys/utsname.h>
#include <time.h>
#include <unistd.h>

extern char **environ;

/* libc's syscall() translates raw negative errno into -1 and sets errno.
 * C startup/return also uses libc; this is not an identical startup trace. */
static inline _Noreturn void report(int status) {
    const char *text = status == 2 ? "assembly: invalid arguments\n"
                                  : "assembly: operation failed\n";
    (void)syscall(SYS_write, 2, text, strlen(text));
    syscall(SYS_exit, status);
    __builtin_unreachable();
}
static inline long checked(long result) {
    if (result < 0) report(1);
    return result;
}
static inline void require(int condition) {
    if (!condition) report(2);
}
static inline size_t read_retry(int fd, void *buffer, size_t count) {
    long n;
    do { n = syscall(SYS_read, fd, buffer, count); }
    while (n < 0 && errno == EINTR);
    return (size_t)checked(n);
}
static inline void write_all(int fd, const void *buffer, size_t count) {
    const unsigned char *p = buffer;
    while (count) {
        long n = syscall(SYS_write, fd, p, count);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) report(1);
        p += n;
        count -= (size_t)n;
    }
}
static inline void text(const char *s) { write_all(1, s, strlen(s)); }
static inline void close_fd(int fd) { checked(syscall(SYS_close, fd)); }
static inline void print_uint(uint64_t value) {
    char buffer[32], *p = buffer + sizeof buffer;
    *--p = '\n';
    do { *--p = (char)('0' + value % 10); value /= 10; } while (value);
    write_all(1, p, (size_t)(buffer + sizeof buffer - p));
}
static inline uint64_t parse_uint(const char *s, uint64_t bound) {
    require(*s != '\0');
    uint64_t value = 0;
    for (; *s; s++) {
        unsigned digit = (unsigned char)*s - '0';
        require(digit <= 9);
        require(value < bound / 10 ||
                (value == bound / 10 && digit <= bound % 10));
        value = value * 10 + digit;
    }
    return value;
}
static inline void copy_stream(int source, int destination) {
    unsigned char buffer[4096];
    size_t n;
    while ((n = read_retry(source, buffer, sizeof buffer)))
        write_all(destination, buffer, n);
}
/* Reserve one extra byte so oversized input is rejected, never truncated. */
static inline size_t read_bounded(unsigned char *buffer, size_t limit) {
    size_t used = 0, n;
    while ((n = read_retry(0, buffer + used, limit + 1 - used))) {
        used += n;
        require(used <= limit);
    }
    return used;
}
#endif
