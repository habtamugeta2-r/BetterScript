# BetterScript — local verification gate (mirrors CI). `make gate`.
SHELL := /bin/bash
BS := ./target/debug/bs

.PHONY: all gate fmt fmt-check clippy clippy-strict test build release bs-fmt bs-test bs-build

all: gate

# Full green gate (mirrors CI + `gate.sh --strict`). `clippy -D warnings` is clean.
gate: fmt-check clippy-strict test bs-fmt-check bs-test

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets

# Strict lint (gating; `gate` uses this):
clippy-strict:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace --no-fail-fast

build:
	cargo build

release:
	cargo build --release

# BetterScript canonical formatter (separate from `cargo fmt`):
bs-fmt:
	cargo build && $(BS) fmt examples/*.bs tests/scripts/*.bs

bs-fmt-check:
	cargo build && $(BS) fmt --check examples/*.bs tests/scripts/*.bs

bs-test:
	cargo build && $(BS) test tests/scripts

bs-build:
	cargo build && $(BS) build examples/spatial_studio.bs -o out_spatial
