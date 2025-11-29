.PHONY: help build run run-debug clean test check fmt lint install release dev

# Default target
help:
	@echo "Available targets:"
	@echo "  make build     - Build the project in debug mode"
	@echo "  make run       - Run the application (release mode)"
	@echo "  make run-debug - Run the application (debug mode)"
	@echo "  make release   - Build optimized release binary"
	@echo "  make clean    - Remove build artifacts"
	@echo "  make test     - Run tests"
	@echo "  make check    - Run cargo check"
	@echo "  make fmt      - Format code with rustfmt"
	@echo "  make lint     - Run clippy linter"
	@echo "  make install  - Install the binary to ~/.cargo/bin"
	@echo "  make dev      - Format, check, and run"

# Build the project in debug mode
build:
	cargo build

# Run the application in release mode
run:
	cargo run --release

# Run the application in debug mode
run-debug:
	cargo run

# Build optimized release binary
release:
	cargo build --release
	@echo "Release binary: target/release/money_tui"

# Remove build artifacts
clean:
	cargo clean

# Run tests
test:
	cargo test

# Run cargo check (fast compile check)
check:
	cargo check

# Format code with rustfmt
fmt:
	cargo fmt

# Run clippy linter
lint:
	cargo clippy -- -D warnings

# Install the binary to ~/.cargo/bin
install:
	cargo install --path .

# Development workflow: format, check, and run
dev: fmt check run
