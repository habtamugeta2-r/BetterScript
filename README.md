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

## Modular Architecture (Cargo workspace)

BetterScript is implemented as a **Cargo workspace**. The `betterscript` package
(`bs` CLI + library) depends on a set of small, layered `bs-*` crates under
[`crates/`](crates/):

| Crate | Role |
| --- | --- |
| [`bs-diagnostics`](crates/bs-diagnostics) | Source spans + structured diagnostics + `DiagnosticBag`. |
| [`bs-units`](crates/bs-units) | Rational ℚ¹² dimensional unit & `Decimal` algebra. |
| [`bs-syntax`](crates/bs-syntax) | Layout-sensitive lexer, parser, AST, canonical formatter. |
| [`bs-ir`](crates/bs-ir) | BS-Core kernel, desugaring, typed Core IR, CFG, Reactive/Session/Placement IRs. |
| [`bs-check`](crates/bs-check) | Orchestrated L1–L4 + domain static checker. |
| [`bs-codegen`](crates/bs-codegen) | K1–K7 canonicalization, SHA-256 fingerprints, proof-carrying package manifests, web compiler. |
| [`bs-runtime`](crates/bs-runtime) | **Modular runtime**: values, glitch-free reactivity, capabilities, transactional stores, Datalog, autodiff, boundary validators, evaluator, and a **module/package system**. |

### Modular pipeline (`betterscript::modular`)

```rust
use betterscript::modular::*;

// check on the modular checker
let res = check_source_modular(src)?;

// execute on the modular `bs-runtime`
let value = run_source_modular(src, None, vec![])?;

// execute a whole package (`bs.toml`, vendored deps, `std/`, `.bs`/`.bst`)
let value = run_package_modular("path/to/package")?;

// module graph
let pkg = load_package("path/to/package")?;
let graph = build_module_graph(&pkg, &pkg.entry_path())?;
```

### Module / package system (`bs_runtime::module`)

A package is a directory of `.bs`/`.bst` modules + optional `bs.toml`. See
[`crates/bs-runtime/README.md`](crates/bs-runtime/README.md) for the full
resolution rules (`std/` reserved, `./`, `../`, `.bs`/`.bst`, directory `mod.bs`,
package-name + `[dependencies]` + vendored `packages/`, `N-201`/`N-202`,
`ModuleResolver`, `ModuleGraph`, `build_module_graph`, `Package::find_root`, …).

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

# Post-browser platform (portable .bsc + native render/host)
./target/release/bs build examples/spatial_studio.bs --emit bsc -o out_bsc
./target/release/bs run out_bsc/spatial_studio.bsc
./target/release/bs render examples/spatial_studio.bs -o render_out
./target/release/bs host examples/spatial_studio.bs --text

# Web compatibility target (HTML/CSS/JS)
./target/release/bs build examples/spatial_studio.bs --emit web -o out_web

# Checks, audits, fingerprints, tests
./target/release/bs check examples/spatial_studio.bs
./target/release/bs audit examples/spatial_studio.bs
./target/release/bs fingerprint examples/spatial_studio.bs
./target/release/bs test tests/scripts
./target/release/bs fmt --check examples/*.bs tests/scripts/*.bs
./target/release/bs eval "120m / 12s"
./target/release/bs --sandbox --allow Console run examples/hello.bs
./target/release/bs repl
```

## CLI Reference (`bs`)

| Command | Purpose |
| :--- | :--- |
| `bs run <file.bs\|.bsc\|package> [args]` | Statically check+run `.bs`, run a compiled `.bsc`, or run a package |
| `bs check <file.bs\|package>...` | Run all static checkers (types, units, refinements, ownership, flow, a11y, Datalog, sessions) |
| `bs build <file.bs> [-o dir] [--emit bsc\|web\|both\|native]` | Compile to portable `.bsc` (primary path) and/or web compat (`index.html`/`styles.css`/`app.js`) and/or native bundle |
| `bs render <file.bs\|.bsc> [-o dir]` | Native post-browser render: scene/layout/display list + PPM/ANSI/text artifacts |
| `bs host <file.bs\|.bsc> [-o dir] [--text\|--ansi]` | Run in a sandboxed post-browser capsule and emit/display a frame |
| `bs bench [<file.bs>]` | Benchmark `.bsc` size, startup, capsule sharing, hibernation, dirty repaint |
| `bs test [path]` | Execute `test` and `property` blocks in `.bs` or `.bsc` |
| `bs fmt [--check] <path>...` | Apply or verify zero-config canonical formatting |
| `bs fingerprint <file.bs>` | Emit `K1`–`K7` canonical encodings and SHA-256 digests |
| `bs audit <file.bs>` | Print Authority Map, Sink/Declassification Log, and Boundary Validator Cost Inventory |
| `bs doc <file.bs>` | Extract `###` doc comments and verify return-unit annotations |
| `bs eval <expr>` | Evaluate a single BetterScript expression |
| `bs tokens <file.bs>` | Inspect layout-resolved token stream |
| `bs repl` | Launch interactive REPL (`:help`, `:check`, `:type`, `:state`, `:env`, `:reset`, `:quit`) |

## Repository Layout

| Path | Description |
| :--- | :--- |
| [`Cargo.toml`](Cargo.toml) | Cargo **workspace**: root `betterscript` package (`bs` CLI + facade) + 7 `bs-*` crates under [`crates/`](crates/) + [`stdlib/`](stdlib/). |
| [`crates/`](crates/) | Core compiler & runtime crates: `bs-diagnostics`, `bs-units`, [`bs-syntax`](crates/bs-syntax/README.md), `bs-ir`, `bs-check`, `bs-codegen`, [`bs-runtime`](crates/bs-runtime/README.md). |
| [`compiler/`](compiler/) | `bs` CLI (`main.rs`), library facade (`lib.rs`), package API (`modular.rs`), and interactive REPL (`repl.rs`). See [`compiler/README.md`](compiler/README.md). |
| [`stdlib/`](stdlib/) | Standard library (`std/...`), compiled via `bs-runtime` and re-exported as `betterscript::stdlib`. See [`stdlib/README.md`](stdlib/README.md). |
| [`SYNTAX.md`](SYNTAX.md) | Authoritative surface syntax specification (lexis, layout, EBNF, precedence, UI/DSL syntax, honesty tiers). |
| [`SEMANTICS.md`](SEMANTICS.md) | Normative semantic companion (evaluation model, reactivity, capabilities, flow, Datalog, `@diff`, BS-Core). |
| [`SPEC.md`](SPEC.md) | Concise BetterScript language design specification. |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Verified crate architecture and compilation pipeline map. |
| [`docs/type-system.md`](docs/type-system.md) | Types, dimensional units (`ℚ¹²`), refinements, ownership, and linearity. |
| [`docs/authority-and-flow.md`](docs/authority-and-flow.md) | Capabilities, handlers, delegation, revocation, and `(C, I)` flow lattice. |
| [`docs/reactivity-and-ui.md`](docs/reactivity-and-ui.md) | Reactive transactions, structured concurrency, components, styles, and A11y checks. |
| [`docs/data-and-protocols.md`](docs/data-and-protocols.md) | Stratified Datalog, session protocols, `@diff` autodiff, CLDR catalogues, `K1`–`K7`. |
| [`CHECKER-STATUS.md`](CHECKER-STATUS.md) | Current checker/runtime implementation coverage and known spec gaps. |
| [`reference/`](reference/README.md) | Specification-level book archive (`BOOK.md`, `LANGUAGE-REFERENCE.md`) and standalone Python conformance kit. |
| [`examples/`](examples/) | Runnable `.bs` example scripts, component bundle sample, and `examples/packages/hello_app`. |
| [`tests/`](tests/) | Rust integration suites and BetterScript test suite (`tests/scripts/language_tests.bs`). |
| [`diagrams/`](diagrams/) | Architecture diagrams (SVG). |
| [`brand/`](brand/) | BetterScript visual identity assets (`brand/brand-sheet.html`, SVGs, PNGs). |
