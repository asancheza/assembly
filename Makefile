COMMANDS := echo cat pwd ls grep head tail wc yes true false clear env uname hostname id sleep touch mkdir rmdir rm cp mv tee printenv arch date uptime readlink link chmod stat rev tr cut expand fold basename dirname seq sort uniq hexdump strings readelf cmp xargs dd truncate mkfifo
BINARIES := $(addprefix build/,$(COMMANDS))
C_BINARIES := $(addprefix build/c/,$(COMMANDS))
CFLAGS ?= -std=c11 -O2 -Wall -Wextra -Werror

.PHONY: all c test test-c clean
all: $(BINARIES)
c: $(C_BINARIES)

build:
	mkdir -p build

build/%: examples/%.asm examples/common.inc | build
	nasm -f elf64 -I examples/ $< -o $@.o
	ld -z noexecstack -o $@ $@.o

build/c:
	mkdir -p build/c

build/c/%: examples/c/%.c examples/c/common.h | build/c
	$(CC) $(CFLAGS) $< -o $@

test: all
	python3 tests/examples.py

test-c: all c
	ASSEMBLY_BUILD=build/c python3 tests/examples.py

clean:
	rm -f $(BINARIES) $(addsuffix .o,$(BINARIES)) $(C_BINARIES)
