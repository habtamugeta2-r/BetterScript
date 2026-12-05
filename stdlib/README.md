# BetterScript standard library

This directory is the workspace crate `bs-stdlib` (`stdlib/Cargo.toml`), intentionally kept separate from `compiler/` and `bs-check`. It depends on `bs-diagnostics`, `bs-units`, `bs-syntax`, `bs-ir`, and `bs-util`, and is re-exported by `bs-runtime` and `betterscript::stdlib`.

## Layout

- `src/lib.rs` — crate-level docs, re-exports `catalog`, `install_prelude`, `load_std_module`
- `src/catalog.rs` — single authoritative `STDLIB_VERSION`, `STD_MODULES` (13), `ALIAS_STD_MODULES`, `KNOWN_MODULES`, `KNOWN_CAPABILITIES` (20), and static signature catalog (`std_catalog`)
- `src/core.rs` — `Value` / `RuntimeHost` plumbing shared by native modules (`native`, arg
  helpers, `Result`, units, sequence helpers, uniform capability handler combinators)
- `src/system.rs` — `Console`, `Fs`/`Files`, `Env`, `Process`, `Clock`, `Random`, `Path`
- `src/math.rs` — `Math`, `Spatial` (including `pbr`), `Json` adapters
- `src/collections.rs` — `Str`, `List`, `Collections`
- `src/authority.rs` — capability & security modules (`KNOWN_CAPABILITIES` has 20 entries; `Security` is a namespace, not a capability): `Net`, `Storage`, `Audit`, `Security`,
  `Pedersen`, `Identity`, `uid`, `Clipboard`, `Camera`, `Microphone`, `SpatialSensor`,
  `Haptics`, `Gpu`, `Npu`, `Deploy`
- `src/platform.rs` — `Collation`, `fmt`, `Web`, `Media`, `AI`, `Test`, `Product`
- `src/prelude.rs` — `install_prelude` + `load_std_module` (JSON emit/parse live in `bs_ir::value` / `bs_util::json`)

## The 13 modules (`reference/LANGUAGE-REFERENCE.md` §14.1, BOOK Ch. 48)

`std/collections`, `std/math`, `std/time`, `std/net`, `std/web`,
`std/storage`, `std/security`, `std/media`, `std/spatial`, `std/ai`,
`std/test`, `std/product`, `std/deploy`.

Implementation-provided namespaces and helpers (`Console`, `Fs`/`Files`, `Env`,
`Process`, `Clock`, `Random`, `Net`, `Storage`, `Audit`, `Security`, `Pedersen`,
`Identity`, `uid`, `Clipboard`, `Camera`, `Microphone`, `SpatialSensor`, `Haptics`,
`Gpu`, `Npu`, `Deploy`, `Math`, `Spatial`, `Json`, `Path`, `Collation`, `fmt`, `Test`,
`Str`, `List`, `Collections`, `Web`, `Media`, `AI`, `Product`, `Saw`, `pbr`,
`await_or_cancelled`) are installed by `install_prelude`. `load_std_module`
recreates importable `std/...` modules.

## Design rules

1. Typed capabilities, not ambient globals.
2. No hidden effects; fallible ops return `Result`.
3. Units everywhere they apply.
4. No global mutable state.
5. Stable, small surface.
6. Portability is declared.

The upstream BetterScript specification is outline-level for the standard
library; this implementation does **not** claim full conformance. See
`CHECKER-STATUS.md` for known gaps.
