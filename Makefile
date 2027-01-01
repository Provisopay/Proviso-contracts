.PHONY: setup check fmt lint test roadmap build generate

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

# C-03: writes spec/org.v1.json from the built contract.
generate:
	@echo "Not built yet. See C-03 in ROADMAP.md" && exit 1
