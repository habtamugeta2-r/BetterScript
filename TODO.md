# TODO — prioritized foundation work

Living backlog. Concrete, verified items. See `docs/ARCHITECTURE.md` for the
workspace map and `CHECKER-STATUS.md` for current coverage. Keep the gate
green (`CONTRIBUTING.md`).

Baseline at time of writing: `cargo test --workspace --no-fail-fast` =
**86 passed, 0 failed**; `cargo fmt --all --check` clean; `bs fmt` clean;
`bs test tests/scripts` 7/7; web build 4 artifacts; clippy **`-D warnings` green**.

---

## P0 — correctness / trust blockers

- [x] **TEST-0** Restore compiling baseline. `tests/cli_tests.rs` had drifted off
  `bs_codegen` APIs (`ContractFingerprint.sha256`→`sha256_full`;
  `build_web_bundle(prog,out)`→`build_web_bundle(prog,check,src).write_to_dir`).
  `crates/bs-codegen/src/web.rs` had a corrupted `format!`/string literal block.
- [x] **LANG-1** `query(|v| rel(...))`. `bs-check` bound no `vars` → `N-201`;
  `bs-runtime` `ExprKind::Query` was `R-106`. Now bound + evaluated; output
  verified (`Supported by base: ["pillar","beam","roof"]`).
- [x] **LANG-2** `DatalogEngine.decls` overwrote same-name rules. `BTreeMap<_,
  Vec<RelDef>>` accumulates; transitive closure correct. Regression test added.
- [x] **LANG-3** `F-503` integrity. `label_from_type` ignored `Untrusted`/
  `Validated`/`Trusted`; assigning `str<Untrusted>`→`str<Validated>` now `F-503`.
- [x] **LANG-4** Capability name binding. `Clipboard`, `Pedersen` (+ `Secret`,
  `Tainted` constructors, `rel` names) were not bound → `N-201`. `Pedersen`
  added to `KNOWN_CAPABILITIES`; capability names resolve.
- [x] **LANG-5** `Cap::use_scoped` missing in `bs-runtime`. Restored.
- [x] **LANG-6** `bs_units::Rational::sub` used `self.den * self.den` → wrong
  dimension on rational-exponent unit division (`m^(1/2)/m^(1/3)` gave `m^(1/4)`
  not `m^(1/6)`). Fixed; regression test.
- [x] **LANG-7** `format_float` rounded non-integers to 8dp. Now 10dp
  (`Math.stddev`, `Math.norm`, …). 
- [x] **LINT-1** `clippy::result_large_err` allowed on `betterscript`,
  `bs-syntax`, `bs-check`, `bs-codegen`, `bs-runtime`; safe auto-fixes applied.
- [x] **CLIPPY-D-WARNINGS** `cargo clippy --workspace --all-targets -- -D
  warnings` **green**. Remaining intentional lints allowed narrowly:
  `clippy::should_implement_trait` (`Rational::add/sub/mul/div/neg`, `Div`
  returns `Option`), `clippy::type_complexity`, `clippy::too_many_arguments`,
  `clippy::collapsible_*`. Fixed `field_reassign_with_default`,
  `identical blocks`, `redundant_guard`, doc-list, plus `Rational::sub`.
- [x] **WEB-1** CSS token alias `--bs-<group>-<key>` emitted alongside
  `--<group>-<key>`.
- [x] **REPO-3** `Runtime::install_prelude` dead code allowed (not removed, to
  avoid deleting uncommitted work).
- [x] **DOC-1** rewrote `CHECKER-STATUS.md`, `compiler/README.md`,
  `stdlib/README.md`, `docs/ARCHITECTURE.md`, added `CONTRIBUTING.md`, this
  `TODO.md`; corrected capability counts + `#[path]` + workspace notes.

### Remaining P0

- [x] **CAP-COUNT** `KNOWN_CAPABILITIES=20`; `SPEC.md` §5.1, `docs/authority-and-flow.md`,
  `stdlib/README.md`, `crates/bs-runtime/README.md`, and `CHECKER-STATUS.md`
  reconciled on 20 capabilities (`Security` is a stdlib namespace, not a `uses`
  capability).
- [x] **VERSION** (REL-1) aligned everything to `0.1.0`; CLI `bs --version`
  reports `env!("CARGO_PKG_VERSION")` instead of hardcoded `bs 1.0.0`.
- [x] **CI-1** `.github/workflows/ci.yml` configured with `fmt --check`,
  `clippy -- -D warnings`, `test --workspace`, `bs fmt --check`, `bs test`,
  `bs build` smoke.

---

## REPO-1 — remove / fence dead code & duplicates

- [x] Legacy monolithic `compiler/src/*` files removed; `compiler/src/` now
  contains only `{lib,main,repl,modular}.rs` re-exporting `crates/bs-*`.
- [x] Duplicate built site/PDF/brand/diagram/evidence archives under
  `reference/`, duplicate `docs/syntax-specification.md`, and stale
  `docs/PROJECT-REVIEW.md` cleaned up; `SYNTAX-LIBRARY.md` moved to
  `crates/bs-syntax/README.md`.
- [x] `TypeDefs::lookup_method` (`bs-check`) — wired into `types.rs` for
  struct/enum/trait method resolution (`impl Trait for Type`), plus `std/`
  named/namespace/default imports, `ExprKind::MethodCall` capability checks in
  `authority.rs`, and rational `BinOp::Pow` exponents.
- [x] `DatalogEngine::query` `anchored.query([])` & arity padding — verified.
- [x] `stdlib` (`bs-stdlib`), `bs-util`, `bs-pkg`, and shared `bs-ir::value` /
  `bs-ir::bytecode` promoted into real workspace crates; duplicate SHA-256
  and `Value`/`json` copies removed from `bs-runtime` and `bs-codegen`.

---

## P1 — spec conformance (documented but not implemented)

Tracked in `CHECKER-STATUS.md` §"What is still not implemented". Summary:

- [ ] **Attributes.** ~48 specialized attributes; only a subset honored.
- [ ] **Refinements.** Difference-logic fragment + bounded validators only; no
  **SMT discharge** of general predicates; `@verify(strict)` `T-509` partial.
- [ ] **Ownership.** Polonius-style NLL scaffolding; lens `L-104/L-211`, table
  `O-320`; verify hard cases; `Linear<T>` every-CFG-path.
- [ ] **Fixed-point / decimal storage** types not implemented (rational *units*
  are; `Value::Decimal` exists).
- [ ] **Session types.** Typestate + projection scaffolding; **full multiparty
  endpoint projection** not implemented.
- [ ] **Heterogeneous compute.** `bs-ir` Placement IR + `@diff`; `@cpu/@wasm/
  @gpu/@npu`, `@zk`, `@required/@fallback` not wired in runtime.
- [ ] **Reactivity.** glitch-free engine + transactions + `@history`; verify
  reactive depth. `@durable`, `@sync` consistency, `migrate` partial.
- [ ] **Catalogue i18n** CLDR; `service`/`product` `staleness/budgets` partial.
- [ ] **Evidence ledger.** `proven|validated|assumed`, signed manifests partial;
  not proof-producing.
- [ ] **Capabilities.** `@capability` descriptors, `grant_source`, `@authority`,
  key rotation, `Pinned`, `@checkpoint_floor` partial. `declassify at tier`,
  `C-510`, `C-511`, `F-505`, `attest F-504` verify edge cases. (`E-405`
  reconcile with cap count.)
- [ ] **Concurrency.** structured `start/await/cancel`, `Stream`; verify.

---

## P2 — toolchain / UX

- [x] `bs fmt` supports `.bs` and `.bst` files and directories; `bs run` and `bs check` accept both `.bs` files and `bs.toml` package directories directly. REPL `:*`.
- [x] `docs/*`, `SPEC.md`, `README.md`, `reference/` drift reconciled.
- [ ] No `rustfmt.toml`/`clippy.toml`.

---

## P3 — strategic

- [x] Single pipeline vs. keep both `check_source/run_source` + `modular::*` (`run_source` and `run_tests_in_source` now attach `ModuleResolver` automatically via `runtime_for_file`).
- [x] `stdlib` (`bs-stdlib`), `bs-util`, `bs-pkg`, and shared `bs-ir::value` / `bs-ir::bytecode` promoted into real workspace crates; legacy `compiler/src/*` monolith removed. Per-pass test corpus and conformance hookup of Rust vs `reference/conformance` remain P3 backlog.
- [ ] `Decimal`, exact numerics, ownership/lens depth, reactive depth,
  packaging/release.
