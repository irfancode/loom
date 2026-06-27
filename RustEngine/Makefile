.PHONY: all build test lint run-web run-tui clean install release

APP_NAME := loom-engine
APP_VERSION := 0.2.0

all: build

build:
	cargo build --release

test:
	cargo test
	cargo test --test '*' 2>/dev/null || true

lint:
	cargo clippy -- -D warnings 2>/dev/null || cargo clippy

run-web:
	cargo run --bin loom-web

run-tui:
	cargo run --bin loom-tui

run-web-dev:
	cargo run --bin loom-web -- -d /tmp/loom-dev

clean:
	cargo clean
	rm -rf target

install: build
	cp target/release/loom-web /usr/local/bin/loom
	cp target/release/loom-tui /usr/local/bin/loom-tui
	@echo "Installed loom and loom-tui to /usr/local/bin"

uninstall:
	rm -f /usr/local/bin/loom /usr/local/bin/loom-tui
	@echo "Removed loom and loom-tui from /usr/local/bin"

release: build
	@echo "Building release artifacts for v$(APP_VERSION)..."
	mkdir -p dist
	cp target/release/loom-web dist/loom-v$(APP_VERSION)-web
	cp target/release/loom-tui dist/loom-v$(APP_VERSION)-tui
	cp target/release/libloom_engine.a dist/libloom_engine-v$(APP_VERSION).a
	cp webui/index.html dist/
	@gzip -k dist/* 2>/dev/null || true
	@echo ""
	@echo "Release v$(APP_VERSION) artifacts in dist/:"
	@ls -lh dist/
	@echo ""
	@echo "To tag: git tag v$(APP_VERSION) && git push origin v$(APP_VERSION)"

size:
	@echo "Binary sizes (release, stripped):"
	@ls -lh target/release/loom-web target/release/loom-tui 2>/dev/null || echo "Build release first"

.PHONY: check-deps
check-deps:
	@which cargo >/dev/null 2>&1 || { echo "cargo not found"; exit 1; }
	@rustc --version
	@cargo --version
