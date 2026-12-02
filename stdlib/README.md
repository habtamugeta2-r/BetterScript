# BetterScript standard library

This directory is intentionally **outside** `compiler/`. The standard library is
not part of the compiler frontend, but it is compiled into the `betterscript`
crate as `crate::stdlib` (`compiler/src/lib.rs` includes `stdlib/src/lib.rs`).

## Layout

- `src/lib.rs` — crate-level docs, `STDLIB_VERSION`, `STD_MODULES`, re-exports
- `src/core.rs` — `Value` plumbing shared by native modules (`native`, arg
  helpers, `Result`, units, sequence helpers)
- `src/modules.rs` — prelude + capability namespaces + `std/...` modules
- `src/json.rs` — canonical JSON emit/parse used by `std/json`

## The 13 modules (`LANGUAGE-REFERENCE.md` §14.1, BOOK Ch. 48)

`std/collections`, `std/math`, `std/time`, `std/net`, `std/web`,
`std/storage`, `std/security`, `std/media`, `std/spatial`, `std/ai`,
`std/test`, `std/product`, `std/deploy`.

Implementation-provided namespaces (`Console`, `Fs`/`Files`, `Env`, `Process`,
`Clock`, `Random`, `Net`, `Storage`, `Audit`, `Security`, `Identity`, `uid`,
`Math`, `Json`, `Path`, `Collation`, `fmt`, `Test`) are installed by
`install_prelude`. `load_std_module` recreates importable `std/...` modules.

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
