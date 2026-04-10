# TPCPU project Makefile
# Run 'make build' to compile, 'make install' to deploy to Phobos

CC         = tpcpu-cc
TARGET     = phobos
SRCS       = main.c
PHOBOS_BIN = $(shell $(CC) --phobos-bin-path)

.PHONY: build install phobos clean

build:
	$(CC) build $(SRCS) --target $(TARGET)

install: build
	cp main.bin $(PHOBOS_BIN)/donut
	@echo ""
	@echo "  Installed. Now run:  make phobos"
	@echo "  Then type 'donut' in the Phobos shell."
	@echo ""

phobos:
	$(CC) phobos

clean:
	rm -f *.bin
	rm -rf .tpcpu
