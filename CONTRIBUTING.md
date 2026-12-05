# Contributing to BetterScript

## Toolchain

- **Rust**, edition 2021. The repo builds **with no external crates**.
- Pinned via `rust-toolchain.toml` (Rust `1.100.0` + `rustfmt`/`clippy`); recent stable works.

## Gate (run before every commit)

```bash
# or simply: `make gate`, or the bundled script:
#   bash .agents/skills/betterscript-verification-gate/scripts/gate.sh --strict
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast             # Rust tests across the workspace
cargo run --bin bs -- fmt --check examples/*.bs tests/scripts/*.bs
cargo run --bin bs -- test tests/scripts          # BetterScript suite
cargo run --bin bs -- build examples/spatial_studio.bs -o /tmp/out   # web smoke
```

Formatting has two layers and they are different tools:

- `cargo fmt` — Rust (`rustfmt`).
- `bs fmt` — BetterScript canonical formatter (`cargo run --bin bs -- fmt …`).

`cargo fmt --all` then `bs fmt` on the corpus restores a green baseline.

## Architecture

See `docs/ARCHITECTURE.md`. The live compiler is the `bs-*` crates; **only
`compiler/src/{lib,main,repl,modular}.rs` exist** in `compiler/`, and only those
four are compiled. The standard library is `/stdlib`, included by `bs-runtime`
via `#[path]`.

## Style

Match surrounding code. `clippy::result_large_err` is `allow`ed workspace-wide
for the big `BsError`. Keep diagnostics structured (`BsError` + `DiagnosticBag`,
stable `X-NNN` codes). Add a regression test for any behavior change.

## Secrets / safety

No ambient authority. Never commit secrets. `Secret<T>` cannot reach public
sinks without audited `declassify`.
