UNAME_S := $(shell uname -s)

ifeq ($(UNAME_S),Darwin)
  CARGO_CMD ?= cargo build
  UNAME_M := $(shell uname -m)
  ifeq ($(UNAME_M),arm64)
    TARGET = aarch64-apple-darwin
  else
    TARGET = x86_64-apple-darwin
  endif
  LIB_NAME = libconnect_guard.dylib
else
  CARGO_CMD ?= cargo zigbuild
  TARGET = x86_64-unknown-linux-gnu
  LIB_NAME = libconnect_guard.so
endif

BUILD_DIR = target/$(TARGET)/release

.PHONY: all build clean test docker-test usage

all: build

build:
	$(CARGO_CMD) --release --target $(TARGET)
	cp $(BUILD_DIR)/$(LIB_NAME) ./$(LIB_NAME)

clean:
	cargo clean
	rm -f libconnect_guard.so libconnect_guard.dylib

test:
	cargo test --target $(TARGET)

docker-test: build
	docker compose run --rm --build test

usage:
ifeq ($(UNAME_S),Darwin)
	@echo "Usage (macOS):"
	@echo "  CONNECT_GUARD_CONFIG=/path/to/config.yaml DYLD_INSERT_LIBRARIES=./$(LIB_NAME) <command>"
	@echo ""
	@echo "Example:"
	@echo "  CONNECT_GUARD_CONFIG=./config.yaml DYLD_INSERT_LIBRARIES=./$(LIB_NAME) /opt/homebrew/bin/curl https://example.com"
	@echo ""
	@echo "Note: SIP prevents injection into /usr/bin/ binaries. Use Homebrew binaries instead."
else
	@echo "Usage (Linux):"
	@echo "  CONNECT_GUARD_CONFIG=/path/to/config.yaml LD_PRELOAD=./$(LIB_NAME) <command>"
	@echo ""
	@echo "Example:"
	@echo "  CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./$(LIB_NAME) curl https://example.com"
	@echo ""
	@echo "Build on Linux natively:"
	@echo "  make CARGO_CMD='cargo build'"
endif
	@echo ""
	@echo "Docker test (Linux):"
	@echo "  make docker-test"
