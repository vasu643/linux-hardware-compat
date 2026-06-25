.PHONY: help build build-hwdetectd build-driver-policy build-iso clean test install-deps

HELP_TEXT := "\n\
Next-Generation Linux Hardware Compatibility Platform\n\
\n\
Available targets:\n\
  make help              - Show this help message\n\
  make build             - Build all components\n\
  make build-hwdetectd   - Build hwdetectd daemon (Rust)\n\
  make build-driver-policy - Build driver-policy CLI\n\
  make build-oem-quirks  - Build oem-quirksd daemon\n\
  make build-iso         - Generate bootable ISO\n\
  make test              - Run all tests\n\
  make install-deps      - Install build dependencies\n\
  make clean             - Clean all build artifacts\n\
  make docker-shell      - Open shell in build container\n\
  make docker-build      - Build using Docker\n\"

help:
	@printf $(HELP_TEXT)

# Default target
all: build

build: build-hwdetectd build-driver-policy build-oem-quirks

build-hwdetectd:
	@echo "[*] Building hwdetectd daemon..."
	cd hwdetectd && cargo build --release
	@echo "[✓] hwdetectd built successfully"

build-driver-policy:
	@echo "[*] Building driver-policy-apply CLI..."
	cd driver-policy && cargo build --release
	@echo "[✓] driver-policy-apply built successfully"

build-oem-quirks:
	@echo "[*] Building oem-quirksd daemon..."
	cd oem-quirks && cargo build --release
	@echo "[✓] oem-quirksd built successfully"

test:
	@echo "[*] Running tests..."
	cd hwdetectd && cargo test --release
	cd ../driver-policy && cargo test --release
	cd ../oem-quirks && cargo test --release

install-deps:
	@echo "[*] Installing build dependencies..."
	@command -v dnf >/dev/null 2>&1 && dnf install -y rust cargo rustfmt clippy git libserde-devel libudev-devel || \
	command -v pacman >/dev/null 2>&1 && pacman -S --noconfirm rust git serde udev || \
	echo "Unsupported package manager. Please install: rust, cargo, git, libudev-dev, serde"

clean:
	@echo "[*] Cleaning build artifacts..."
	cd hwdetectd && cargo clean
	cd ../driver-policy && cargo clean
	cd ../oem-quirks && cargo clean
	rm -rf build/output/*.iso
	@echo "[✓] Clean complete"

docker-build:
	@echo "[*] Building in Docker container..."
	docker-compose -f build/docker-compose.yml up --build

docker-shell:
	@echo "[*] Opening shell in build container..."
	docker-compose -f build/docker-compose.yml run --rm builder bash

.PHONY: all help build build-hwdetectd build-driver-policy build-oem-quirks test install-deps clean docker-build docker-shell
