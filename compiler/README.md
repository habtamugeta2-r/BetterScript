# BetterScript compiler (`betterscript`)

Dependency-free Rust **workspace root crate** `betterscript`, implementing the `bs` CLI and public facade over the `crates/bs-*` modules:

- `src/lib.rs` — public facade re-exporting `bs-*` (`ast`, `fmt`, `lexer`, `parser`, `token`, `checker`, `canon`, `web_codegen`, `diagnostic`, `units`, `autodiff`, `datalog`, `eval`, `stdlib`, `value`) plus `modular`, `repl`, `check_source`, `run_source`, `run_source_sandboxed`, and `run_tests_in_source`.
- `src/main.rs` — `bs` CLI (`run`, `check`, `build`, `test`, `fmt`, `fingerprint`, `audit`, `doc`, `eval`, `tokens`, `repl`, `--sandbox --allow …`).
- `src/modular.rs` — `betterscript::modular` package-aware pipeline API (`load_package`, `build_module_graph`, `run_package_modular`, `*_modular`).
- `src/repl.rs` — interactive REPL.

## Pipeline

`lexer` + layout (`bs-syntax`) → `desugar` (`bs-ir`) → `bs-check` L1–L4 +
domain → `bs-runtime` evaluator **or** `bs-codegen` web → `bs-codegen` K1–K7
SHA-256 canonicalization. **Not a conformance certificate**; see
`../CHECKER-STATUS.md`. Standard library `../stdlib/`, included by `bs-runtime`
via `#[path]`.
