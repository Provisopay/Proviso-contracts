.PHONY: setup check fmt lint test roadmap build wasm generate limits

setup:
	rustup show active-toolchain
	cargo fetch --locked

check: fmt lint test roadmap

fmt:
	cargo fmt --all --check

lint:
	cargo clippy --all-targets --locked -- -D warnings

test:
	cargo test --locked

roadmap:
	python3 scripts/roadmap.py

# Needs the Stellar CLI.
build:
	stellar contract build --locked

# Plain cargo build of the contract for the Wasm VM. No CLI needed.
# soroban-sdk checks for the CLI at build time; the version variable is
# how it is told to skip that check.
WASM = target/wasm32v1-none/release/proviso_org.wasm
wasm:
	STELLAR_CLI_VERSION=30.0.0 cargo build --release --target wasm32v1-none -p proviso-org --locked

# Writes spec/org.v1.json: the contract spec entries read from the built
# Wasm, as JSON. Needs the Stellar CLI. The file is the frozen interface
# (C-03); a difference here after a code change means the interface moved.
generate: wasm
	stellar contract info interface --wasm $(WASM) --output json > spec/org.v1.json

# Measures the largest order against Mainnet limits in the Wasm VM (C-02).
# Without the Wasm file the test still runs natively, without the CPU check.
limits: wasm
	cargo test --locked -p proviso-org --test limits -- --nocapture
