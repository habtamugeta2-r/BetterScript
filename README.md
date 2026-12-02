# BetterScript

**BetterScript** (`.bs` source modules and `.bst` design-token modules) is a unified, statically checked, capability-safe, unit-aware language for scripting and application development. The `bs` compiler and CLI are implemented in dependency-free Rust.

## Core Capabilities

- **Clear layout-sensitive syntax:** 4-space-indented blocks (`:` opens a block), rejected tabs (`P-102`), rejected chained comparisons (`P-104`), string interpolation (`"{expr}"`), raw and byte strings (`r"..."`, `b"..."`), and an idempotent canonical formatter (`bs fmt`).
- **Four-layer static type system:**
  - **Bidirectional core inference** with algebraic data types (`struct`, `enum`, `trait`, `impl`, `Option<T>`, `Result<T, E>`), exhaustive `match` witnesses (`T-260`, `T-262`), and explicit numeric conversion (`T-271`).
  - **Dimensional units (`T-214`)** for length, mass, time, current, temperature, amount, luminosity, information, angle, currency, and UI values (`120m / 12s`, `5m + 20cm`, `9.81m/s^2`, `45deg`).
  - **Refinement constraints and validators (`T-472`)** verified with difference-logic Bellman-Ford analysis and bounded pure validators (`cost:`).
  - **Ownership, borrowing, and linearity (`O-301`, `O-320`)** for affine and linear resources (`Linear<T>`), exclusive `&mut` borrows, and stable reactive `lens` paths.
- **Object capabilities and information flow (`uses`, `handle`, `Audit`):**
  - Explicit effect rows (`uses { Console, Clock, Storage }`), monotonic handler narrowing (`handle ... with:`), capability attenuation and delegation, transitive revocation (`E-403`), and `--sandbox --allow ...` execution.
  - A two-axis `(Confidentiality, Integrity)` security lattice that prevents silent `Secret<T>` leaks (`F-501`) without audited `declassify(...)` (`F-502`).
- **Reactivity, structured concurrency, and web UI:**
  - `state`, `store`, pure memoized `derived`, atomic `transaction:` blocks, post-commit `effect:`, and `@history`.
  - `async fn`, `start(...)`, `await`, `cancel(...)`, and `Stream<T>`.
  - Semantic `component`, `behavior`, `mixin`, `view`, and `style` declarations, plus `.bst` tokens, compile through `bs build` into HTML5, deterministic CSS, JavaScript, and `manifest.json`. Static accessibility checks include `A-101`–`A-112` and `V-301`.
- **Relations, protocols, automatic differentiation, and canonical fingerprints:**
  - Stratified Datalog relations (`rel`), multiparty `session` protocols, dimensional `@diff` and `grad`, `catalogue` localization with CLDR plural rules, and `K1`–`K7` SHA-256 contract fingerprints (`bs fingerprint`).

## Quick Start

```bash
# Build the compiler and CLI binary (target/release/bs)
cargo build --release

# Run the Rust integration and BetterScript test suites
cargo test

# Run example scripts
./target/release/bs run examples/hello.bs
./target/release/bs run examples/units_physics.bs
./target/release/bs run examples/capabilities.bs
./target/release/bs run examples/reactive_pipeline.bs
./target/release/bs run examples/data_script.bs
./target/release/bs run examples/cli_automation.bs
./target/release/bs run examples/security_and_datalog.bs

# Run static checks, security audits, fingerprints, and web builds
./target/release/bs check examples/spatial_studio.bs
./target/release/bs audit examples/spatial_studio.bs
./target/release/bs fingerprint examples/spatial_studio.bs
./target/release/bs build examples/spatial_studio.bs -o out_spatial

# Format, test, evaluate, and start the REPL
./target/release/bs test tests/scripts
./target/release/bs fmt --check examples/*.bs tests/scripts/*.bs
./target/release/bs eval "120m / 12s"
./target/release/bs --sandbox --allow Console run examples/hello.bs
./target/release/bs repl
```

## CLI Reference (`bs`)

| Command | Purpose |
| :--- | :--- |
| `bs run <file.bs> [args]` | Statically check and execute a BetterScript file |
| `bs check <file.bs>` | Run all static checkers (types, units, refinements, ownership, flow, a11y, Datalog, sessions) |
| `bs build <file.bs> [-o dir]` | Compile `component`/`tokens`/`product` definitions into HTML5, CSS, JS, and `manifest.json` |
| `bs test [path]` | Execute `test` and `property` blocks in `.bs` files |
| `bs fmt [--check] <file.bs>` | Apply or verify zero-config canonical formatting |
| `bs fingerprint <file.bs>` | Emit `K1`–`K7` canonical encodings and SHA-256 digests |
| `bs audit <file.bs>` | Print Authority Map, Sink/Declassification Log, and Boundary Validator Cost Inventory |
| `bs doc <file.bs>` | Extract `###` doc comments and verify return-unit annotations |
| `bs eval <expr>` | Evaluate a single BetterScript expression |
| `bs tokens <file.bs>` | Inspect layout-resolved token stream |
| `bs repl` | Launch interactive REPL (`:help`, `:check`, `:type`, `:state`, `:env`, `:reset`, `:quit`) |

## Repository Layout

| Path | Description |
| :--- | :--- |
| [`Cargo.toml`](Cargo.toml) | Single `betterscript` package; `bs` binary; sources live in `compiler/` + `stdlib/` |
| [`compiler/`](compiler/) | Rust compiler: lexer, layout, parser, AST, checker (types/units/refinements/ownership/authority/flow), evaluator, canonicalizer, Datalog, autodiff, web codegen, formatter, REPL, CLI |
| [`stdlib/`](stdlib/) | Recreated standard library (`std/...`), separate from the compiler; compiled in as `crate::stdlib`. See [`stdlib/README.md`](stdlib/README.md) |
| [`SPEC.md`](SPEC.md) | Unified BetterScript language specification |
| [`LANGUAGE-REFERENCE.md`](LANGUAGE-REFERENCE.md) | Generated language reference (syntax + standard-library outline) |
| [`docs/type-system.md`](docs/type-system.md) | Types, 10-dimension units, refinements, ownership, and linearity |
| [`docs/authority-and-flow.md`](docs/authority-and-flow.md) | Capabilities, handlers, delegation, revocation, and `(C, I)` flow lattice |
| [`docs/reactivity-and-ui.md`](docs/reactivity-and-ui.md) | Reactive transactions, structured concurrency, components, styles, and A11y checks |
| [`docs/data-and-protocols.md`](docs/data-and-protocols.md) | Stratified Datalog, session protocols, `@diff` autodiff, CLDR catalogues, `K1`–`K7` |
| [`examples/`](examples/) | Runnable `.bs` example scripts and component bundle sample |
| [`tests/`](tests/) | Rust CLI/compiler integration suite (`tests/cli_tests.rs`) and BetterScript test suite (`tests/scripts/language_tests.bs`) |
| [`diagrams/`](diagrams/) | Architecture diagrams (SVG) |
| [`brand/`](brand/) | BetterScript visual identity assets (`brand/brand-sheet.html`, SVGs, PNGs) |
