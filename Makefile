.PHONY: all build build-cli build-tui build-gui test clean install help

# Default target
all: build

# Build all components
build:
	@echo "🔨 Building all components..."
	cargo build --release --workspace

# Build CLI only
build-cli:
	@echo "🔨 Building CLI..."
	cargo build --release -p rcompress-cli

# Build TUI only
build-tui:
	@echo "🔨 Building TUI..."
	cargo build --release -p rcompress-tui

# Build GUI only
build-gui:
	@echo "🔨 Building GUI..."
	pnpm install
	pnpm tauri build

# Run tests
test:
	@echo "🧪 Running tests..."
	cargo test --workspace
	@echo ""
	@echo "🧪 Running integration tests..."
	./test.sh

# Clean build artifacts
clean:
	@echo "🧹 Cleaning..."
	cargo clean
	rm -rf test_output test_media/*.webp test_media/*-compressed.*

# Install binaries to ~/.local/bin
install: build
	@echo "📦 Installing binaries..."
	mkdir -p ~/.local/bin
	cp target/release/rcompress ~/.local/bin/
	cp target/release/rcompress-tui ~/.local/bin/
	@echo "✅ Installed to ~/.local/bin"
	@echo "   Make sure ~/.local/bin is in your PATH"

# Development mode
dev-cli:
	cargo run -p rcompress-cli -- --help

dev-tui:
	cargo run -p rcompress-tui

dev-gui:
	pnpm tauri dev

# Check code
check:
	cargo check --workspace
	cargo clippy --workspace

# Format code
fmt:
	cargo fmt --all

# Show help
help:
	@echo "RCompress Makefile"
	@echo ""
	@echo "Targets:"
	@echo "  make build       - Build all components (release)"
	@echo "  make build-cli   - Build CLI only"
	@echo "  make build-tui   - Build TUI only"
	@echo "  make build-gui   - Build GUI only"
	@echo "  make test        - Run all tests"
	@echo "  make clean       - Clean build artifacts"
	@echo "  make install     - Install binaries to ~/.local/bin"
	@echo "  make dev-cli     - Run CLI in dev mode"
	@echo "  make dev-tui     - Run TUI in dev mode"
	@echo "  make dev-gui     - Run GUI in dev mode"
	@echo "  make check       - Check code (clippy)"
	@echo "  make fmt         - Format code"
	@echo "  make help        - Show this help"
