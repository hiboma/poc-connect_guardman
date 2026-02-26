CARGO_CMD ?= cargo zigbuild
TARGET = x86_64-unknown-linux-gnu
SO_NAME = libconnect_guard.so
BUILD_DIR = target/$(TARGET)/release

.PHONY: all build clean test docker-test usage

all: build

build:
	$(CARGO_CMD) --release --target $(TARGET)
	cp $(BUILD_DIR)/$(SO_NAME) ./$(SO_NAME)

clean:
	cargo clean
	rm -f $(SO_NAME)

test:
	cargo test --target $(TARGET)

docker-test: build
	docker compose run --rm --build test

usage:
	@echo "Usage:"
	@echo "  CONNECT_GUARD_CONFIG=/path/to/config.yaml LD_PRELOAD=./$(SO_NAME) <command>"
	@echo ""
	@echo "Example:"
	@echo "  CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./$(SO_NAME) curl https://example.com"
	@echo ""
	@echo "Build on Linux natively:"
	@echo "  make CARGO_CMD='cargo build'"
	@echo ""
	@echo "Docker test:"
	@echo "  make docker-test"
