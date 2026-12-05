# bs-runtime

The **modular BetterScript runtime**. This crate is the execution layer of the
BetterScript toolchain. It depends on [`bs-diagnostics`](../bs-diagnostics),
[`bs-units`](../bs-units), [`bs-syntax`](../bs-syntax), [`bs-util`](../bs-util),
[`bs-ir`](../bs-ir) (shared `Value`/`Env`/`RuntimeHost`), and [`bs-stdlib`](../../stdlib)
(native modules), without depending on `bs-check` or `bs-codegen`.

## Architecture

```
bs-diagnostics  ← source spans + structured diagnostics
bs-util         ← SHA-256 hashing + JSON utilities
      ↑
bs-units        ← rational ℚ¹² dimensional unit & Decimal algebra
      ↑
bs-syntax       ← layout-sensitive lexer, parser, AST, formatter
      ↑
bs-ir           ← BS-Core, desugar, TIR, shared Value/RuntimeHost, bytecode
      ↑
bs-stdlib       ← native std/... modules + static catalog
      ↑
bs-runtime      ← reactivity, capabilities, stores, Datalog, autodiff,
                  boundary validators, evaluator, module/package system   ← this crate
```

## Modules

| Module | Contents |
| --- | --- |
| `value` | Re-exports `bs_ir::value`: deterministic `Value`, `Env`, `Binding`, `CapToken`, `RevocationSet`, `StoreData`, `DerivedNode`, `EffectNode`, `AuditRecord`, `FieldInfo`, `VariantInfo`, `NativeCallback`, `RuntimeHost`, `to_json_string`, `format_float`. |
| `reactive` | `ReactiveEngine`: glitch-free topological reactive evaluation with value-equality cut-off, transaction depth, dirty signals, read tracking. |
| `validator` | `ValidatorRegistry`, `RefinementDef`, `ValidatorDef`, `decode_atomic` (R14 atomic bounded frame decoder), `refinement_failed_error`. |
| `datalog` | `DatalogEngine`: stratified semi-naive Datalog with monotone aggregates, materialized relations, fixpoint. |
| `autodiff` | `compute_gradient`, `Dual`: forward-mode automatic differentiation with exact `ℚ¹²` rational units. |
| `canon`, `json` | Re-export `bs_util::hash` SHA-256 helpers and `bs_ir::value` JSON parse/stringify helpers. |
| `runtime` | `Runtime`: tree-walking evaluator + `TestReport` + `RuntimeHost` impl. |
| `module` | **Modular package system**: `Package`, `PackageManifest`, `PackageDependency`, `ModuleResolver`, `ResolvedModule`, `ModuleGraph`, `ModuleInfo`, `ModuleEdge`, `ImportEdgeKind`, `build_module_graph`, `parse_manifest`, `STD_PREFIX`, `MANIFEST_FILE`, … |

## The `Runtime` evaluator

```rust
use std::path::PathBuf;
use bs_runtime::runtime::Runtime;
use bs_syntax::parser::Parser;

let prog = Parser::parse_source("let x = 1 + 2\nprintln(\"hi\")")?;
let mut rt = Runtime::new(PathBuf::from("."));
let value = rt.eval_program(&prog, /* run_main = */ true)?;
```

The evaluator implements:

- **Values & environments**: `Value`, lexical scoping with `Rc<RefCell<Env>>`, affine/linear `Linear`, `Secret`, `Tainted`, `Struct` typestates, `Enum`, `Option`, `Result`, `Store`, `Task`, `Cap`, `Closure`, `NativeFn`, `Module`.
- **Reactivity**: `state` + `derived` + `effect` + atomic `transaction:`, glitch-free dirty propagation, value-equality cut-off, cycle rejection (`R-601`), no effects in `derived` (`R-602`).
- **Capabilities**: the closed 20-capability vocabulary; `uses` rows; `handle C with …` substitution with **monotonic narrowing** (`E-402`); `CapToken.attenuate`, `delegate`, `revoke`; transitive **revocation** (`E-403`); audit log; `declassify` + `attest` with `Audit`.
- **Stores**: transactional `StoreData`, key indexing, `insert`/`get`/`remove`/`values`, invariants with rollback, `@history` undo/redo, `on remove: cascade`, `@sync`-aware discipline checks done statically.
- **Refinements**: runtime boundary validation (`T-241`), `expect_validation_error`, `validator` with `cost:` fuel budget (`K-503`), atomic bounded frame decoding.
- **Datalog**: `rel` registration, fact assertion, stratified semi-naive evaluation, `query`.
- **Concurrency**: `async`, `start`, `await`, `await_or_cancelled`, structured `Stream`, cancellation as a value (`Task`).
- **`@diff`**: `grad` via forward-mode `Dual` arithmetic with dimensional units.
- **Modules**: `std/…`, relative, `.bs`/`.bst`, circular-import rejection (`N-202`), unknown module (`N-201`), export filtering.
- **Sandboxing**: `set_sandbox_caps`, capability grant sets, captured output.

## The modular package system (`module`)

A **package** is a directory containing `.bs` / `.bst` modules and an optional
`bs.toml` manifest:

```toml
name = "myapp"
version = "0.1.0"
entry = "main.bs"
source_dir = "src"
license = "Apache-2.0"

[dependencies]
helper = { path = "../helper" }
```

```rust
use bs_runtime::module::{Package, ModuleResolver};

let pkg = Package::load("path/to/myapp")?;
let root = Package::find_root("path/to/myapp/src/main.bs"); // walk up for bs.toml
let resolver = ModuleResolver::new(pkg);
let resolved = resolver.resolve("helper", /* from = */ None)?; // package-name resolution
```

### Resolution rules

1. `std/...` is reserved for the compiled-in standard library; it cannot be shadowed.
2. `./x`, `../x`, `/x` resolve against the importing module.
3. `.bs` / `.bst` extensions are added when omitted; explicit extensions are honoured.
4. Bare package names resolve against declared `[dependencies]` (`path`), then vendored
   `<root>/packages/<name>`, then workspace `packages/<name>`.
5. Directory modules resolve to `mod.bs`, or `<dir>.bs` beside a `<dir>` directory.
6. Circular imports → `N-202`; unknown modules → `N-201`.

### Attaching a resolver to the runtime

```rust
let rt = Runtime::new(src_dir).with_resolver(resolver);
```

The runtime's `load_import` uses the resolver for package-aware imports, caches
loaded modules, filters exports, and detects cycles.

### Building a module graph

```rust
use bs_runtime::module::build_module_graph;

let graph = build_module_graph(&resolver, &root_module, &parse_imports)?;
// graph.modules : BTreeMap<String, ModuleInfo>
// graph.order   : topological order (dependencies first)
```

## Relationship to `betterscript`

The top-level `betterscript` crate re-exports this runtime and package API via
`betterscript::modular` as well as `betterscript::{check_source, run_source,
run_source_sandboxed, run_tests_in_source, stdlib}`.
