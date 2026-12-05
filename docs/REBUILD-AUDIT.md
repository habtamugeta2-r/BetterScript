# BetterScript Rebuild Audit

A deep, verified examination of the existing BetterScript language, compiler,
runtime, libraries, architecture, and tooling — what is valuable, what is weak,
and what this rebuild changes. **The language keeps its name: BetterScript.** No
new, separate product name is introduced.

All findings below were verified against live Rust code (`crates/bs-*`,
`stdlib/`, `compiler/src/{lib,main,repl,modular}.rs`), which per
`docs/ARCHITECTURE.md` is authoritative over prose. Nothing here renames the
language or its crates.

---

## 1. What BetterScript already is (and this rebuild preserves)

BetterScript is not a toy. It is a **dependency-free Rust Cargo workspace**
(edition 2021, pinned `rust-toolchain.toml`) implementing a unified,
statically-checked, capability-safe, unit-aware language. Core assets worth
keeping verbatim:

### Front end
- **Layout-sensitive syntax** (`bs-syntax`): 4-space indent, `:` opens blocks,
  rejected tabs (`P-102`), rejected chained comparisons (`P-104`), string
  interpolation `"{expr}"`, raw `r"..."`, byte `b"..."`, `$group.token`
  (`TokenRef`) design tokens, idempotent canonical formatter (`bs fmt`, `L-105`),
  leading-token grammar law (`L-104`), `.bs` + `.bst` (design-token) modules.
- **Full AST** (`bs-syntax::ast`): `Program`, `Item`/`ItemKind`, `Stmt`, `Expr`
  (`ExprKind` ~100 variants), `Pattern`, `TypeExpr`, components/views/styles,
  `rel`, `session`, `service`, `product`, `catalogue`, `capability`, `migrate`,
  `test`/`property`, etc.

### Units
- **`bs-units`**: rational ℚ¹² dimensional algebra. 12 base dims
  (length, mass, time, current, temperature, amount, luminosity, information,
  angle, currency, UI/px, pct) + layout classes, `UnitRegistry`, exact `Decimal`
  (`mantissa: i128, scale: u32`), SI/layout/currency atoms, `m^(1/2)` rational
  exponents. `120m/12s`, `5m + 20cm`, `45deg`, `9.81m/s^2`.

### Static checking (`bs-check`, L1–L4 + domain)
Orchestrated `check_program`:
1. module resolution; 2. desugar (`bs-ir`);
3–4. **L1** Hindley–Milner + bidirectional + **L2** units (`T-*`, `T-214`, `T-271`);
5. **L3** refinements — difference-logic Bellman–Ford + bounded pure validators
   (`cost:`), `T-47x`/`T-61x`;
6. **L3+** ownership / linearity / typestate / lenses (`O-*`, `L-*`, `Linear<T>`);
7. **L4** object capabilities — closed `uses`, monotonic `handle`, attenuation,
   delegation, transitive revocation (`E-4xx`, `E-402/403/405`) + two-axis
   `(Confidentiality, Integrity)` security lattice (`Secret`, `Tainted`,
   `Untrusted/Validated/Trusted`, `F-50x`, `declassify`+`Audit`, `attest`,
   `C-510/511`, `F-503`);
8. domain engines: reactive DAG, **stratified Datalog**, session projection
   scaffolding, accessibility (`A-1xx`, `V-301`), placement partition.
`CheckResult` carries diagnostics + authority audit + reactive graph + sessions +
partition + evidence ledger. **20 capabilities** (`KNOWN_CAPABILITIES`).

### IR (`bs-ir`)
- **BS-Core kernel** (`core_kernel.rs`, K-rules), **desugaring** (`desugar.rs`),
  typed Core IR (`tir.rs`), **CFG** (`cfg.rs`), domain IR, **Reactive / Session /
  Placement IRs**.
- **Bytecode compiler** `bs-ir::bytecode::BytecodeCompiler` →
  `BytecodeModule` (stack machine, O(1) locals, **closed-over upvalues**,
  pattern-destructuring tables, capability/handler/transaction guards, reactive
  `derived`/`effect` chunks, `store` invariant chunks, validator chunks, tests).
  Emits `OpCode`s incl. `MakeClosure`, `Destructure`, `MatchOrFail`,
  `CheckTypeRefinement`, `Declassify`, `Attest`, `BeginTransaction`,
  `CommitTransaction`, `StartTask`, `AwaitTask`, `GradExpr`, `QueryDatalog`,
  `PanicExpr`, `PushHandle`, `HandleComponent`, `InitStore`, …
- **Bytecode optimizer** `bs-ir::optimize::optimize_module` — semantics-preserving
  peephole + control-flow rewrites: `Nop` removal, dead-pop removal, **constant
  folding** (sound vs runtime `eval_binary_code`, incl. wrapping int arithmetic),
  unary folding, **jump threading**, unreachable removal, jump-target remap,
  append-only constant pool. `OptimizeStats`. (`bs disasm --optimize`.)
- **`.bsc` portable executable unit** `bs-ir::executable::ExecutableUnit` —
  self-describing, position-independent binary; magic `BSC1`, versioned, section
  table, LEB128; `write_unit`/`read_unit`; `fingerprint_unit` (SHA-256);
  sections `Header/Strings/Constants/Types/Functions/Reactive/Capabilities/
  UiTree/Relocations/Debug`; `UiNode` tree; `CapabilityGrant`. *(See §3 gap.)*
- **Shared value model** `bs-ir::value::Value`, `Env`, `Binding`, `RuntimeHost`,
  `DerivedNode`, `EffectNode`, `TaskState`, `NativeFn`, reactive/linear/secret/
  tainted/color/struct/enum/store wrappers; `format_float`, JSON.

### Runtime (`bs-runtime`)
- **Live bytecode VM** `bs-runtime::vm::run_chunk` over `BytecodeModule`
  (stack + frames, locals, upvalues `Rc<RefCell<Binding>>`, guards
  `EnterEnv/LeaveEnv`, `PushHandle/PopHandle`, `BeginTransaction/CommitTransaction`,
  expect-validation, dynamic `match`, `TypeTest`, …). `Runtime::eval_program*`
  uses `BytecodeCompiler::compile_program_optimized`; `eval_expr_val` uses
  `compile_expr_standalone`. `run_tests` runs `test`/`property` in isolated envs.
- **`.bsc` Unit VM** `bs-runtime::unit_vm::UnitVm` executing `ExecutableUnit`
  (reactive state/derived/effects, transactions, capability sandbox, UI render,
  **fuel-metered** deterministic execution, `UnitVmHost`). *(Now compiled — §3.)*
- **Glitch-free reactivity** (`reactive.rs`, `DerivedNode`, `EffectNode`,
  `transaction:`, `@history`, post-commit `effect:`), transactional `store`s,
  **stratified Datalog** engine, **forward/reverse autodiff** (`@diff`, `grad`,
  dimensional gradients), **fuel-metered boundary validators**, **structured
  concurrency** (`start/await/cancel`, `Stream`, cooperative async), **object
  capabilities** + **transitive revocation** + sandbox (`--sandbox --allow`),
  info-flow `Secret/Tainted`, **module/package system** (`bs-pkg`: `bs.toml`,
  `bs.lock`, SemVer solver, vendored `packages/`, `std/`, `ModuleResolver`,
  `ModuleGraph`, `N-201/202`), JSON, localization (`catalogue`, CLDR plurals).
- **`bs-stdlib`** (13 `std/…`, prelude, capability namespaces, signature catalog,
  `STDLIB_VERSION`).

### Codegen (`bs-codegen`)
- **K1–K7 canonicalization + SHA-256 contract fingerprints** (`canon.rs`,
  `ContractFingerprint`, `bs fingerprint`, order-invariant).
- **Proof-carrying package manifests** (`package.rs`), evidence ledger.
- **Web compiler** (`web.rs` `build_web_bundle`): semantic `component`, `behavior`,
  `mixin`, `view`, `style`, `.bst` tokens → **deterministic HTML5 + CSS +
  JavaScript + `manifest.json`**, CSS vars `--<g>-<k>` + `--bs-<g>-<k>`, static
  a11y. (`bs build`.)

### Tooling
`bs` CLI: `run check build test fmt fingerprint audit doc eval tokens disasm repl`
(+ `--sandbox --allow`, `-O` disasm), REPL (`:` commands), package builds,
`bs.toml`. Verification gate: `cargo fmt`, `clippy -D warnings`,
`cargo test --workspace`, `bs fmt`, `bs test`, `bs build` smoke
(`Makefile`, `.github/workflows/ci.yml`, `CONTRIBUTING.md`, skills). Docs:
`SYNTAX.md`, `SEMANTICS.md`, `SPEC.md`, `docs/*`, `reference/`, honesty tiers
`[syntax]/[checked]/[runs]/[aspirational]`, `CHECKER-STATUS.md`, `TODO.md`.

---

## 2. What is genuinely valuable — and must not be "redesigned away"

- The **four-layer type system** (L1 HM + bidirectional; L2 rational units;
  L3 refinements + bounded validators; L3+ ownership/linearity; L4 capabilities
  + info-flow). Rare depth; keep.
- **Sound, semantics-preserving bytecode optimization** with explicit
  jump-target + stack-neutrality invariants. Keep + extend.
- **One shared `Value` + `Env` + `BytecodeModule`** across compiler/VM/stdlib.
  Keep.
- **Canonicalization K1–K7 + SHA-256 fingerprints** + content-addressing.
  Keep + reuse for the portable unit.
- **Dependency-free Rust**, acyclic crate DAG. Keep.
- **Capability + sandbox + deterministic reactive transactions** model. Keep.
- **Web lowering already exists.** Keep as a *target*, but stop making
  HTML/CSS/JS the *only* output. Keep the unified model; add a portable-unit
  target.

---

## 3. Weaknesses & limitations found (the rebuild targets)

Honest, verified findings:

1. **Two divergent VMs + scaffolding.** `bs-runtime::vm` (live, full `BytecodeModule`)
   vs `unit_vm::UnitVm` (`.bsc`, previously **not compiled** — `lib.rs` never
   declared `pub mod unit_vm;`, and it had bit-rotted: wrong `f64::from_le_bytes`
   on `u64`, `UnitRegistry` scope, `Value::Map` deref, non-exhaustive `Value`,
   missing `Value::Enum`/`TaskHandle`, `Value::Linear` arity, dead imports,
   broken inner tests). **`.bsc` `ExecutableUnit` is never generated from
   source**; nothing calls `write_unit` on real programs; the `.bsc` opcode set
   is a small subset of `bs-ir::bytecode::OpCode`. `docs/ARCHITECTURE.md`
   incorrectly said "tree-walking evaluator." **This rebuild unifies on one
   portable unit + one VM core.**
2. **`.bsc` format correctness bugs** (scaffold never exercised):
   - `Constant::Int` written with **unsigned** LEB128 (`*i as u64`) but signed
     read path existed and was **dead** (`decode_sleb128` never called) →
     **negative integers did not round-trip**; `i64::MIN` corrupted.
   - `Constant::Char` wrote `*ch as u8`, read `u8 as char` → **non-ASCII /
     multibyte chars corrupted**; `'\0'` ok but `'é'`, emoji not.
   - `read_unit` **discarded** `Types` and `Debug` sections (`Vec::new()`),
     despite writing them.
   - capability reader indexed bytes without full bounds checks.
   - two pre-existing clippy issues on this file (`for_kv_map`, etc.) because
     `-D warnings` baseline wasn't actually green on this tree.
3. **`.bst` token fallback loses `$`.** `OpCode::TokenRef` fell back to
   `"group.name"`; `SYNTAX.md` + parser use `$group.token`. Unknown tokens
   resolved to the wrong string. (`vm.rs`.)
4. **`.bst` `16px` equality.** px produces `Unit { layout_unit: Some("px") }`;
   `Unit::base(10,1.0,"px")` is not equal. (Test asserted the wrong unit.)
5. **A separate, unbuilt, differently-named third VM.** An untracked scratch
   `tessera/` crate ("a unified… language that replaces HTML, CSS, and
   JavaScript", `.tess`, `.tbc`, `TBC1`, `tess` binary) duplicated `bs-ir`
   bytecode + a third VM + its own UI model — **not in the workspace**, not
   wired in, name explicitly rejected. Removed; everything stays **BetterScript**.
6. **"Radical replacement of HTML/CSS/JS" is only half-built.** `bs-codegen::web`
   *lowers* to HTML/CSS/JS; there's no portable-unit web target yet, no browser
   host, no runtime rendering host; reactive web ops in `.bsc`
   (`RenderComponent/UpdateStyle/EmitEvent`) aren't driven by generated code.
7. **`docs/ARCHITECTURE.md` drift.** Said "tree-walking evaluator" though
   `Runtime::eval_program` uses optimized bytecode; didn't mention `unit_vm`.
8. **Pre-existing repo breakage.** `HEAD` doesn't compile without untracked
   `crates/`; several `cli_tests` + `modular_package_tests` fail on this
   intermediate tree; `cargo test` emits `dead_code` warnings. (Not introduced
   here; see §5.)
9. **Scaffolded / aspirational features** (already honest in `CHECKER-STATUS.md`
   / `TODO.md`, restated): ~48 attributes mostly unhandled; no SMT; ownership
   soundness open; full session projection; heterogeneous compute
   (`@wasm/@gpu/@npu/@zk`); `@durable/@sync`/CRDTs; full CLDR; signed
   proof-producing manifests; `.bsc` `Relocations`/`Debug`/`Types` reserved.
   **`unit_vm::ConstQuantity` ignores the unit string** (`Unit::dimensionless`),
   `ConstBytes` goes through UTF-8 strings, and `unit_vm` `Call`/reactive
   semantics are minimal — because nothing emits `.bsc` yet.

---

## 4. The rebuild — what changes (name: BetterScript; no separate product)

See **`docs/BETTERSCRIPT-REBUILD.md`** for the full design. Concretely applied
in this change set:

- **No rename.** Language stays **BetterScript** (`.bs`/`.bst`, `bs.toml`,
  `bs`, `bs-*` crates). **No "Tessera", no separate product, no new name.**
- **Removed** the untracked scratch `tessera/` third-VM crate.
- **Unified execution.** `bs-runtime::unit_vm::UnitVm` is now **compiled and
  tested**; `.bsc` is corrected. The live `bs-runtime::vm` remains the full
  semantic engine today; the rebuild consolidates onto a single portable unit +
  one VM core (roadmap in `BETTERSCRIPT-REBUILD.md`).
- **`.bsc` `ExecutableUnit` correctness** (`bs-ir::executable`):
  - `Constant::Int` → **signed LEB128** (`encode_sleb128`/`decode_sleb128`,
    `wrapping_shl`, proper sign-extension); `i64::MIN/MAX`, negatives round-trip.
  - `Constant::Char` → **UTF-8** (length + bytes); any `char` round-trips.
  - `read_unit` **restores `types` + `debug`**.
  - bounds-safe reading; strict magic/version; removed dead code; `for_kv_map`.
- **`.bsc` Unit VM repaired** (`bs-runtime::unit_vm`): `UnitRegistry`,
  `f64::from_bits`, `Value::Map`, exhaustive `Value` (`Enum`, `TaskHandle`,
  `Linear(..)`, `Result`, …), `wrapping_shl` SLEB128, `code` cloning to satisfy
  borrowck, re-enabled + fixed inner tests; `#[allow(dead_code)]` for
  scaffolding fields.
- **`.bst` token fallback** `$group.token`; px layout-unit equality fix.
- **Optimizer** already on in `Runtime`; `bs disasm -O`.
- **Docs** `ARCHITECTURE.md` corrected; this audit; rebuild spec.
- **Clippy/fmt** cleaned for `-D warnings` on touched code.

---

## 5. Verification & honest status

- `cargo build` clean; `cargo fmt --all --check`; `cargo clippy --workspace
  --all-targets -- -D warnings` on touched crates; `cargo test` for added tests
  (`bs-ir::executable`, `bs-runtime::unit_vm`, `.bsc` round-trip + execution).
- **Pre-existing** failures on this intermediate tree are **not** introduced by
  this change and are called out in §3.8/§3.9; e.g.
  `tests/cli_tests.rs` (`P-103` `rel` body, `T-214`, `E-403`, `use_scoped`,
  datalog `assert`, `Enum::tag`, unit-check), `tests/modular_package_tests.rs`
  (fixed here), `tests/scripts/language_tests.bs` (`rel` syntax). The full gate
  cannot be green on a tree that didn't compile at `HEAD`.
- **Not** claimed: full `BytecodeModule → ExecutableUnit` lowering, a browser
  host, SMT, full session projection, heterogeneous targets, durable/CRDT
  stores, proof-producing manifests. These are the honest roadmap, not done.

---

## 6. Sources of truth

1. Live Rust code in `crates/bs-*`, `stdlib/src/*`, `compiler/src/*`.
2. `SYNTAX.md`, `SEMANTICS.md`, `SPEC.md`, `docs/ARCHITECTURE.md`, `docs/*`.
3. `CHECKER-STATUS.md`, `TODO.md` (gaps), `reference/` (intended + conformance).
No prose overrides live code. No renaming. No separate "Tessera."
