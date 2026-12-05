# BetterScript — Architecture Map

This is an accurate, verified map of what is compiled and how it connects. It is
a description of the tree *as it is*, not the aspirational book in
`reference/`. When it disagrees with prose in `SPEC.md`,
`reference/LANGUAGE-REFERENCE.md`, or `reference/book/`, this file (and the
code) win for **implementation** questions; the book remains the record for
**intended language semantics**.

See also `CHECKER-STATUS.md`, `SYNTAX.md`, `SEMANTICS.md`, `SPEC.md`, and `TODO.md`.

---

## 1. Workspace layout

Cargo **workspace** (`/Cargo.toml`, `resolver = "2"`). Root package
`betterscript` **plus** twelve workspace crates (`crates/*` and `stdlib/`). Dependency direction is acyclic:

```
bs-diagnostics   (no internal deps)      source spans + structured diagnostics + DiagnosticBag
bs-util          (no internal deps)      dependency-free SHA-256 + directory checksums + JSON parser
      ↑
bs-units                                 rational ℚ¹² dimensional unit algebra + Decimal
      ↑
bs-syntax                                layout-sensitive lexer + parser + AST + canonical formatter
      ↑
bs-pkg                                   bs.toml manifests, bs.lock, SemVer solver, registry, vendor/graph
bs-ir                                    BS-Core kernel, desugar, typed Core IR, CFG, codec,
                                         Reactive/Session/Placement IRs, shared Value/RuntimeHost,
                                         bytecode IR + AST-to-bytecode compiler + `.bsc` v4 lowerer (`bs-ir::lower`)
      ↑
bs-stdlib (`stdlib/`)                    13-module standard library + prelude + signature catalog
bs-check                                 orchestrated L1–L4 + domain static checker
      ↑
bs-codegen                               K1–K7 canonical form, proof-carrying manifests,
                                         web (HTML/CSS/JS) compatibility compiler
bs-render                                perceptual color (`oklch`/`oklab`/`display-p3`), layout solver,
                                         display list, SDF/bitmap-glyph software rasterizer (`rasterize_dirty`),
                                         ANSI/text frames
bs-runtime                               capabilities + revocation, glitch-free reactivity,
                                         transactional stores, Datalog, autodiff, boundary validators,
                                         bytecode VM + `.bsc` v4 execution engine & `LiveComponent` (`bsc_vm`)
      ↑
bs-platform                              post-browser multi-capsule host: SHA-256 `ContentStore`,
                                         policy-enforced `ServiceBus` (`F-501`), attenuated `Capsule`s
                                         with hibernate/wake & dirty-rect `PlatformWorkspace`
      ↑
betterscript (root, `compiler/`)         thin facade + `bs` CLI (`bs` binary)
```

Root package `betterscript` (`edition 2021`, no external crates — *dependency
free*). `compiler/src/lib.rs` is a ~95-line facade: it re-exports `bs-*` types
(`pub use bs_syntax::{ast, fmt, lexer, parser, token}`, `pub use bs_check as
checker`, `pub use bs_codegen::{canon, web as web_codegen}`,
`pub use bs_diagnostics as diagnostic`, `pub use bs_units as units`,
`pub use bs_runtime::{autodiff, datalog, runtime as eval, stdlib, value}`) and
adds `pub mod modular`, `pub mod repl`, `runtime_for_file`, plus `check_source`,
`run_source`, `run_source_sandboxed`, `run_tests_in_source`. `compiler/src/main.rs`
is the `bs` CLI. `compiler/src/modular.rs` is the modular pipeline API.

### Only `compiler/src/{lib,main,repl,modular}.rs` exist

`compiler/` is a **thin facade**; `compiler/src/` contains exactly four files
and only those four are compiled. All live implementations (lexer, parser, AST,
formatter, utilities, package manager, checker, IR/bytecode, stdlib,
canonicalizer, evaluator, web codegen, units, diagnostics) live in `crates/bs-*`
and `stdlib/`. `compiler/src/lib.rs` re-exports `bs-*`; names like `checker`,
`eval`, `value`, `canon`, `units`, `diagnostic`, `token`, `fmt`, `ast`, `lexer`,
`parser`, `web_codegen`, `datalog`, `autodiff`, `stdlib` resolve to those
`pub use bs_*::…` re-exports, never to sibling files.

---

## 2. Standard library

`/stdlib` is a real workspace crate (`bs-stdlib` in `stdlib/Cargo.toml`),
depending on `bs-diagnostics`, `bs-units`, `bs-syntax`, `bs-ir`, and `bs-util`.
`bs-runtime` re-exports it (`pub use bs_stdlib as stdlib`) and
`compiler/src/lib.rs` re-exports it as `betterscript::stdlib`. `STDLIB_VERSION`,
`STD_MODULES` (13 `std/…` names), and `catalog::std_catalog` live in `stdlib/`.
Focused modules: `core`, `system`, `math`, `collections`, `authority`, `platform`,
`catalog`, `prelude`. `prelude` registers the capability namespaces + constructors
(`install_prelude`) and `std/…` modules (`load_std_module`); JSON emit/parse live in
`bs_ir::value` / `bs_util::json` and are re-exported by `bs_runtime::json`.

Capability vocabulary (`bs_check::env::KNOWN_CAPABILITIES`, **20** names):
`Clock, Random, Net, Storage, Clipboard, Camera, Microphone, SpatialSensor,
Haptics, Gpu, Npu, Identity, Audit, Files, Process, Deploy, Pedersen, Console,
Fs, Env`. Runtime grants a matching `default_caps` set in
`bs_runtime::Runtime::new`. (`SPEC.md` §5.1 describes a smaller core + extras;
the implementation is a superset.)

---

## 3. Compilation pipeline (live)

```
source .bs/.bst
  → bs-syntax lexer + layout (INDENT/DEDENT, P-101/P-102/P-104) + parser → AST
  → bs-check check_program(prog)                 CheckResult { diagnostics, audit,
        Stage 1 module resolution                  reactive_graph, sessions,
        Stage 2 desugar (bs-ir)                    partition, evidence_ledger }
        Stage 3-4 L1 HM + bidirectional types + L2 units (T-*, T-214, T-271, N-201)
        Stage 5 L3 refinements + difference logic Bellman-Ford + bounded validators (T-47x, T-61x)
        Stage 6 L3+ ownership/linearity/typestate + lens paths (O-301, O-320, T-28x, L-*)
        Stage 7 L4 closed capabilities + monotonic handlers + (C,I) flow (E-4xx, F-5xx, C-5xx)
        Stage 8 domain engines: reactive DAG, Datalog stratification, session
             projection scaffolding, a11y (A-*, V-301), placement partition
  → bs-runtime bytecode VM (`bs-runtime::vm`) or unified `.bsc` v4 VM (`bs-runtime::bsc_vm` + `LiveComponent`)
  → bs-render (perceptual color + layout + SDF/glyph raster + ANSI/text)
  → bs-platform (`ContentStore` + attenuated `Capsule`s + `ServiceBus` + `PlatformWorkspace`)
  → bs-codegen web (optional compatibility target: HTML5 + deterministic CSS + JS + manifest.json)
  → bs-codegen canon K1–K7 + SHA-256 + package manifest
```

`check_source` / `run_source` parse + `check_program`, run `Runtime::eval_program`.
`run_source` rejects if any checker **error** is present. **Runtime semantic
errors are separate** (`BsError` `R-*`, `E-*`, `F-*`, `K-*`, …).

---

## 4. `bs` CLI (`compiler/src/main.rs`)

`bs run|check|build|render|host|bench|test|fmt|fingerprint|audit|doc|eval|tokens|repl`, plus
`--sandbox --allow Cap,...`. `bs build` supports `--emit bsc|web|both|native` (default
`both`, writing portable `<stem>.bsc` alongside compatibility `web_codegen` output;
`--emit bsc` emits pure `.bsc` + `manifest.json`). `bs run`, `bs test`, `bs render`, and
`bs host` execute `.bs` source or compiled `.bsc` binary units directly. `bs fingerprint` uses
`canon::compute_contract_fingerprints` (`ContractFingerprint { name, canonical, sha256_short,
sha256_full, canon_version }`).

---

## 5. Notable invariants in code

- `bs_diagnostics::BsError` is large; `clippy::result_large_err` is `allow`ed
  on `betterscript`, `bs-syntax`, `bs-check`, `bs-codegen`, `bs-runtime`.
- `bs-units::Rational` is exact `num/den` (`i32`, `den>0`, reduced); `Unit.dims`
  is `[Rational; FULL_DIM_COUNT=12]`; dimension subtraction reduces correctly.
- `bs_runtime::value::format_float` prints integers plainly, non-integers to 10
  decimals trimmed; `NaN`/`Infinity`.
- `F-503` integrity uses `bs_ir::tir::IntegLevel` (`Trusted=0 < Validated=1 <
  Untrusted=2`; higher = riskier); `label_from_type` reads `str<Untrusted>` /
  `str<Validated>` / `Secret<_>` / `Tainted` annotations; `SecurityLabel::join`
  takes the riskier axis; `flows_to` requires `<=` on both axes.
- `DatalogEngine` keeps `decls: BTreeMap<String, Vec<RelDef>>` (multiple rules
  per relation accumulate); semi-naive fixpoint; `query(|v| rel(...))` binds
  query vars as output slots; `ExprKind::Query` is checked + evaluated.
- `Runtime::new` calls `crate::stdlib::install_prelude(&global)` once; the
  prelude installs capability namespaces + constructors + `std/json`.

---

## 6. Reference vs. reality

`reference/` is a specification-level archive: `LANGUAGE-REFERENCE.md`
(says "*BetterScript is a specification, not an implementation*"),
`BOOK.md`/`book/`, `AUDIT.md` (audit *of the book*, not the compiler),
`CORPUS-REVIEW.md`, and `conformance/` (independent Python canonicalizers
`canon_a.py`/`canon_b.py` + ownership/effects/labels/glitch/K7 harness;
`python3 -B reference/conformance/run.py` → `verdict: PASS`; **this checks the
*reference*, not the Rust compiler**). The reference suite's own conformance
passes; the Rust compiler does **not** claim full spec conformance. See
`CHECKER-STATUS.md` §"What is still not implemented".
