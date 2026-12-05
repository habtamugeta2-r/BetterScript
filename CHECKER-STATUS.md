# Static checker — implementation status

**This is a specification-driven implementation, not a conformance
certificate.** It tracks `SPEC.md` + `reference/LANGUAGE-REFERENCE.md`, but the
full spec is aspirational; see §"What is still not implemented". The reference
*book*'s own claim "BetterScript is a specification, not an implementation"
refers to the book; this repository **does** ship a compiler + runtime.

## Ground truth (verified)

- `cargo build --workspace` / `cargo build --release`: **pass**.
- `cargo test --workspace --no-fail-fast`: **all tests pass** (`bs-*` crates +
  `betterscript` root + `tests/*.rs`); `bs test tests/scripts`: 7/7.
- `cargo fmt --all --check`: clean. `bs fmt` on `examples/`+`tests/scripts/`:
  clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: **green**;
  `clippy::result_large_err` `allow`ed; intentional lints narrowly `allow`ed.
  See `TODO.md` LINT-1.
- `python3 reference/conformance/run.py`: `verdict: PASS` — but that checks the
  **reference** `canon_a.py`/`canon_b.py`, not this Rust compiler.

## Live code layout

The checker is **`crates/bs-check`** (`src/types.rs`, `domain.rs`, `refinement.rs`,
`ownership.rs`, `authority.rs`, `env.rs`, `resolve.rs`), runtime is
**`crates/bs-runtime`**, units **`crates/bs-units`**, syntax
**`crates/bs-syntax`**, IR **`crates/bs-ir`**, and codegen/canon
**`crates/bs-codegen`**. `compiler/src/lib.rs` re-exports `bs-*`
(`pub use bs_check as checker;` …). See `docs/ARCHITECTURE.md`.

## Pipeline (orchestrated in `bs_check::check_program`)

Stage 1 module resolution; 2 desugar (`bs-ir`); 3-4 **L1** HM + bidirectional +
**L2** units; 5 **L3** refinements (difference-logic Bellman-Ford + bounded
validators); 6 **L3+** ownership/linearity/typestate + lenses; 7 **L4** closed
capabilities + monotonic handlers + `(Confidentiality, Integrity)` flow;
8 domain engines (reactive DAG, **Datalog stratification**, session projection
scaffolding, a11y, placement). `CheckResult` carries diagnostics + audit +
reactive graph + sessions + partition + evidence ledger.

## Capability vocabulary

`bs_check::env::KNOWN_CAPABILITIES` has **20** names: `Clock, Random, Net,
Storage, Clipboard, Camera, Microphone, SpatialSensor, Haptics, Gpu, Npu,
Identity, Audit, Files, Process, Deploy, Pedersen, Console, Fs, Env`. Unknown
capabilities in `uses` are rejected `E-405`. Capability **namespaces resolve**
(`Clipboard`, `Pedersen`, …). Runtime grants a matching `default_caps`.
(`SPEC.md` §5.1 documents a smaller core + extras; `Pedersen` is extra; see
`TODO.md` CAP-COUNT.) Capability constructors `Secret(…)`, `Tainted(…)` resolve.

## Information flow `(Confidentiality, Integrity)`

`Public < Internal < Secret`; `Untrusted < Validated < Trusted` per spec, in code
`IntegLevel { Trusted=0, Validated=1, Untrusted=2 }` (higher = riskier; `join`
max, `flows_to` `<=`). `label_from_type` reads `Secret<T>`, `Tainted`, and
label args `str<Untrusted>`/`str<Validated>`/`str<Trusted>`/`<Internal>`.
`F-501` (Secret→public sink), `F-502` (declassify needs `Audit` + non-empty
`why:`; legacy `reason:` also accepted at runtime), `F-503` (integrity drop /
missing `why:`), `F-504` `attest`, `F-505` sanitizers, `C-510`, `C-511`.
`declassify` without `Audit` → `F-502`. See `docs/authority-and-flow.md`.

## Notable verified behavior (recently fixed)

- `ExprKind::Query` (`query(|v| rel(...))`): `bs-check` binds `vars`; runtime
  binds output slots; `DatalogEngine` accumulates **multiple rules per relation**
  (`BTreeMap<String, Vec<RelDef>>`); transitive closure correct.
- `Cap::use_scoped`, `Cap::attenuate/delegate/revoke`, transitive revocation
  `E-403`, monotonic `handle` `E-402`.
- `bs_units::Rational::sub` denominator correct (`self.den * rhs.den`); rational
  unit exponents `m^(1/2)`, `m^(2/3)`, `m^(-1/2)`; `Unit.dims` `[Rational;12]`.
- `format_float`: integers plain; non-integers 10dp trimmed; `NaN`/`Infinity`.
- Web codegen emits deterministic CSS `--<group>-<key>` **and** `--bs-<group>-<key>`.
- `ContractFingerprint { name, canonical, sha256_short, sha256_full,
  canon_version }`; K2 dims (`length/time`, `m/s` canonical *source* unit is
  separate; fingerprint uses K2 names per `reference/conformance/canon_a.py`).

## What is still not implemented

Spec-level but not (fully) built — see `TODO.md` P1:

- **most of the ~48 specialized attributes**; **static SMT validator synthesis**
  from general predicates (difference-logic + bounded runtime validators only;
  `@verify(strict)` `T-509` partial; `@verify(exempt)` `X-442`);
- **fixed-point/decimal storage types** (rational *units* and `Decimal` arithmetic
  are implemented; storage/fixed-point schema options remain partial);
  **full session endpoint projection** (typestate + projection scaffolding only);
- **heterogeneous compute** `@cpu/@wasm/@gpu/@npu/@required/@fallback`, `@zk`,
  `ZkProof`, placement mostly not wired in runtime; `@durable`, `@sync`
  consistency, `migrate`, full `@history`, CRDTs, local-first durability partial;
- **CLDR** catalogue depth, `service`/`product` `staleness/budgets`, **signed
  manifests / proof-producing evidence** partial; **`@capability` descriptors**
  `grant_source`/`@authority`/key rotation/`Pinned`/`@checkpoint_floor` partial;
- reactive/ownership/session **soundness open problems** per `SPEC.md` +
  `reference/book` (Ch. 53+); **not** a conformance certificate.

## Standard library

`stdlib/` (not a workspace crate) included by `bs-runtime` via `#[path =
"../../../stdlib/src/lib.rs"] pub mod stdlib;`, re-exported `betterscript::stdlib`.
`STDLIB_VERSION`, 13 `std/…` `STD_MODULES`, `install_prelude`, `load_std_module`.
Focused modules `core/system/math/collections/authority/platform/prelude`.
`modules.rs` no longer exists; `json.rs` no longer exists (`std/json` uses
`bs_runtime::json`). See `stdlib/README.md`.
