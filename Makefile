COMMANDS := echo cat pwd ls grep head tail wc yes true false clear env uname hostname id sleep touch mkdir rmdir rm cp mv tee printenv arch date uptime readlink link chmod stat rev tr cut expand fold basename dirname seq sort uniq hexdump strings readelf cmp xargs dd truncate mkfifo
BINARIES := $(addprefix build/,$(COMMANDS))

.PHONY: all test clean
all: $(BINARIES)

build:
	mkdir -p build

build/%: examples/%.asm examples/common.inc | build
	nasm -f elf64 -I examples/ $< -o $@.o
	ld -z noexecstack -o $@ $@.o

test: all
	python3 tests/examples.py

clean:
	rm -f $(BINARIES) $(addsuffix .o,$(BINARIES))
