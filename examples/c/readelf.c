#include "common.h"
#include <elf.h>
int main(int argc, char **argv) {
    require(argc == 2);
    int fd = (int)checked(syscall(SYS_open, argv[1], O_RDONLY, 0));
    Elf64_Ehdr header;
    size_t used = 0;
    while (used < sizeof header) {
        size_t n = read_retry(fd, (unsigned char *)&header + used, sizeof header - used);
        require(n != 0);
        used += n;
    }
    require(!memcmp(header.e_ident, ELFMAG, SELFMAG));
    require(header.e_ident[EI_CLASS] == ELFCLASS64 &&
            header.e_ident[EI_DATA] == ELFDATA2LSB &&
            header.e_ident[EI_VERSION] == EV_CURRENT &&
            header.e_machine == EM_X86_64 && header.e_version == EV_CURRENT &&
            header.e_ehsize == 64);
    close_fd(fd);
    text("Type: "); print_uint(header.e_type);
    text("Entry: "); print_uint(header.e_entry);
    text("Program headers: "); print_uint(header.e_phnum);
    return 0;
}
