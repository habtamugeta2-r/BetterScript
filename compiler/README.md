# BetterScript compiler

Dependency-free Rust crate source for the `betterscript` library and `bs` CLI.

## Layout

- `src/lib.rs` — public API (`check_source`, `run_source`, ...); re-exports modules
- `src/main.rs` — `bs` CLI (`run`, `check`, `build`, `test`, `fmt`, `fingerprint`, `audit`, `doc`, `eval`, `tokens`, `repl`)
- `src/lexer.rs`, `src/token.rs` — UTF-8 lexer + layout (`INDENT`/`DEDENT`, `P-101`, `P-102`, `P-104`)
- `src/ast.rs`, `src/parser.rs` — canonical AST + layout-sensitive parser
- `src/checker/` — `mod`, `types`, `domain`, `refinement`, `ownership`, `authority`
- `src/units.rs` — dimensional unit algebra (`T-214`)
- `src/eval.rs`, `src/value.rs` — structured evaluator + runtime values + capabilities
- `src/datalog.rs`, `src/autodiff.rs`, `src/canon.rs`, `src/web_codegen.rs`, `src/fmt.rs`, `src/repl.rs`, `src/diagnostic.rs`

The standard library lives in `../stdlib/`, not inside `compiler/`; see
`compiler/src/lib.rs` for the `crate::stdlib` include.

## Pipeline

Follows BOOK Chapter 44: lex + layout → desugar/normalize → module names →
types → units → refinements → ownership/linearity → effects/capabilities/flow
→ reactivity → Datalog stratification → protocol checks → evaluation / web
codegen → canonical fingerprints. Not every logical pass is a separate crate;
passes are fused where preserving observable semantics. **This is not a
conformance certificate**; see `../CHECKER-STATUS.md`.
