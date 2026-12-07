BINARY      := todaybridge-bot
RELEASE_DIR := target/release

.PHONY: all build run release start check fmt clean size

all: build
build:   ; cargo build
run:     ; cargo run --release -- run
release: ; cargo build --release
start:   release ; ./$(RELEASE_DIR)/$(BINARY) run
check:   ; cargo test --release
fmt:     ; cargo fmt
clean:   ; cargo clean
size:    release ; @ls -lh $(RELEASE_DIR)/$(BINARY) | awk '{print "Binary size:", $$5}'
