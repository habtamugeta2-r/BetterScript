# BetterScript Language Specification

**Syntax creator's authoritative specification for BetterScript.**

BetterScript (`.bs` source modules and `.bst` design-token modules; `bs.toml` packages)
is a unified, statically checked, capability-safe, unit-aware language for scripting
and application development. This document defines its **surface syntax** —
lexical structure, layout, grammar, every construct, operator precedence, patterns,
attributes, types-as-written, UI/design-token syntax, domain DSLs, canonical
formatting, and syntax-level diagnostics — and points to where each rule is
implemented. It then states, precisely and honestly, which parts of the grammar
the live compiler actually accepts, checks, or runs today.

- **Language name:** BetterScript. **CLI:** `bs`. **Toolchain version:** `0.1.0`.
- **Source extensions:** `.bs`, `.bst`, plus optional `bs.toml`. **Encoding:** UTF-8, no BOM.
- **Core motto:** *one symbol, one meaning.* No `var`, `class`, `interface`, `namespace`, `function`, `def`, `let const`, or keyword synonyms.

---

## 0. Scope, Ground Truth, and Conformance Honesty

This specification is written by reading **everything in the repository** and
reconciling prose with the **live parser**. When documents disagree, the code wins.

### 0.1 Ground truth (what the live compiler does)

The syntax layer is **`crates/bs-syntax`**, dependency-free Rust:

| Concern | File |
| :--- | :--- |
| Keyword table, token kinds | `crates/bs-syntax/src/token.rs` |
| Layout-sensitive UTF-8 lexer (`INDENT`/`DEDENT`/`NEWLINE`, `P-101`, `P-102`, `L-101`, `L-102`, `L-103`) | `crates/bs-syntax/src/lexer.rs` |
| Recursive-descent + Pratt parser, modular | `crates/bs-syntax/src/parser/{mod,decl,expr,type_expr,pattern,view}.rs` |
| Leading-token injectivity (`L-104`), 4 context classes, 16-level precedence chain | `crates/bs-syntax/src/grammar.rs` |
| Abstract syntax | `crates/bs-syntax/src/ast.rs` |
| Canonical idempotent formatter `bs fmt` (`P-102`, `L-105`) | `crates/bs-syntax/src/fmt.rs` |
| Dimensional unit syntax & `ℚ¹²` algebra, `Decimal`, custom units | `crates/bs-units/src/lib.rs` |
| Desugaring to BS-Core | `crates/bs-ir` |
| Static checking L1–L4 + domains | `crates/bs-check` |
| Runtime evaluation | `crates/bs-runtime` |
| Web lowering (`component`→HTML5/CSS/JS) | `crates/bs-codegen` |
| Package manifest `bs.toml` | `crates/bs-runtime/src/module.rs` |

Pipeline: **`source → lexer + layout → parser → AST → desugar (bs-ir) → checker (L1…L4 + domains) → runtime OR web codegen`**.
`bs check` runs the full checker; `bs run` rejects on any checker **error**; `bs eval`/`bs tokens` expose pieces.
(`docs/ARCHITECTURE.md`.)

### 0.2 Four honesty tiers

Every grammar production below is marked, where relevant, with one of:

- **`[syntax]`** — accepted by `crates/bs-syntax` (parses to AST). *Parsing does not imply it is checked or runnable.*
- **`[checked]`** — additionally enforced by `crates/bs-check` (see `CHECKER-STATUS.md`; partial coverage noted).
- **`[runs]`** — additionally executed by `crates/bs-runtime` / compiled by `crates/bs-codegen`.
- **`[aspirational]`** — present in `SPEC.md` / `reference/` book / `CHECKER-STATUS.md §not implemented`, **not** in the live grammar; it does **not** parse today.

### 0.3 Source documents reconciled

In priority order for **intended** semantics vs. **implemented** syntax:

1. **This file** — authoritative syntax specification, verified against `crates/bs-syntax`, `crates/bs-units`, examples, and tests (see `crates/bs-syntax/README.md` for the crate API).
2. `SPEC.md` — concise language design spec; explicitly *"not a conformance certificate."*
3. `docs/type-system.md`, `docs/authority-and-flow.md`, `docs/reactivity-and-ui.md`, `docs/data-and-protocols.md` — per-area guides.
4. `reference/LANGUAGE-REFERENCE.md`, `reference/book/*`, `reference/BOOK.md` — the aspirational book ("*BetterScript is a specification, not an implementation*"; editions 4–52; ~86 chapters). **Not** authoritative for what the compiler accepts.
5. `CHECKER-STATUS.md`, `TODO.md`, `docs/ARCHITECTURE.md` — implementation status, known gaps, and workspace layout.
6. `examples/*.bs`, `tests/scripts/language_tests.bs`, `crates/bs-syntax/tests/*`, `tests/*.rs` — concrete accepted syntax.

### 0.4 Known drift I found and correct here (see Appendix C)

- **Keyword count:** live `token.rs` reserves **85 keywords + `true`/`false`** (not 83; not the book's larger reserved set; many book words are ordinary identifiers).
- **`effect` deps:** live is `effect on a, b …` or `effect (a, b) …`, **not** `effect on (a, b)`.
- **`unit` declarations:** live is `unit name = <unit-expr>`, **no `: Dimension`** before `=`, and **no numeric scale factor** in the RHS (`unit cm = 1/100 m` is rejected `U-201`; `SPEC.md`'s `unit cm: L = 1/100 m` is aspirational). Custom units are **not** valid numeric-literal suffixes; builtin atoms are.
- **Bitwise words:** live `&`/`~`/`|`/`bnot`, **not** `band`/`bxor`/`bor`.
- **`T?` sugar:** `T?` works; `T??` does **not** (`??` lexes as one token); use `T? ?` or `Option<Option<T>>`. `SPEC.md`'s "repeatable sugar" is only safe with a space or explicit `Option`.
- **Trait associated types:** live parses `type Out` in a `trait`, but **no `= type`** binding, and `impl` blocks contain **only `fn`** (no `type X = Y`); `SPEC.md`'s richer claim is aspirational.
- **`const`:** item-level only; **not** allowed inside `fn` bodies.
- **`cancel`:** **not** a keyword and **not** implemented**; `SPEC.md`'s `cancel(task)` is aspirational.
- **Byte strings:** live `b"..."` is UTF-8 bytes + escapes; the book's `b"0F 1A"` hex-byte syntax is **not** live.
- **`unit` suffix `°`→`deg`, `·`→`*`, `%`, `m⁻¹`/`s⁻¹` superscripts in *identifiers*** are supported, but `5m⁻¹` **literal suffix** is not (`^-1` / `^(-1)` are; superscript exponents work in *type* `m²`/`m⁻¹` via `bs-units`, not in literal lexing).
- **Layout `:`:** `:` is **not** a trailing line-continuation token; `SPEC.md`/book list it, live `lexer.rs` does not. A trailing `:` opens `NEWLINE`+`INDENT`.
- **`=>`:** `FatArrow` token exists but is **not** a pattern/match separator; arms use `:`.
- **`|>`:** lexes as `Pipe`; no pipe-forward operator. `.`-leading lines continue chains; `|>`-trailing in `fmt` is a formatting heuristic only.
- **`for` key on view vs stmt:** statement `for` uses `key=`, view `for` uses `key=` or `key:`.
- **`@state` typestates** parse (`@state(A, B, …)` on `struct` + `@requires`/`@transitions` on methods) but enforcement is partial.
- **`@tier` / `state … at tier`:** `state name at X` parses (`X` any ident; convention `client|edge|origin`); `@tier(...)` parses as an attribute; **semantic placement checks are partial/aspirational**; `declassify at tier(edge)` *is* checked (`C-510`, needs `@edge_disclosure`).

---

## 1. Design Principles — the "Smart" Core

1. **One symbol, one meaning.** `:` opens an indented block, separates `key: value`, ascribes types, and opens inline arms — nothing else. No `var`, `class`, `interface`, `def`, `function`, `namespace`, or duplicate keyword spellings.
2. **Layout-sensitive blocks.** `:` at end of line opens `INDENT`; blocks close by **dedent**. **4-space** canonical indentation; **tabs in leading whitespace are rejected** (`P-102`); **inconsistent dedent** (`P-101`). Inline and block forms desugar identically.
3. **Expression-oriented.** `if`, `match`, `block`, `transaction`, `handle`, closures, `loop`, labeled blocks are expressions. A block's trailing expression (`Block::tail`) is its value. Assignment evaluates to `()`.
4. **No ambiguous chaining.** Comparisons are **non-chaining** (`P-104`); postfix `!` is **rejected** (`P-105`); the whole grammar has **leading-token injectivity** (`L-104`, 65 rules / 4 classes / 16-level precedence chain) with **discriminating header invariant** (`L-105`).
5. **No ambient authority.** Imports confer names, never authority. Effects are explicit `uses { … }` over a **closed capability set**; handlers may only **narrow** (`E-401/E-402/E-403/E-405`).
6. **Safe boundaries.** No unchecked `as`. Untrusted data validated by bounded pure `validator`s (`T-47x/T-61x`, `K-503`); `Secret<T>` can't reach public sinks without audited `declassify` (`F-501/F-502`, `C-510`, `C-511`); integrity `Untrusted→Validated→Trusted` (`F-503–F-505`).
7. **One type system.** Logic, data, persistence, wire, UI share **L1 (bidirectional HM) + L2 (dimensional ℚ¹² units) + L3 (refinements/difference-logic + bounded validators) + L4 (capabilities + `(Confidentiality, Integrity)` flow + session protocols)**. `[checked]` coverage varies (`CHECKER-STATUS.md`).
8. **Explicit mutation.** `let` immutable; `let mut` local; `state`/`store` reactive + transactional; `&`/`&mut`; `Linear<T>`; `lens`.
9. **Evidence over assertion.** `K1–K7` canonical SHA-256 fingerprints; `proven|validated|assumed`; `@verify(strict|exempt)`.
10. **Semantic UI, deterministic style.** `component`/`behavior`/`mixin`/`view`, `logic:`/`view:`/`style:`, `.bst` `tokens`, `$group.key`, five-tier CSS cascade, `bs build`, `A-*`/`V-301`.

---

## 2. Source Files, Encoding, Comments, Doc Comments

### 2.1 File types

- `.bs` — modules and executable scripts. `.bst` — design-token theme modules (`tokens …`). `bs.toml` — optional package manifest (TOML subset; see §5.4).
- **UTF-8** only. **No BOM** (`\u{FEFF}` → `L-101`). Line endings `\n` or `\r\n` (CRLF accepted; `\r` inside a line is whitespace). A trailing newline is conventional; `EOF` emits a synthetic `NEWLINE` + `DEDENT`s if needed.
- **Program shape:** optional `module path`, then zero+ `import`s, then items/statements. `[syntax]`

### 2.2 Comments

```ebnf
line_comment = "#" , { any_char - newline } , newline ;
doc_comment  = "###" , [ " " ] , { any_char - newline } , newline ;
```

- `#` line comment to end of line. **No block comments**; `/* … */` → `L-101`. Comments don't affect layout (except doc comments, below).
- `###` **doc comment**: one optional space after `###` stripped; consecutive `###` lines before an item attach as `doc` (`\n`-joined); **does participate in layout**; `bs doc` checks first-line unit vs return unit. `[syntax]`

### 2.3 Identifiers & case classification

```ebnf
ident          = lower_ident | upper_ident ;
lower_ident    = ( "_" | unicode_lower ) , { ident_continue } ;
upper_ident    = unicode_upper , { ident_continue } ;
ident_continue = "_" | unicode_alphabetic | unicode_digit | superscript ;
superscript    = "⁻" | "⁰" | "¹" | "²" | "³" | "⁴" | "⁵" | "⁶" | "⁷" | "⁸" | "⁹" ;
```

- Start: `_` or any Unicode alphabetic. Continue: `_`, Unicode alphanumeric, superscripts. `_` alone is `Ident("_")`.
- **Case classification** (after keyword check): first char `char::is_uppercase()` → `UpperIdent` (types, enum variants, structs, components, capabilities, modules); else `Ident`. `self`, `Self`, `Some`, `None`, `Ok`, `Err`, `Linear`, `Pinned`, `Secret`, `Tainted`, `Cap`, `Size`, `Nat`, `Saw`, `Untrusted`, `Validated`, `Trusted`, `Public`, `Internal`, `OsGrant`, `OperatorGrant`, `ProxyOf`, `Draft`, … are **not** lexer keywords; the checker supplies prelude meaning. `[syntax]`

---

## 3. Keywords

### 3.1 Reserved keywords (85) + 2 boolean literals

The lexer reserves exactly **85 keywords** plus `true`/`false` (`keyword_from_str`, `token.rs`). Any non-keyword identifier may shadow nothing reserved; these spellings always lex as keywords.

**Modules & visibility:** `module`, `import`, `from`, `as`, `export`
**Bindings & reactivity:** `const`, `let`, `mut`, `state`, `store`, `derived`, `lens`, `effect`, `transaction`, `invariant`, `cascade`, `via`, `remove`
**Functions & concurrency:** `fn`, `async`, `await`, `start`, `return`
**Control flow:** `if`, `then`, `else`, `match`, `case`, `default`, `when`, `for`, `in`, `while`, `loop`, `break`, `continue`, `key`
**Types, traits & units:** `type`, `unit`, `struct`, `enum`, `open`, `trait`, `impl`, `where`, `streamed`
**Authority & flow:** `uses`, `handle`, `with`, `declassify`, `attest`, `panic`
**Word operators:** `and`, `or`, `not`, `bnot`
**Composition, view & style:** `component`, `behavior`, `mixin`, `view`, `style`, `logic`, `tokens`, `using`, `use`, `on`
**Domain & testing:** `rel`, `aggregate`, `query`, `session`, `choice`, `service`, `route`, `product`, `catalogue`, `plural`, `migrate`, `validator`, `cost`, `grad`, `at`, `test`, `property`
**Boolean literals:** `true`, `false`

*(SPEC.md and the book list `band`,`bxor`,`bor`,`cancel`,`null`,`var`,`class`,`def`,`function`,`namespace`,`interface`,`self`,`Self`,`sync`,`deny`,`analyze`, etc.; **not** reserved in `bs-syntax`. `band`/`bxor`/`bor` are not operators; use `&`/`~`/`|`.)*

### 3.2 Contextual identifiers (23 + positional words)

Keyword tokens are accepted wherever an identifier is expected in member access, record fields, parameter names, view attributes, style properties, module path segments (`Parser::expect_ident_any`, 23 names):
`type`, `unit`, `from`, `default`, `open`, `on`, `key`, `at`, `style`, `logic`, `view`, `state`, `store`, `route`, `cost`, `remove`, `invariant`, `choice`, `plural`, `use`, `start`, `query`, `grad`.

Additionally, contextual **only inside their position**, ordinary identifiers elsewhere:

- `elif` (view `if` chains); `slot` (view); `bind` (view attrs); `expect_validation_error` (test stmt); `to` (`route … to`, `migrate … from … to …`);
- `monotone`, `nonmonotone`, `@monotone`, `@nonmonotone`, `support_index=true|false` (`rel … aggregate`);
- `by`, `index`, `max` (type index clauses `table<Row by id, max: 50000>`, `str<N>`, `Bytes<N>`);
- `zero`, `one`, `two`, `few`, `many`, `other` (CLDR `catalogue` plural arms); `plural`; `@locales`;
- `client`, `edge`, `origin` (conventional `state … at TIER`, `@tier`, `declassify at tier(edge)`, placement; **not** keywords);
- `capability` (only after `@`, `@capability`); `for` (`impl … for …`, distinct from `for` loops); `dec` (numeric suffix, not a keyword); `mut` part of `&mut`/`let mut`.

### 3.3 No synonyms / forbidden spellings

`var`, `class`, `interface`, `namespace`, `function`, `def`, `fn` aliases — not keywords; a user could *name* something `function`, but no construct uses it. Blocks are not `{ }`. Match arms are `case`, not `=>`. Empty list `[]`, empty map `[:]`. No `null`; `None`. No `throw`; `panic(...)`. No `!` postfix.

---

## 4. Punctuation & Operators

```ebnf
(* token names match crates/bs-syntax/src/token.rs::TokenKind *)
```

| Token | Name | Role |
| :--- | :--- | :--- |
| `(` `)` | `LParen` `RParen` | grouping, params, args, tuple, `()`, calls, view inline attrs |
| `[` `]` | `LBracket` `RBracket` | lists, maps, indexing, view `[attrs]`, `table` args, `@locales` |
| `{` `}` | `LBrace` `RBrace` | `import {…}`, `uses {…}`, `@derive(…)`, string interpolation `{expr}`, view `{expr}`, struct patterns |
| `:` | `Colon` | **block opener**, type annotation, map `k: v`, named args, ternary `else`, match arms, `key:value`, `:-`, `on:`, style |
| `:-` | `ColonDash` | Datalog rule separator |
| `,` | `Comma` | separator (trailing `,` allowed in most lists) |
| `.` | `Dot` | member/field/method, tuple `.0`, view class `.x`, `$g.k`, `Enum.V`, float `1.0`, leading-`.` chain |
| `..` `..=` | `DotDot` `DotDotEq` | exclusive/inclusive range; struct-rest `..`; integer range patterns |
| `->` | `Arrow` | `fn` return type, session send, catalogue arm, migrate `to`, `=>` alternative none |
| `=>` | `FatArrow` | **reserved token; not used** in grammar |
| `?` | `Question` | postfix `?` (`Try`), `T?`, `cond ? a : b`, `??`, `??=`, `Some?`, `None?`, `Ok?`, `Err?` |
| `??` `??=` | `QuestionQ` `QEq` | null/optional coalesce; coalescing assign |
| `=` | `Eq` | binding, assignment, default, inline `fn` body, `key=value`, `==` vs `=` distinct |
| `==` `!=` | `EqEq` `NotEq` | equality; **non-chaining** |
| `<` `<=` `>` `>=` | `Lt` `LtEq` `Gt` `GtEq` | comparison; also **generic delimiters** `<…>`; **non-chaining** |
| `+` `-` `*` `·` `/` `%` `^` | `Plus` `Minus` `Star` `Slash` `Percent` `Caret` | arithmetic; `·`≡`*`; `+= -= *= /=`; `^` power; `%` modulo + percent unit; `-` unary |
| `+=` `-=` `*=` `/=` | `PlusEq` `MinusEq` `StarEq` `SlashEq` | compound assign; evaluate `()` |
| `&` `&mut` | `Amp` `AmpMut` | shared/exclusive borrow (unary + type); **binary `&` = bitwise AND**; `&` also `x @ pat`? no — `@` is bind-at |
| `\|` `\|\|` | `Pipe` `PipePipe` | closure `\|x\|`, pattern alternation `\|`, zero-arg `\|\|`; **binary `\|` = bitwise OR**; `\|\|` not "or" (`or` is); `\|>` lexes `Pipe`, **no pipe-forward** |
| `~` | `Tilde` | **bitwise XOR** (not `bxor`, not `not`; `not`/`bnot` are negation) |
| `!` | `Bang` | `!` **Never type**; `!=`; **postfix `!` in expression rejected `P-105`** |
| `@` | `AtSign` | attribute `@name(...)`, `@capability`, bind-at `x @ pat`, `@:` grad at, `@locales`, `@env`, `@monotone` |
| `$` | `Dollar` | design-token reference `$group.name` |
| `\` (backslash) | — | **line continuation** `\` + optional ws + `\n`; elsewhere `L-101`; **not** a token |

### 4.1 Line continuation

A logical line continues when **any** holds (`lexer.rs`):

1. **Inside delimiters** `delim_depth > 0` (`(`,`[`,`{`); `NEWLINE` suppressed; layout suppressed.
2. **Explicit `\` + only spaces/tabs/`\r` + `\n`.**
3. **Trailing token** at end of line: `,`, `and`, `or`, `??`, `=`, `+=`, `-=`, `*=`, `/=`, `??=`, `->`, `uses`, `+`, `-`, `*`, `/`, `%`, `^`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `..`, `..=`, `|`.
4. **Leading `.` next line** (not `..`, not `.NUMBER`-range; previous line doesn't end `:`; next line not ending `:`): method-chain style.
   *(SPEC/book also list `:`, `->`, `<`, `\`, etc.; live `lexer.rs` list is authoritative; **`:` is NOT a trailing continuation**.)*

### 4.2 `[ … ]` ambiguity resolution (context + speculation)

- `[]` empty list; `[:]` empty map; `[k: v, …]` map; `[e, …]` list; list `[e1, e2]` resolves to `vec2`/`vec3`/`vec4` when type context expects; `[T]` type list; `[K: V]` type map; `[a]` impl target slice; `[key=…]` view attrs; `[group.key]`…

### 4.3 `?` disambiguation (`P-…`)

`cond ? then : else` parsed **speculatively**: `?` not followed by `NEWLINE`/`DEDENT`/`EOF`/`)`/`]`/`,`/`:`/`=`/`.`; a `coalesce`-parse then `:` must succeed; else `expr?` = postfix `Try`. `T?` repeatable in types *with caveat* §0.4. Postfix `!` → `P-105`.

### 4.4 Generic-call backtracking

`f<T, U>(args)`, `x.m<T>(args)`, `x<T>(args)`, `f<u8>(…)`, `f<m/s^2>(…)`, `f<table<Row by k, max: N>>(…)`. `<…>` generic args parsed **only when `(` follows** (`try_parse_call_type_args`, restore position otherwise); never confused with `x < y`. Type-arg list allows trailing `,`, integer literals, contextual `by`/`index`/`max`, `,`-or-space separation, `m^(-1)`, etc. **Space-separated numeric args** inside `(…)`/`<…>` allow comma omission (`oklch(65% 0.19 260)`, `grad(f, at: x)`, color args).

---

## 5. Layout Algorithm (`lexer.rs`)

Off-side layout + delimiter suppression. Synthetic tokens `NEWLINE`, `INDENT`, `DEDENT`, `EOF`. Source `:`/keywords unaffected.

1. **`at_line_start`:** count leading `' '`. **`\t` in leading whitespace → `P-102`.** **Blank lines** (`\n`, `\r\n`), **`#` comments** (non-`###`) at line start: no layout tokens, no indentation effect. `###` doc comments **do** participate.
2. **`indent_stack` `[0]`.** When layout not suppressed:
   - `indent > top`: push, emit `INDENT`.
   - `indent == top`: nothing.
   - `indent < top`: pop + `DEDENT` until `indent >= top`; if `indent != top` → **`P-101`**. (Any consistent *deeper* indentation is allowed; canonical is +4; `bs fmt` normalizes.)
3. **EOF:** one trailing `NEWLINE` (if last not `NEWLINE`/`INDENT`/`DEDENT`), then `DEDENT` per remaining nonzero stack entry, then `EOF`.
4. **Suppression** inside `( [ {`, on `\` continuation, on trailing-continuation token, on leading-`.` chain.
5. **After `:`**, `NEWLINE` then `INDENT` required for a block (`P-103` "expected indented block"); `block_or_inline` allows one inline stmt instead.
6. **`NEWLINE` not emitted** inside delims, after continuation, after `NEWLINE`/`INDENT`/`DEDENT`, or at `EOF`-clean.

**`match` requires** `match e:` `NEWLINE` `INDENT` arms `DEDENT`. **`struct`/`enum`/`trait`/`impl`/`store`/`session`/`service`/`product`/`catalogue`/`tokens`/`@capability`/`migrate`/`rel`-block/`component`/`behavior`/`mixin`/`view`** require `NEWLINE` + `INDENT` bodies.

### 5.1 The Leading-Token Injectivity Law (`L-104`) & Discriminating Header (`L-105`)

`grammar.rs::leading_token_table()` = **65 rules**, **4 context classes** (`Declaration`, `Statement`, `Expression`, `Annotation`), `EXPRESSION_PRECEDENCE_CHAIN` = **16** collapsed to `<expr_prefix>`, injective `(class, tok0, tok1)`, `verify_leading_token_injectivity`. `@capability` = `@`+`capability`; `@…` attr = `@`+`ident`. `Pipe|PipePipe`→`|`. `let`+`mut` distinct; `while`+`let` distinct; `async`+`fn`; `async`+`|`; `declassify`+`at`. `[checked]`

`L-105` (`fmt.rs` + discriminating header invariant): discriminating modifiers stay on the header line — `state … at TIER`, `state … uses`, `@tier`, `at tier`, `open`, `uses { … }` on `state`/`fn`/`component`… cannot be split onto an unindented continuation; discriminating `@tier` token must remain on the `state` line. `[checked]`

---

## 6. Programs, Modules, Imports, Packages

### 6.1 Program & module

```ebnf
program     = [ module_decl ] , { import_decl } , { item } , EOF ;
module_decl = "module" , module_path , NEWLINE ;
module_path = ident , { "/" , ident } ;     (* e.g. module spatial_studio; module foo/bar *)
```

### 6.2 Imports (4 forms) `[syntax]`

```ebnf
import_decl =
    "import" , "{" , [ import_item , { "," , import_item } , [ "," ] ] , "}" , "from" , any_str_lit
  | "import" , "*" , "as" , ident , "from" , any_str_lit
  | "import" , ident , "from" , any_str_lit
  | "import" , any_str_lit ;
import_item = [ "type" ] , ident , [ "as" , ident ] ;
```

```bs
import { A, B as C, type Block } from "./model"
import StudioTheme from "./StudioTheme.bst"
import * as spatial from "std/spatial"
import "./init"
```

**Resolution (`bs-runtime::module` `[checked]` `[runs]`):** `std/…` reserved, cannot shadow; `./`,`../`,`/` relative; `.bs`/`.bst` optional; directory → `mod.bs` or sibling `<dir>.bs`; bare names → `[dependencies]` + vendored `packages/`; `N-201` shadowing/missing; `N-202` ambiguity/circular; value-init cycles error; no dynamic `import()`. `import` precedes items.

### 6.3 Visibility

`export` prefixes any top-level `item` (except `@capability`, which is always module-scoped); unexported = module-private. (SPEC says `export fn` requires explicit `uses`; `[checked]` partial.)

### 6.4 `bs.toml` package manifest `[syntax]` `[runs]`

```toml
name = "hello_app"          # required-ish; fallback = dir name
version = "0.1.0"
entry = "main.bs"           # relative to source_dir
source_dir = "src"
license = "Apache-2.0"
description = "..."

[dependencies]
local_dep = { path = "../local_dep" }
reg_dep   = { version = "1.2.3" }   # registry-style; not resolved here
reg_dep2  = "1.2.3"
```

Minimal TOML subset (`parse_manifest`): `key = value`, `#` comments, `[dependencies]`, string values, `name/version/entry/source_dir/license/description`, `{ path=…, version=… }`. `Package::find_root`, `load_package`, `build_module_graph`, `run_package_modular`. `.bst` modules allowed.

### 6.5 Doc comments

`### …` (see §2.2). `bs doc`. First-line unit checked against return-unit annotation.

---

## 7. Attributes & Annotations `[syntax]`

```ebnf
attr     = "@" , ident , [ "(" , [ attr_arg , { "," , attr_arg } , [ "," ] ] , ")" ] ;
attr_arg = [ ident , ":" ] , expr ;
```

Attributes stack on lines above an `item`, `struct` field, or `impl`/`trait` method. **Closed, compiler-recognized vocabulary**; no user-defined macros. Unknown attrs generally parse (`P-103` only if malformed); enforcement varies.

### 7.1 Enforced / recognized by live parser & checker

| Attr | Target | Effect |
| :--- | :--- | :--- |
| `@state(S1, S2, …)` | `struct` (header or inside body) | typestates `T-280` |
| `@requires(State)` | `impl fn` | receiver typestate at call `T-281` |
| `@transitions(to: State)` | `impl fn` | advance typestate |
| `@derive(T…)` | `struct`,`enum` | `Eq`,`PartialEq`,`Hash`,`Debug`,`Display`,`Serialize`,`Deserialize`,`Default`,`Ord`,`PartialOrd`,`Clone`; `@eq_approx` floats `O-311`; no `Secret` `O-312`/`O-313` |
| `@eq_approx(tol: e)` | `struct`, field | tolerance for `Eq`/`Ord` on floats |
| `@copy` / `@linear` | `struct` | `Copy` vs `Linear` `O-301` |
| `@verify(strict \| exempt)` | `fn`, module | `T-509` / `X-442` (partial) |
| `@budget(size: field)` | `validator`/boundary `fn` | `T-617/T-618` |
| `@history(limit: n)` / `@history(limit:, overflow:)` | `store` | undo/redo (partial) |
| `@sync(…)` | `store` | `eventual\|causal\|strong\|presence`, `room`,`consistency`,… (`R-603`, partial); `@durable`, `@quota` |
| `@diff(…)` | `fn` | scalar differentiable; `grad(f)` (`@diff(smooth:,max_tape:)`, partial) |
| `@cpu` `@wasm` `@gpu` `@npu` `@server` `@client` `@edge` `@tier(…)` `@required` `@fallback(fn)` | `fn`/item | placement (mostly aspirational; syntax parses) |
| `@effects(…)` / `@uses(…)` | `fn` | legacy alias for capability sets (prefer `uses {…}`) |
| `@capability` | top-level | signed capability descriptor §12.5 |
| `@authority(root,max_depth,quorum,revocable)` | `@capability` | partial |
| `@checkpoint_floor(n)` | `struct`,`type`,`store` | partial |
| `@edge_disclosure` | product/item | `declassify at tier(edge)` `C-510` |
| `@consequential`, `@autonomous`, `@pinned_until(…)`, `@require_integrity`, `@boundary_checked`, `@ordered`, `@alias`, `@preserve_unknown`, `@drop_unknown`, `@shared`, `@keep`, `@pure`, `@deterministic`, `@memo`, `@max_rows`, `@render`, `@focus_order`, `@nonmonotone`, `@monotone`, `@locales`, `@plural_rule`, `@env`, `@zk`, `@trusted_js`, `@wasm_import`, `@unchecked_arith`, `@derive_default`, `@sync`, … | per book App. C | **closed vocabulary; most parse; only subset honored** (`CHECKER-STATUS §not implemented`, ~48 attributes) |
| `@additive`, `@evidence(proven\|validated\|assumed)` | compiler-emitted | **not hand-written** |

`@env(cond,…)` in `style:`. `@monotone`/`@nonmonotone` in `rel aggregate`. `@locales: […]` on `catalogue`. **`@tier`** token integrity (`L-105`).

---

## 8. Items (Declarations)

```ebnf
item = { doc_comment } ,
       ( capability_decl | { attr , NEWLINE } , [ "export" ] , decl_or_stmt ) ;

decl_or_stmt =
    const_decl | let_decl | state_decl | store_decl | derived_decl | lens_decl
  | effect_decl | unit_decl | type_decl | validator_decl
  | struct_decl | enum_decl | trait_decl | impl_decl | fn_decl
  | component_decl | behavior_decl | mixin_decl | view_decl | tokens_decl
  | rel_decl | session_decl | service_decl | product_decl | catalogue_decl | migrate_decl
  | test_decl | property_decl | capability_decl | stmt ;
```

Anything not a recognized `keyword`-led item is a **statement** (`ItemKind::Stmt`) — scripts mix top-level `let`/`expr` with declarations. `const` is item-level (not in `fn` bodies). `[syntax]`

### 8.1 Bindings `[syntax]` `[checked]`

```ebnf
const_decl = "const" , ident , [ ":" , type_expr ] , "=" , expr , NEWLINE ;
let_decl   = "let" , [ "mut" ] , ident , [ ":" , type_expr ] , "=" , expr , NEWLINE ;
```

- `let` immutable; `let mut` reassignable local; **no pattern binding** in `let` (`let (a,b)`, `let [x]` rejected); **no `let const`**; `const` only at item level. Binding name uses `expect_ident_any`. `state`/`store` are reactive §8.2. Shadowing allowed (`N-201` for undefined).

### 8.2 Reactive declarations `[syntax]` `[checked]` `[runs]`

```ebnf
state_decl = "state" , ident , [ ":" , type_expr ] , [ "at" , ident ] , "=" , expr , NEWLINE ;
store_decl = "store" , ident , [ ":" , type_expr ] , "=" , expr , NEWLINE ,
             [ INDENT , { store_clause } , DEDENT ] ;
store_clause = "invariant" , ":" , expr , NEWLINE
             | "on" , "remove" , ":" , "cascade" , "(" , ident , "via" , ident , ")" , NEWLINE ;
derived_decl = "derived" , ident , [ ":" , type_expr ] , "=" , ( expr , NEWLINE | block ) ;
lens_decl    = "lens" , ident , [ ":" , type_expr ] , "=" , expr , NEWLINE ;
effect_decl  = "effect" , [ "on" , ident_list | "(" , ident_list , ")" ] , [ "when" , expr ] , ":" , block_or_inline ;
ident_list   = ident , { "," , ident } , [ "," ] ;
```

- `state name at TIER = …` (`TIER` any ident; convention `client|edge|origin`; `L-105`); `@history`, `@sync`, `@durable`, `@quota`, `@tier`. `store` invariants + `on remove: cascade(child via field)`. `derived` pure + memoized (`R-601` cycle, `R-602` effect); block or inline. `effect` post-commit; **`effect on a, b`, NOT `effect on (a, b)`**; `effect (a, b)`; `effect on a when cond:`. `transaction:` atomic. `@history`. `Lens`.
  `state`,`derived`,`effect`,`store`,`lens`,`transaction` also inside `component logic:` / `behavior` / statement position.

### 8.3 `unit` — dimensional unit declaration `[syntax]` `[checked]` `[runs]`

```ebnf
unit_decl = "unit" , ident , "=" , unit_rhs , NEWLINE ;
unit_rhs  = { ident | number_lit | "*" | "·" | "/" | "^" | "(" | ")" } ;   (* a UNIT expression; no scale factor *)
```

```bs
unit frequency = 1/s
unit force     = kg*m/s^2
unit warp      = m/s^9
unit mycm      = m
```

- **No `: Dimension`** before `=`. **No numeric scale** (`unit cm = 1/100 m` → `U-201`; `SPEC.md`'s `unit cm: L = 1/100 m` aspirational; built-in `cm`,`mm`,… already scaled). `1` = dimensionless numerator. `·`≡`*`; `^` integer/rational `m^(1/2)`,`m^-1`,`m^2`,`m⁻¹`,`m²` (`bs-units`); Unicode superscripts in *identifiers*. Custom units registered (`UnitRegistry`); usable in **type** position and as references inside other `unit`s; **not** valid numeric-literal suffixes; can shadow nothing reserved. `T-214`, `U-201`, `U-202`.

### 8.4 `type` — alias & refinement `[syntax]` `[checked]`

```ebnf
type_decl = "type" , upper_ident , [ generic_params ] , "=" , type_expr , [ "where" , expr ] , NEWLINE ;
```

```bs
type Scale    = m where 0.2m <= self and self <= 3.0m
type NonEmpty = str where self.len > 0
type NonZero  = i64 where self != 0
type Window   = i64 where end <= start and start + 10 <= end
type Pair<T>  = (T, T)
```

- **`self`** refers to the value. **Refinement** = quantifier-free difference-logic `x - y <= c`, `x <= c`, `x = y`, `unit(x)=unit(y)`, `and`,`or`,…; Bellman–Ford negative-cycle `T-472`, out-of-fragment `T-471`, static `@verify(strict)` `T-509`, `@verify(exempt)` `X-442`. Runtime boundary validation `T-241` + `expect_validation_error`. `[checked]` (difference-logic + bounded validators; no full SMT).

### 8.5 `validator` — bounded pure check `[syntax]` `[checked]`

```ebnf
validator_decl = "validator" , upper_ident , "." , ident , param_list ,
                 [ "->" , type_expr ] , [ cost_clause ] ,
                 ( ":" , block_or_inline | NEWLINE , INDENT , [ cost_clause , NEWLINE ] , { stmt } , DEDENT ) ;
cost_clause    = "cost" , ":" , [ "<=" ] , expr , [ ident ] ;   (* only '<='; no Unicode '≤' *)
```

```bs
validator NonEmpty.check(s: str) -> bool cost: <= 1000 * len(s):
    s.len > 0
```

Pure (`E-404`); `cost: <= … [unit]` e.g. `cost: <= 8 steps`, `cost: <= 1000 * len(x)`, `@budget(size: …)`; `T-617/T-618`, `K-503`. `[checked]` partial (no SMT).

### 8.6 `struct` `[syntax]` `[checked]`

```ebnf
struct_decl = "struct" , upper_ident , [ generic_params ] , ":" , NEWLINE , INDENT ,
              { { attr , NEWLINE } , ident , ":" , type_expr , [ "=" , expr ] , NEWLINE } ,
              { attr , NEWLINE } , DEDENT ;
```

- **Named-field construction only** `Name(field: v, …)`; optional `= default` (must be pure); field attrs; `@state(…)` typestates (header or inside); `@derive`; `@copy`/`@linear`; `@eq_approx`. No tuple structs / positional. `[T]`-impl etc §8.8.

### 8.7 `enum` `[syntax]` `[checked]`

```ebnf
enum_decl  = "enum" , upper_ident , [ generic_params ] , [ "open" ] , ":" , NEWLINE , INDENT ,
             { upper_ident , [ "(" , [ enum_field , { "," , enum_field } , [ "," ] ] , ")" ] , NEWLINE } , DEDENT ;
enum_field = [ ident , ":" ] , type_expr ;
```

- **Closed** by default; **`open`** extensible. Variants `V`, `V(T)`, `V(name: T)`. `match` **exhaustive** (`T-260` witnesses); `default:` warns `T-262` on closed / errors on `Option`/`Result`. Built-in `Option<T>`=`Some(T)|None`, `Result<T,E>`=`Ok(T)|Err(E)`. `[checked]`

### 8.8 `trait` & `impl` `[syntax]` `[checked]`

```ebnf
trait_decl = "trait" , upper_ident , [ generic_params ] , ":" , NEWLINE , INDENT ,
             { "type" , upper_ident , NEWLINE | trait_fn } , DEDENT ;
trait_fn   = [ "async" ] , "fn" , ident , [ generic_params ] , param_list ,
             [ "->" , type_expr ] , [ uses_clause ] , [ ":" , block_or_inline | "=" , expr , NEWLINE ] ;
impl_decl  = "impl" , [ generic_params ] , upper_ident , [ generic_params ] ,
             [ "for" , ( upper_ident | "[" , ident , "]" ) , [ generic_params ] ] , ":" , NEWLINE , INDENT ,
             { [ doc_comment ] , { attr , NEWLINE } , fn_decl } , DEDENT ;
```

- `trait` assoc **`type Out`** (bare; **no `= type` binding in live parser**); default method bodies `:`/`=`; `uses`. `impl Trait for Type`, `impl Type`, `impl<T>`, `impl Trait for [T]`, `impl … for Type<T>`, coherence. **`impl` contains only `fn`** (no `type X=Y`, no non-fn). `@requires`/`@transitions`. `SPEC.md` richer assoc-type claims aspirational.
- **`self` receivers:** `fn f(self)`, `fn f(self: &Self)`, `fn f(self: &mut Self)`, `self`/`Self` ordinary identifiers. No `mut self` keyword form in grammar. `[syntax]`

### 8.9 `fn` & closures `[syntax]` `[checked]` `[runs]`

```ebnf
fn_decl = [ "async" ] , "fn" , ident , [ generic_params ] , param_list ,
          [ "->" , type_expr ] , [ uses_clause ] , ( ":" , block_or_inline | "=" , expr , NEWLINE ) ;
param_list = "(" , [ param , { "," , param } , [ "," ] ] , ")" ;
param      = ident , [ ":" , type_expr ] , [ "=" , expr ] ;     (* defaults & untyped parse; idiom = typed *)
generic_params = "<" , [ generic_param , { "," , generic_param } , [ "," ] , ">" ;
generic_param  = ident , [ ":" , ident , { "+" , ident } ] ;
uses_clause = "uses" , "{" , [ ( "*" | ident ) , { "," , ( "*" | ident ) } , [ "," ] ] , "}" ;
```

```bs
fn double(x: i64) -> i64 = x * 2
fn double(x: i64) -> i64:
    x * 2
async fn fetch(url: str) -> Result<str, str> uses { Net }:
    …
```

- **`->`** return; **`=`** inline body vs **`:`** block; **`uses { Cap, … }`** effect row; `uses { * }` parses, rejected `E-402`; unknown cap `E-405`; `export fn` needs explicit `uses` (SPEC; partial); `@effects`/`@uses`. **Other closed-vocabulary attributes (book App. C; most parse; only a subset honored — `CHECKER-STATUS §not implemented`, ~48 total):** `@derive`,`@derive_default`,`@copy`,`@linear`,`@state`,`@requires`,`@transitions`,`@eq_approx`,`@preserve_unknown`,`@drop_unknown`,`@alias`,`@boundary_checked`,`@ordered`,`@require_integrity`,`@shared`,`@sync`,`@history`,`@durable`,`@quota`,`@pure`,`@deterministic`,`@memo`,`@max_rows`,`@cpu`,`@wasm`,`@gpu`,`@npu`,`@server`,`@client`,`@edge`,`@tier`,`@fresh`,`@required`,`@fallback`,`@diff`,`@zk`,`@trusted_js`,`@wasm_import`,`@unchecked_arith`,`@verify`,`@budget`,`@capability`,`@authority`,`@checkpoint_floor`,`@edge_disclosure`,`@pinned_until`,`@consequential`,`@autonomous`,`@env`,`@render`,`@focus_order`,`@nonmonotone`,`@monotone`,`@locales`,`@plural_rule`,`@keep`,`@effects`,`@uses`,`@history`,`@native`. **Unknown `@x` still *parses*** (only malformed attr → `P-103`); semantics ignored. `@evidence`/`@additive` compiler-emitted.
- **Closures** §9.4. **Function types** §9.6. **Recursion** allowed. `fn` inside `fn`. **No `function`/`def`/`lambda` keyword.**

### 8.10 Typestate `[syntax]` `[checked]`

```ebnf
(* @state on struct + methods *)
"@state" , "(" , upper_ident , { "," , upper_ident } , ")"     (* on struct; also inside body *)
"@requires" , "(" , upper_ident , ")"                          (* on impl fn *)
"@transitions" , "(" , "to" , ":" , upper_ident , ")"         (* on impl fn *)
```

`T-280` uniqueness; `T-281`; runtime typestate. `@state(Next=…, Rejected=…)` (SPEC) aspirational. 

### 8.11 UI / semantic web `[syntax]` `[checked]` `[runs]`

```ebnf
component_decl = "component" , upper_ident , [ param_list ] , [ uses_clause ] , ":" , NEWLINE , INDENT ,
                 { component_member } , DEDENT ;
component_member = "logic" , ":" , NEWLINE , INDENT , { item } , DEDENT
                 | "view" , ":" , view_block
                 | "style" , [ [ "using" ] , upper_ident ] , ":" , style_block
                 | bare_logic_item ;
bare_logic_item  = state_decl | derived_decl | store_decl | effect_decl | invariant_clause
                 | fn_decl | on_stmt | const_decl | let_decl | lens_decl | type_decl | rel_decl | … ;
invariant_clause = "invariant" , ":" , expr , NEWLINE ;

behavior_decl = "behavior" , upper_ident , [ generic_params ] , [ param_list ] , [ uses_clause ] , ":" ,
                NEWLINE , INDENT , { "logic" , ":" , NEWLINE , INDENT , { item } , DEDENT | item } , DEDENT ;
mixin_decl    = "mixin" , upper_ident , [ param_list ] , ":" , style_block ;
(* mixin base form: mixin Name(Base, params…): … *)
view_decl     = "view" , [ upper_ident , [ param_list ] , [ uses_clause ] ] , ":" , view_block ;
tokens_decl   = "tokens" , upper_ident , ":" , NEWLINE , INDENT ,
                { ident , ":" , NEWLINE , INDENT , { ident , ( ":" | "=" ) , expr , NEWLINE } , DEDENT } , DEDENT ;
```

- Facets `logic:` / `view:` / `style [using Theme]:`. `using` optional. `style Theme:`. Params have defaults. `@env`. **`logic:` + bare logic items** allowed. `view` standalone. `mixin` (+ base + params). `tokens` `.bst`. → `bs build` HTML5 + deterministic CSS + JS + `manifest.json`. `A-101–A-112`, `A-201`, `A-203`, `V-301`. §11.

### 8.12 Relations (Datalog) `[syntax]` `[checked]`

```ebnf
rel_decl = "rel" , ident , "(" , [ rel_param , { "," , rel_param } , [ "," ] ] , ")" ,
           ( ":" , ( NEWLINE , block | expr , NEWLINE )
           | ":-" , rel_atom , { "," , [ NEWLINE ] , rel_atom } , NEWLINE ) , [ rel_aggregate ] ;
rel_param = ident , ":" , type_expr | expr ;            (* untyped + literal head args *)
rel_atom  = [ "not" ] , expr ;                          (* relation call, or boolean filter *)
rel_aggregate = "aggregate" , ident , ":" , ident ,
                { "monotone" | "@monotone" | "nonmonotone" | "@nonmonotone" | "support_index" , "=" , bool_lit } , NEWLINE ;
```

```bs
rel anchored(parent: str, child: str): false
rel supports(a, b) :- anchored(a, b)
rel supports(a, c) :- supports(a, b), anchored(b, c)
```

`query(|x| supports("base", x))`, `query(|a, b| rel(a, b))`, `anchored.assert(…)`, `.retract(…)`. **Stratified semi-naive**; negation `not`; unstratifiable `R-604`. `query(|v| rel(...))`. §12.1. **`:-`**.

### 8.13 `session` `[syntax]` `[checked]`

```ebnf
session_decl = "session" , upper_ident , "(" ,
               [ ident , ":" , type_expr , { "," , ident , ":" , type_expr } , [ "," ] ] , ")" , ":" , session_block ;
session_block = NEWLINE , INDENT , { session_stmt } , DEDENT ;
session_stmt  = "choice" , "at" , ident , ":" , NEWLINE , INDENT , { "case" , upper_ident , ":" , session_block } , DEDENT
              | "loop" , ":" , session_block
              | ident , "->" , ident , ":" ,
                ( NEWLINE , INDENT , { session_msg , NEWLINE } , DEDENT | session_msg , NEWLINE ) ;
session_msg   = upper_ident , [ "(" , [ ident , ":" , type_expr , { "," , ident , ":" , type_expr } ] , ")" ] ;
```

`S-701` role/self-send; `S-702` choice determinacy; `S-604` depth; role projection scaffolding; `choice at`; `case`. **Full multiparty endpoint projection aspirational.** §12.2.

### 8.14 `service`, `product`, `catalogue`, `migrate`, `@capability` `[syntax]` `[checked]`

```ebnf
service_decl = "service" , upper_ident , ":" , NEWLINE , INDENT ,
               { "route" , any_str_lit , "to" , upper_ident , NEWLINE
               | { attr , NEWLINE } , [ "async" ] , "fn" , ident , [ generic_params ] , param_list ,
                 [ "->" , type_expr ] , [ uses_clause ] , [ ":" , block_or_inline ] } , DEDENT ;

product_decl = "product" , upper_ident , ":" , NEWLINE , INDENT , { ident , ":" , style_props_block } , DEDENT ;
(* sections: client, server, delivery, limits, staleness, on_stale, edge_disclosure, … *)

catalogue_decl = "catalogue" , upper_ident , [ "@" , ident , ":" , "[" , [ ident , { "," , ident } ] , "]" ] ,
                 ":" , NEWLINE , INDENT , { catalogue_msg } , DEDENT ;
catalogue_msg  = ident , param_list , ":" , ( "plural" | ident ) , ":" , NEWLINE , INDENT ,
                 { ident , "->" , expr , NEWLINE } , DEDENT ;
(* @locales AFTER name BEFORE ':' ; plural arms zero/one/two/few/many/other ; CLDR G-210/G-212 partial *)

migrate_decl = "migrate" , upper_ident , "from" , version_tok , "to" , version_tok , ":" , NEWLINE , INDENT , { stmt } , DEDENT ;
version_tok  = int_lit | float_lit | ident | any_str_lit ;

capability_decl = "@capability" , upper_ident , ":" , NEWLINE , INDENT , { cap_entry } , DEDENT ;
cap_entry = "scope" , ":" , any_str_lit , NEWLINE
          | "grant_source" , ":" , upper_ident , [ arg_list ] , NEWLINE     (* OsGrant | OperatorGrant | ProxyOf *)
          | "ops" , ":" , ident_bracket_list , NEWLINE
          | "attenuation" , ":" , ident_bracket_list , NEWLINE
          | "audit" , ":" , ( ident_bracket_list | ident_list ) , NEWLINE
          | "expires" , ":" , expr , NEWLINE
          | ident , ":" , expr , NEWLINE ;
ident_bracket_list = "[" , [ ident , { "," , ident } , [ "," ] ] , "]" ;
```

`.attenuate`, `.delegate(to: did)`, `.revoke`, `.use_scoped`, `.scoped`, `@authority`, `@checkpoint_floor`, `@edge_disclosure`. `@capability` items cannot be `export`. Semantic depth partial. §12.3–12.5.

### 8.15 `test` & `property` `[syntax]` `[runs]`

```ebnf
test_decl     = "test" , any_str_lit , ":" , block_or_inline ;
property_decl = "property" , any_str_lit , ":" , block_or_inline ;
```

`bs test`. `expect_validation_error:` stmt inside. `expect(...)`, `assert(...)`, `panic`. `@evidence`. `[runs]`

---

## 9. Expressions

Expression-oriented; **16-level precedence** (`grammar.rs`; live order `expr.rs`). `EXPRESSION_PRECEDENCE_CHAIN`.

### 9.1 Operator precedence (tightest → loosest order shown loosest first)

**Ordered loosest (1) → tightest (16):** *(SPEC.md lists tightest→loosest; same set, reconcile bitwise names + `??`.)*

| # | Category | Operators | Associativity / rule |
| :-: | :--- | :--- | :--- |
| 1 | Assignment | `=` `+=` `-=` `*=` `/=` `??=` | right-assoc; **evaluates to `()`**; target `ident`/`.field`/`.0`/`[idx]`; `x = y = z` |
| 2 | Ternary | `cond ? then : else` | right-assoc; speculative vs `?`; same `ExprKind::If` as `if`; §4.3 |
| 3 | Coalescing | `??` | **left-assoc**; `??=`; `Option`/`Result`-null |
| 4 | Logical OR | `or` | left-assoc, **short-circuit**; keyword, not `\|\|` |
| 5 | Logical AND | `and` | left-assoc, **short-circuit**; keyword, not `&&` |
| 6 | Bitwise OR | `\|` | left-assoc (`BitOr`); **not** `bor` |
| 7 | Bitwise XOR | `~` | left-assoc (`BitXor`); **not** `bxor` |
| 8 | Bitwise AND | `&` | left-assoc (`BitAnd`); **not** `band`; unary `&` borrow higher (§9.1#12) |
| 9 | Comparison | `==` `!=` `<` `<=` `>` `>=` | **non-chaining** (`P-104`; `a<b<c` → use `and`); dimensions must match `T-214`; `<`/`>` also delimit generics (§4.4) |
| 10 | Range | `..` `..=` | non-assoc; `a..b`,`a..=b`; exclusive/inclusive |
| 11 | Additive | `+` `-` | left-assoc; unit-compatible `T-214` |
| 12 | Multiplicative | `*` `·` `/` `%` | left-assoc; `·`≡`*`; unit composition; `%` modulo + percent-unit |
| 13 | Unary prefix | `-` `not` `bnot` `&` `&mut` | right-assoc prefix; `not` bool; `bnot` bitwise; `&x`,`&mut x` |
| 14 | Power | `^` | exponent parsed at **unary** level; `2^-1`, `x^-2`; `-2^2 = -(2^2)`; `(2^3)^4`; dimensional `m^2`,`m^(1/2)`,`m^-1`,`s^-1`; `√` none |
| 15 | Postfix | `.field` `.0` `.method<T>(args)` `<T>(args)` `(args)` `[idx]` `?` | left-assoc; **no postfix `!` `P-105`**; `.m<U>(…)` backtracking §4.4 |
| 16 | Primary | literals, idents, `(…)`, `[…]`, struct-lit, `if`, `match`, block, closure, `transaction`, `handle`, `declassify`, `start`, `await`, `query`, `grad`, `panic`, `$tok`, `()`, tuple, `attest`… | atomic |

`SPEC.md` precedence `band→bxor→bor`; live `&→~→|`. `??` live left-assoc (`parse_coalesce`); SPEC says right; reconcile §C. `??=` level 1. `=`/`+=…` not chainable in practice.

### 9.2 Literals

```ebnf
int_lit   = ( hex_int | bin_int | dec_int ) , [ unit_suffix ] ;
hex_int   = "0" , ("x"|"X") , hex_digit , { hex_digit | "_" } ;
bin_int   = "0" , ("b"|"B") , ("0"|"1"|"_") , { "0"|"1"|"_" } ;
dec_int   = digit , { digit | "_" } ;
float_lit = ( dec_int , "." , digit , { digit|"_" } , [ exponent ] | dec_int , exponent ) , [ unit_suffix ] ;
exponent  = ("e"|"E") , [ "+"|"-" ] , digit , { digit } ;
decimal_lit = ( dec_int , "." , digit , {digit|"_"} , [exponent] | dec_int , [exponent] ) , "dec" , [ unit_suffix ] ;   (* unit_suffix after "dec" marginal in live lexer *\)
bool_lit  = "true" | "false" ;
```

- `42`, `0xCAFED00D`, `0xCAFE_D00D`, `0b1010`, `0b1010_0101`, `1_000_000`, `0.9975`, `1.5e-3`, `2.0e-3`, `1e3`. **No `0o`, no leading `.5`, no trailing `1.`.** `.5` not float; `1.` not float; **`1..5`→`1`,`..`,`5`**; **`pair.0`→`.`,`0`**; `1..=5`. **`i64` literals; no integer suffix `i32`/`u64` etc.** Integer overflow `L-102`. `Decimal` via `…dec` (`12.34dec`, `1e2dec`) `[syntax]`; fixed-point storage `[aspirational]`.
- `12.34dec`. `Decimal`. (`dec` then optional unit suffix in grammar; the live lexer reliably lexes `12.34dec`, and only `%`/`°`-style atoms can directly follow `dec`. Grammar also allows `dec_int [exponent] "dec"` e.g. `1e2dec`, but the checker rejects a non-finite/invalid decimal `T-214`.) 

### 9.3 Dimensional unit suffixes `[syntax]` `[checked]` `[runs]`

```ebnf
unit_suffix = "%" | "°" | unit_atom_chain ;        (* °→deg ; %→pct ; NO whitespace *)
unit_atom_chain = unit_atom_pow , { ("*"|"·"|"/") , unit_atom_pow } ;
unit_atom_pow   = known_unit_atom , [ "^" , unit_exponent ] ;
unit_exponent   = [ "-" ] , digit , { digit } | "(" , [ "-" ] , digit , [ "/" , digit , { digit } ] , ")" ;
```

```bs
120m  45deg  45°  50%  5mb  30d  9.81m/s^2  10kg*m/s^2  2m^(1/2)  5s^-1  12.34dec  5m  3hr  100px
```

**Suffix immediately adjacent** (`120 m` invalid). Only **`is_known_unit_atom`** (builtin; §Appendix D) atoms; custom `unit` not suffix-lexed. `m·s⁻¹` superscripts not in *literal* lexing (`5m⁻¹` `L-101`); `m⁻¹`,`s⁻¹`,`m²` in `bs-units::parse_unit` + identifiers. Compound `m/s^2`, `kg*m/s^2`, `m^(1/2)`, `m^(-1)`, `m^-1`. `%`,`°`. `C`,`N`,`J`,`Pa`,`W`,`V`,`ohm`/`Ω`,`K`,`mol`,`cd`,`A`,`mA`,`rad`,`deg`,`turn`,`grad`,`byte`/`B`/`b`,`bit`,`kb`,`kib`,`mb`,`mib`,`gb`,`gib`,`tb`,`tib`,`px`,`rem`,`em`,`vw`,`vh`,`vmin`,`vmax`,`fr`,`pct`,`usd`,`eur`,`gbp`,`jpy`,`hz`,`Hz`,…

### 9.4 Strings, interpolation, raw, bytes, chars `[syntax]`

```ebnf
str_lit = '"' , { str_char | escape | brace_escape | interpolation } , '"' ;
interpolation = "{" , expr , "}" ;          (* nested {} + nested strings + \"…\" inside; pure; no Secret F-501 *)
brace_escape  = "{{" | "}}" | "\{" | "\}" ;
escape = "\" , ( "n" | "r" | "t" | "\" | '"' | "'" | "0" | "u{" , hex_digit , { hex_digit } , "}" ) ;
raw_str_lit = 'r"' , { any_char - '"' } , '"' ;          (* no escapes, no interpolation *)
bytes_lit   = 'b"' , { (any_char - '"' - "\") | escape } , '"' ;  (* UTF-8 bytes + escapes; NOT hex b"0F 1A" *)
char_lit    = "'" , ( (any_char - "'" - "\") | escape ) , "'" ;   (* single char *)
```

`"Hello {name}"`, `"sum {a + b}"`, `"\{literal\}"`, `"{{"`, `"}}"`, `"\u{1F600}"`, `r"…"`, `b"…"`, `'x'`, `'\n'`. Unterminated `L-103`. No `\x`, no `\uXXXX` (only `\u{…}`), no `\0x`. Interpolation **pure + no `Secret`** (`F-501`); not in raw; `\{`/`\}` + `{{`/`}}`. `Str`, `Bytes`, `char`. `[checked]`

### 9.5 Colors `[syntax]`

`oklch(L C H)`, `oklab(L a b)`, `srgb(r g b)`, `p3(…)`, `color`; `%`; **space-separated numeric args, commas optional** (§4.4); e.g. `oklch(65% 0.19 260)`, `oklch(14% 0.01 250)`, `srgb(255 0 0)`. `color`. `[runs]` style. 

### 9.6 `[ … ]` collections & `( … )` `[syntax]`

- **list** `[e, e, …]`, `[]`; **map** `[k: v, …]`, `[:]`, `[k: v]`; **vec2/3/4** `[a, b]`/`[a, b, c]`/… context `[T]`→`vecN<U>`; **tuple** `(a, b, …)`, `(a,)`, `()`, grouping `(e)`; **trailing `,`**; **`$tok`** §9.9.
- **List type** `[T]`; **map type** `[K: V]`; **slice impl** `[T]`. `[syntax]`

### 9.7 Struct literals `[syntax]`

```ebnf
struct_lit = upper_ident , "(" , arg_list_body , ")" ;
arg_list_body = { [ ident , ":" ] , expr , [ "," ] } ;   (* named fields; named required for StructLit *)
```

**StructLit** iff `UpperIdent(` + `ident` + `:` (`peek_n1==Ident && peek_n2==Colon`); **always named-field**, never positional; `Name()` no-field → **constructor call** `ExprKind::Call`, not `StructLit`; `Name(field: v)`. `Priority.Medium`. `[checked]`

### 9.8 Calls & arguments `[syntax]`

```ebnf
arg_list = "(" , { [ ident , ":" ] , expr , [ "," ] } , ")" ;    (* named args; space-numeric §4.4; trailing ',' *)
postfix  = primary , { "." , ( int_lit | ident , [ call_type_args ] , [ arg_list ] )
                     | call_type_args , arg_list | arg_list | "[" , expr , "]" | "?" } ;
call_type_args = "<" , { type_expr , [ "," ] } , ">" ;          (* backtracking: valid only before "(" *)
```

`f(a, b, name: v)`, `f<T>(…)`, `x.m<T>(…)`, `x.m(…)`, `x.field`, `x.0`, `x[i]`, `x?`, `x[a][b].m()`, `f()()`. Named-arg name `ident`. `[checked]`

### 9.9 Design-token reference `[syntax]`

```ebnf
token_ref = "$" , ident , "." , ident ;     (* $group.key *)
```

`$color.accent`, `$space.md`, `$radius.md`, `$type.…`, `$shadow.…`, `$motion.…`, `$breakpoint.…`, `$material.…`, `$border.…`. → `var(--group-key)` + `--bs-group-key`. `[runs]`

### 9.10 Conditionals `[syntax]` `[checked]`

```ebnf
if_expr = "if" , "let" , pattern , "=" , expr , ":" , block_or_inline , [ else_clause ]
        | "if" , expr , "then" , expr , "else" , expr
        | "if" , expr , ":" , block_or_inline , [ else_clause ] ;
else_clause = "else" , ( if_expr | ":" , block_or_inline ) ;
```

**`if c then a else b`** ≡ **`c ? a : b`** ≡ block `if`; `if let`; `else if`; **`elif` only in `view:`**, not expressions; **no truthiness** (`bool`, `T-214`); `else` optional in stmt-position `if`. `ExprKind::If`/`IfLet`. `[checked]`

### 9.11 `match` `[syntax]` `[checked]`

```ebnf
match_expr = "match" , expr , ":" , NEWLINE , INDENT , { case_arm } , DEDENT ;
case_arm   = "case" , pattern , [ "when" , expr ] , ":" , ( block | expr , NEWLINE )
           | "default" , ":" , ( block | expr , NEWLINE ) ;
```

`case`, **not `=>`**; guards `when`; arm `block` or inline; trailing value = arm value. **Exhaustive** closed `enum`/`Option`/`Result` `T-260`; witnesses; `default:` `T-262`; `default` lowers to `_`. `view match` similar `case`/`default` §11. `[checked]`

### 9.12 Closures `[syntax]` `[checked]` `[runs]`

```ebnf
closure = [ "async" ] , ( "||" | "|" , [ closure_param , { "," , closure_param } , [ "," ] ] , "|" ) ,
          ( ":" , block_or_inline | expr ) ;
closure_param = ident , [ ":" , type_expr ] ;      (* no patterns, no defaults *)
```

`|x| x * 2`, `|| 42`, `|a, b| a + b`, `|x: i64| …`, `|x|: …`, `async |x| …`. **No `move`, no `&` capture keyword; no `fn(x){}`.** Body `expr` or `:`block. `for`-callbacks. `[runs]`

### 9.13 Blocks, tail, `?`, `??`, panic `[syntax]` `[checked]`

- **`block`** `NEWLINE INDENT stmt* DEDENT`; **trailing `Stmt::Expr` → `Block::tail`**; `block_or_inline`. `()` `UnitLit`.
- **`?` `Try`:** postfix on `Result`/`Option`; `??`; `??=`; `Result`,`Option`.
- **`panic(expr)`** → `!`; **`!` Never**; **no `throw`/`catch`**; `Result` + `?`. `panic`. `[checked]` `[runs]`
- **`??`:** `a ?? b`; `x ??= y`. **No `!!`.**

### 9.14 Reactive / concurrency / authority expressions `[syntax]` `[checked]` `[runs]`

```ebnf
transaction_expr = "transaction" , ":" , block_or_inline ;
handle_expr      = "handle" , upper_ident , "with" , expr , ":" , block_or_inline ;
async_lambda     = "async" , ("|"…"|" | "||") , (…) ;
start_expr       = "start" , "(" , expr , ")" ;          (* Task<T> *)
await_expr       = "await" , unary ;
(* cancel: NOT keyword / NOT implemented — SPEC-aspirational *)
declassify_expr  = "declassify" , "(" , expr , { "," , ident , ":" , expr } , ")"
                 | "declassify" , [ "at" , ident , "(" , ident , ")" ] , coalesce , [ "," , ident , ":" , any_str_lit ] , [ ":" , expr ] ;
(* call form: declassify(x, to: Public, reason: "…"|why: "…"); clause: declassify [at tier(edge)] x, why: "…"; needs Audit F-502; non-empty C-511; @edge_disclosure C-510 *)
query_expr = "query" , "(" , [ "|" , [ ident_list ] , "|" ] , expr , ")" ;   (* expr = rel call *)
grad_expr  = "grad" , "(" , expr , [ "," , [ ("at"|"@") , ":" ] , expr ] , ")" ;
```

`transaction:`, `handle Cap with handler:`, `declassify…`, `attest` (stmt §10), `query`, `grad`, `start`, `await`, `async`. `@diff`. `Task<T>`,`Stream<T>`,`streamed T`. `[checked]` `[runs]` partial.

---

## 10. Statements & Control Flow `[syntax]` `[checked]`

```ebnf
block_or_inline = block | stmt ;
block = NEWLINE , INDENT , { stmt } , DEDENT ;

stmt = let_decl | state_decl | derived_stmt | effect_decl | on_stmt | attest_stmt
     | expect_val_err_stmt | "return" , [ expr ] , NEWLINE
     | "break" , [ ident ] , NEWLINE | "continue" , NEWLINE
     | for_stmt | while_stmt | loop_stmt | labeled_block
     | transaction_expr | handle_stmt | expr , NEWLINE ;
(* NOTE: no const at stmt level; no let-pattern; 'break' has no value *)

derived_stmt = "derived" , ident , [ ":" , type_expr ] , "=" , ( expr , NEWLINE | block ) ;
on_stmt      = "on" , hook_name , { "(" , [ hook_arg , { "," , hook_arg } ] , [ "," ] , ")" } , [ "when" , expr ] , ":" , block_or_inline ;
hook_name    = ident , { "." , ident } ;      (* also 'on' + optional ':' in views *)
hook_arg     = ident , [ ":" , type_expr ] ;
attest_stmt  = "attest" , "(" , expr , "," , "as" , ":" , upper_ident , { "," , ident , ":" , expr } , ")" , NEWLINE ;
(* evidence:…, audit:…; as: Trusted F-504; needs evidence + Audit; F-503/F-505 *)
expect_val_err_stmt = "expect_validation_error" , ":" , block_or_inline ;

for_stmt   = "for" , [ "await" ] , pattern , "in" , expr , [ "key" , "=" , expr ] , ":" , block_or_inline ;
while_stmt = "while" , [ "let" , pattern , "=" ] , expr , ":" , block_or_inline ;
loop_stmt  = "loop" , ":" , block_or_inline ;
labeled_block = ident , ":" , block ;            (* desugars to labelled loop; 'break label' *)

transaction = "transaction" , ":" , block_or_inline ;
handle_stmt = "handle" , upper_ident , "with" , expr , ":" , block_or_inline
            | "handle" , expr , ":" , NEWLINE , INDENT , { "with" , expr , NEWLINE } , DEDENT ;
(* handle Cap with handler: …  capability substitution; handle Target: with … component/target form *)
```

- `let`/`let mut` stmt. **`return [e]`.** **`break [label]`.** **`continue`.** `for`,`for await`,`key=`,`while`,`while let`,`loop`,**labeled**,`transaction`,`handle`,`on`,`effect`,`attest`,`expect_validation_error`,expr. **`for`/`while`/`loop` produce `()`.** `match`/`if`/`handle`/`transaction` are exprs. `on` hooks (`on click`, `on:click`, `on.remove`, `on commit`, `on render`, …; `when`).
- **Capability closed set (`KNOWN_CAPABILITIES`, 20):** `Clock`, `Random`, `Net`, `Storage`, `Clipboard`, `Camera`, `Microphone`, `SpatialSensor`, `Haptics`, `Gpu`, `Npu`, `Identity`, `Audit`, `Files`, `Process`, `Deploy`, `Pedersen`, `Console`, `Fs`, `Env`. (+ `Fs`,`Console`,`Env`,`Pedersen`; `Security`/`Pedersen` namespaces; **not** `Security` cap; `E-405`.) **`handle` monotonic narrowing `E-402`; `E-401`; `E-403`.** `.attenuate/.delegate/.revoke`. `bs --sandbox --allow …`.

---

## 11. Patterns `[syntax]` `[checked]`

```ebnf
pattern = atom_pattern , { "|" , atom_pattern } ;          (* alternation; Pattern::Alt *)
atom_pattern =
    "_"                                                    (* wildcard *)
  | "-" , atom_pattern                                     (* negative numeric literal *)
  | int_lit , [ (".."|"..=") , add ]                       (* integer or integer-range *)
  | float_lit | bool_lit | char_lit | str_lit              (* str_lit: no interp; nested {}→literal *)
  | "(" , [ pattern , { "," , pattern } , [ "," ] ] , ")"  (* tuple *)
  | "[" , [ pattern , { "," , pattern } , [ "," ] ] , "]"  (* list *)
  | upper_ident , [ "." , upper_ident ] , [ "(" , pat_list , ")" ]   (* variant; Enum.Variant *)
  | upper_ident , "{" , [ struct_pat_fields ] , "}"        (* struct; NOT bare ident{…} *)
  | ident , "@" , atom_pattern                             (* bind-at *)
  | ident , ":" , type_expr                                (* type-test / refinement narrowing *)
  | ident ;                                                (* variable binding *)
pat_list          = [ pattern , { "," , pattern } , [ "," ] ] ;
struct_pat_fields = ".." | ident , [ ":" , pattern ] , { "," , (".." | ident , [ ":" , pattern ]) } , [ "," ] ;
```

- **`case`, `match`, `if let`, `while let`, `for`.** `_`,`ident`,literals,`Some`,`None`,`Ok`,`Err`,`Variant`,`Enum.Variant`,`Variant(…)`,`Struct{…}`,`(…)`,`[…]`,`x @ p`,`x: type`,`a|b`, int `..`/`..=`,`..` rest. **No `=>`.** **No `null`.** **No `throw`.** `[checked]` `T-260` exhaustiveness. String patterns don't interpolate. `pattern = atom_pattern,{|atom_pattern}`.

---

## 12. Types (Syntax) `[syntax]` `[checked]`

```ebnf
type_expr   = type_primary , { "?" } ;      (* '??' token splits — see §0.4 *)
type_primary =
    "!"                                     (* Never *)
  | "(" , ")"                               (* Unit () *)
  | "(" , type_expr , ")"                   (* grouping *)
  | "(" , type_expr , "," , type_expr , { "," , type_expr } , [ "," ] , ")"  (* tuple *)
  | "[" , type_expr , "]"                   (* list *)
  | "[" , type_expr , ":" , type_expr , "]" (* map *)
  | "&" , [ "mut" ] , type_expr             (* shared / exclusive borrow *)
  | "streamed" , type_expr                  (* timestamped streamed value *)
  | "fn" , "(" , [ type_expr , { "," , type_expr } , [ "," ] ] , ")" , [ "->" , type_expr ] , [ uses_clause ]
  | unit_or_named_type ;
unit_or_named_type = ident , { unit_op_tail } , [ type_args ] ;
unit_op_tail = ("*"|"/") , ident | "^" , ( [ "-" ] , int_lit | "(" , [ "-" ] , int_lit , [ "/" , int_lit ] , ")" ) ;
type_args = "<" , { type_arg , [ "," ] } , ">" ;
type_arg  = int_lit | ("by"|"index"|"max") , [ ":" ] | type_expr ;
```

### 12.1 Primitives `[checked]`

`bool` (no truthiness); `i8 i16 i32 i64` (alias `int`); `u8 u16 u32 u64 usize`; `f32 f64` (alias `float`); **`i64`↛`f64` no implicit widening `T-271`, `.to_f64()`**; `str` (`str<N>`,`str<Untrusted|Validated|Trusted|Internal>`), `bytes`/`Bytes`(`Bytes<N>`), `char`, `date`, `time`, `datetime`, `duration`, `color`, `did`, `PublicKey`, `Signature`, `hash<T>`, `ZkProof`, `()`, `!`, `Decimal`/`decimal` (`Value::Decimal`; storage aspirational), `Nat`, `uid<T>`, `Never`. `[aspirational]` some.

### 12.2 Collections & wrappers

`[T]`; `[K: V]`; `Set<T>`; `table<T by k [, max: n]>` (`max`,`by`,`index`); `Queue<T>`; `Grid<T>`; `Rope<str>`; `vec2<U> vec3<U> vec4<U>`; `quat`; `mat3`; `mat4`; `Option<T>`,`T?`; `Result<T,E>`; `Linear<T>`; `Cap<C>`; `&T`,`&mut T`; `Task<T>`,`Stream<T>`,`streamed T`; `Saw`; `Pinned<T>`. `[checked]` subset.

### 12.3 Units as types `[checked]`

Unit-expression types: `m`, `m/s`, `m/s^2`, `kg*m/s^2`, `m^2`, `m^(1/2)`, `m^-1`, `s^-1`, `m^(-1)`, `m⁻¹`, `m²`, `deg`,`rad`,`usd`,`eur`,`px`,`%`,`pct`,`byte`,…; composed `*`,`/`,`^`; `T-214`; custom `unit`. No implicit scale across *different* dimensions; `5m+20cm→5.2m`. 

### 12.4 Refinements `[checked]`

`type X = T where P` (§8.4); `str<N>`,`Bytes<N>`,`table<…, max: N>`,`@budget`,`@verify`; `Untrusted/Validated/Trusted`; `Secret<T>`,`Tainted<T>`,`str<Untrusted>`,`Internal`,`Public`; `Public<Internal<Secret`, `Untrusted<Validated<Trusted`. `F-501…F-505`,`C-510`,`C-511`. `Cap`,`Linear`,`@linear`,`@copy`,`@state`,`@requires`,`@transitions`. `migrate`. `[checked]` partial.

### 12.5 Function types `[syntax]`

`fn(params) -> ret uses {…}`; `fn(T) -> U`, `fn() -> !`, `async`. 

### 12.6 Generics `[syntax]`

`generic_params`; `generic_param = ident , [ ":" , bound , { "+" , bound } ]`; `impl<T>`, `struct X<T>`, `enum E<T>`, `trait T<T>`, `fn f<T>`, `type A<T>`, `Foo<T>`, `Foo<int>`, `Foo<m/s^2>`, `table<Row by k, max: N>`. Coherence. `Self`. `[checked]` partial.

---

## 13. Declarative UI & Styling `[syntax]` `[checked]` `[runs]`

### 13.1 `view:` tree

```ebnf
view_block = NEWLINE , INDENT , { view_node } , DEDENT ;
view_node  = view_for | view_if | view_match | view_let | view_slot | view_use | view_direct_component | view_text | view_element ;
view_for   = "for" , pattern , "in" , expr , [ "key" , ("="|":") , expr ] , ":" , view_block ;
view_if    = "if" , expr , ":" , view_block , { ("elif"|"else" "if") , expr , ":" , view_block } , [ "else" , ":" , view_block ] ;
view_match = "match" , expr , ":" , NEWLINE , INDENT , { ("case" , pattern | "default") , ":" , view_block } , DEDENT ;
view_let   = "let" , [ "mut" ] , ident , [ ":" , type_expr ] , "=" , expr , NEWLINE ;
view_slot  = "slot" , [ ident ] , ( ":" , view_block | NEWLINE ) ;                  (* slot … *)
view_use   = "use" , upper_ident , [ arg_list ] , ( ":" , view_block | NEWLINE ) ;  (* use … *)
view_direct_component = upper_ident , ( arg_list , [ ":" , view_block ] | ":" , view_block ) ;
view_text  = ( any_str_lit | "{" , expr , "}" ) , NEWLINE ;
view_element = ident , { "." , ident } , [ "[" , inline_attrs_bracket , "]" ] , [ "(" , inline_attrs_paren , ")" ] ,
               { inline_element_tail } , [ ":" , ( view_element_body | view_node ) ] ;
inline_element_tail = any_str_lit | "{" , expr , "}" | "on" , ":" , hook_mod , "=" , expr | ident , "=" , expr ;
inline_attrs_bracket = inline_attr , { "," , inline_attr } , [ "," ] ;
inline_attrs_paren   = ( inline_attr | expr ) , { "," , ( inline_attr | expr ) } , [ "," ] ;
inline_attr = "on" , [ ":" ] , hook_mod , ("="|":") , expr | "bind" , (":"|"=") , expr | ident , (":"|"=") , expr ;
hook_mod    = ident , { "." , ident } ;                  (* e.g. on:click.prevent *)
view_element_body = NEWLINE , INDENT , { view_body_item } , DEDENT ;
view_body_item = "use" , upper_ident , [ arg_list ] , (" :" , view_block | NEWLINE)
              | "on" , [ ":" ] , hook_mod , [ param_list ] , ("=" , expr , NEWLINE | ":" , block_or_inline)
              | "bind" , (":"|"=") , expr , NEWLINE | ident , ":" , expr , NEWLINE | view_node ;
```

- **Element** `tag.class.klass`, `[attr=val]`, `(props/positional)`, text `"..."`/`{expr}`, `on:hook(params)=/:`, `on hook`, `bind=`, `key=`, `ref`, `tabindex`, `when`, `use`, `slot`, `@focus_order`, `@render`, common `label`/`aria_label`/`class`/`kind`/`href`/… ; `text` positional; hyphenated attr names; `on:hook.mod`; `elif`. **`key=`** required reactive loops `V-301`.
- Semantic elements + a11y §13.3. `[checked]` `A-*`. 

### 13.2 `style:` `[syntax]`

```ebnf
style_block = NEWLINE , INDENT , { style_item } , DEDENT ;
style_item  = "@env" , "(" , env_cond , { "," , env_cond } , ")" , ":" , style_block      (* any @… keyword prefixed *)
            | "use" , upper_ident , [ arg_list ] , NEWLINE
            | "when" , style_cond , ":" , style_props_block
            | style_selector , ":" , NEWLINE , INDENT ,
              { "when" , style_cond , ":" , style_props_block | "use" , upper_ident , [ arg_list ] , NEWLINE | ident , ":" , expr , NEWLINE } , DEDENT
            | ident , ":" , expr , NEWLINE ;
style_props_block = NEWLINE , INDENT , { ident , ":" , expr , NEWLINE } , DEDENT ;
style_selector = ("." , selector_part | ident , { "." , selector_part }) ;   (* .class, tag.class, … *)
selector_part  = ident , { "-" , ident } ;
style_cond = ["."|":"] , selector_part ;             (* .selected, :hover, :focus-visible, :pressed, :active, :disabled, :invalid, :dragging *)
env_cond  = ident , [ (" :"|"<"|"<="|">"|">="|"=="|"!="|"=") , { env_atom } ] ;
env_atom  = ident | number_lit | bool_lit | "." | ":" | "(" , { env_atom } , ")" ;
```

`@env(...)`. `use Mixin(...)`. Five-tier cascade §13.3. CSS lowering. `mixin`. `$tokens`. `layout:`. `when`. `@env`. **Property names accept keywords**; `_`→`-`; `bg`→`background`; `size`→`min-height`; `grow`→`flex-grow`; `layout`→grid/flex. `[runs]`

### 13.3 Five-tier cascade, layout, a11y, tokens `[checked]` `[runs]`

1. tokens & base → 2. composed `use` mixins → 3. `@env` → 4. component `when .state` → 5. interaction `when :hover` etc.
**Layout solvers** `layout:` `stack(vertical|horizontal,gap:,align:,justify:,wrap:)`,`grid(cols:,rows:,gap:,areas:,auto_flow:)`,`flow(wrap:,gap:,align:)`,`pin(top:,right:,bottom:,left:)`,`orbit(center:,radius:,start_angle:,sweep:)`,`free(x:,y:,z:,rotation:)`,`overlay(layer:)`. `[aspirational]` subset. **A11y `A-101–A-112`,`A-201`,`A-203`,`V-301`,`A-109`,`A-110`,`A-111`,`A-112`,`A-104`,`A-105`,`A-106`,`A-107`,`A-108`,`A-103`,`A-102`,`A-101`.** `oklch` contrast `A-110`. reduced-motion `A-203`. **Tokens** `color space radius shadow border type material motion breakpoint`. `.bst`. `--group-key` + `--bs-group-key`. `tokens` `:`/`=`. `using`. 

---

## 14. Canonical Formatting — `bs fmt` `[runs]`

`bs fmt [--check]`; zero-config; **idempotent**; **round-trip re-parse**. (`crates/bs-syntax/src/fmt.rs`.)

1. **Reject** leading `\t` `P-102`; **require valid AST** first.
2. **`L-105`**: discriminating header tokens (`@tier`,`state … at`,`uses {`,…) stay on header line.
3. **4-space** indentation to nesting; **strip trailing whitespace**; continuation +4.
4. **Header:** leading `#` comments → `module` → **imports sorted+deduped, 3 tiers**: `std/…` → bare package → `./`/`../`. blank lines.
5. **Blank lines:** ≤1 consecutive; blank before major top-level decl; major set `fn/async fn/export/struct/enum/trait/impl/component/view/behavior/mixin/service/session/product/catalogue/tokens/rel/unit/type/const/capability/test/property/validator`.
6. Preserve strings; single trailing `\n`. **Canonical output re-parses.**

---

## 15. Syntax-Level Diagnostic Codes `[checked]`

(Full catalog: `crates/bs-diagnostics`, `CHECKER-STATUS.md`, book Appendix F. **Syntax** codes below. `X-NNN`, `BsError`.)

| Code | Phase | Meaning |
| :--- | :--- | :--- |
| `L-101` | lexer | unexpected character; stray `\`; **`/* */` forbidden**; BOM; `⁻`/superscript where not allowed; `/*` |
| `L-102` | lexer | malformed number (`0x`,`0b`,float,int range) |
| `L-103` | lexer | unterminated string/raw/byte/char/`{…}` interpolation; bad escape; invalid `\u{…}` scalar |
| `L-104` | grammar | leading-token pair collision in a context class (`grammar.rs`, T1) |
| `L-105` | formatter | discriminating declaration token split after line break / off header line |
| `P-101` | layout | inconsistent dedent (not matching any open block) |
| `P-102` | layout/fmt | `\t` in leading indentation |
| `P-103` | parser | unexpected token / structural syntax error |
| `P-104` | parser | chained comparison `a < b < c` (use `and`) |
| `P-105` | parser | postfix `!` in expression (use `not`/`?`) |
| `N-201` | resolve | undefined / shadowing name; (`E-405` unknown capability; `N-202` module ambiguity; `U-201` unit atom; `U-202` unit expr) |
| `V-301` | domain | reactive `for` loop missing `key=` |
| `A-101…A-207` | domain | accessibility/style checks |
| `T-*` `O-*` `E-*` `F-*` `R-*` `S-*` `G-*` `C-*` `K-*` `X-*` | checker/runtime | types `T-214/T-271/T-260/T-262/T-471/T-472/T-509/T-617/T-618`, ownership `O-301/O-320/O-311…`, effects `E-401…E-405`, flow `F-501…F-505/C-510/C-511`, reactive `R-601…R-604`, sessions `S-*`, catalogue `G-210/G-212`, canonical `C-501…C-506`, `K-503`, … (not syntax) |

---

## Appendix A — Complete Grammar (EBNF)

*(ISO/IEC 14977; `?` postfix optional would clash, so optionality `[ ]`; terminals `"…"`. Synthetic `NEWLINE/INDENT/DEDENT/EOF`. See per-section above for semantics.)*

```ebnf
(* —— lexical —— *)
digit = "0"|…|"9" ; hex_digit = digit|"a".."f"|"A".."F" ;
newline = ["\r"] , "\n" ; any_char = ? any Unicode scalar ? ;
unicode_alphabetic = ? char::is_alphabetic ? ; unicode_alphanumeric = ? char::is_alphanumeric ? ;
unicode_upper = unicode_alphabetic , ? char::is_uppercase ? ; unicode_lower = unicode_alphabetic - unicode_upper ;
ident_start = "_" | unicode_alphabetic ; ident_continue = "_" | unicode_alphanumeric | superscript ;
superscript = "⁻"|"⁰"|"¹"|"²"|"³"|"⁴"|"⁵"|"⁶"|"⁷"|"⁸"|"⁹" ;
ident = ident_start , { ident_continue } ; upper_ident = unicode_upper , { ident_continue } ; lower_ident = ident_start - unicode_upper , { ident_continue } ;
keyword = ? 85 reserved + true/false, see §3 ? ;
line_comment = "#" , { any_char - newline } , newline ;
doc_comment = "###" , [" "] , { any_char - newline } , newline ;
string_part = ? any except '"' '\' '{' '}' ? | escape | brace_escape | interpolation ;
escape = "\" , ("n"|"r"|"t"|"\"|'"'|"'"|"0"|"u{" , hex_digit , {hex_digit} , "}") ;
brace_escape = "{{" | "}}" | "\{" | "\}" ; interpolation = "{" , expr , "}" ;
str_lit = '"' , { string_part } , '"' ; raw_str_lit = 'r"' , { any_char - '"' } , '"' ;
bytes_lit = 'b"' , { (any_char - '"' - "\") | escape } , '"' ; char_lit = "'" , ( (any_char - "'" - "\") | escape ) , "'" ;
any_str_lit = str_lit | raw_str_lit ;
int_lit = ( hex_int | bin_int | dec_int ) , [ unit_suffix ] ;
hex_int = "0" ("x"|"X") hex_digit {hex_digit|"_"} ; bin_int = "0" ("b"|"B") ("0"|"1"|"_") {("0"|"1"|"_")} ; dec_int = digit {digit|"_"} ;
float_lit = ( dec_int "." digit {digit|"_"} [exponent] | dec_int exponent ) , [ unit_suffix ] ;
exponent = ("e"|"E") [("+"|"-")] digit {digit} ;
decimal_lit = ( dec_int "." digit {digit|"_"} [exponent] | dec_int [exponent] ) , "dec" , [ unit_suffix ] ;
unit_suffix = "%" | "°" | unit_atom_pow , { ("*"|"·"|"/") , unit_atom_pow } ;
unit_atom_pow = known_unit_atom , [ "^" , unit_exponent ] ;
unit_exponent = [ "-" ] digit {digit} | "(" [ "-" ] digit [ "/" digit {digit} ] ")" ;
known_unit_atom = ? bs-units::is_known_unit_atom, see Appendix D ? ;
literal = int_lit | float_lit | decimal_lit | bool_lit | char_lit | str_lit | raw_str_lit | bytes_lit ;
bool_lit = "true" | "false" ;
continuation = ? §4.1 ? ;
token_ref = "$" , ident , "." , ident ;

(* —— layout —— *)
INDENT = ? push indent ? ; DEDENT = ? pop indent ? ; NEWLINE = ? end of logical line ? ; EOF ;

(* —— program —— *)
program = [ module_decl ] , { import_decl } , { item } , EOF ;
module_decl = "module" , module_path , NEWLINE ; module_path = ident , { "/" , ident } ;
import_decl = "import" , ( "{" , [ import_item , { "," , import_item } , [","] ] , "}" , "from" , any_str_lit
                       | "*" , "as" , ident , "from" , any_str_lit | ident , "from" , any_str_lit | any_str_lit ) , NEWLINE ;
import_item = ["type"] , ident , ["as" , ident] ;
item = { doc_comment } , ( capability_decl | { attr , NEWLINE } , ["export"] , decl_or_stmt ) ;
attr = "@" , ident , [ "(" , [ attr_arg , {"," , attr_arg} , [","] ] , ")" ] ; attr_arg = [ident , ":"] , expr ;
decl_or_stmt = const_decl | let_decl | state_decl | store_decl | derived_decl | lens_decl | effect_decl
             | unit_decl | type_decl | validator_decl | struct_decl | enum_decl | trait_decl | impl_decl | fn_decl
             | component_decl | behavior_decl | mixin_decl | view_decl | tokens_decl | rel_decl | session_decl
             | service_decl | product_decl | catalogue_decl | migrate_decl | test_decl | property_decl | capability_decl | stmt ;

const_decl = "const" , ident , [":" , type_expr] , "=" , expr , NEWLINE ;
let_decl   = "let" , ["mut"] , ident , [":" , type_expr] , "=" , expr , NEWLINE ;
state_decl = "state" , ident , [":" , type_expr] , ["at" , ident] , "=" , expr , NEWLINE ;
store_decl = "store" , ident , [":" , type_expr] , "=" , expr , NEWLINE , [ INDENT , { store_clause } , DEDENT ] ;
store_clause = "invariant" , ":" , expr , NEWLINE | "on" , "remove" , ":" , "cascade" , "(" , ident , "via" , ident , ")" , NEWLINE ;
derived_decl = "derived" , ident , [":" , type_expr] , "=" , ( expr , NEWLINE | block ) ;
lens_decl = "lens" , ident , [":" , type_expr] , "=" , expr , NEWLINE ;
effect_decl = "effect" , [ "on" , ident_list | "(" , ident_list , ")" ] , ["when" , expr] , ":" , block_or_inline ;
ident_list = ident , { "," , ident } , [","] ;
unit_decl = "unit" , ident , "=" , unit_rhs , NEWLINE ; unit_rhs = { ident | number_lit | "*"|"·"|"/"|"^"|"("|")" } ;
type_decl = "type" , upper_ident , [generic_params] , "=" , type_expr , ["where" , expr] , NEWLINE ;
validator_decl = "validator" , upper_ident , "." , ident , param_list , ["->" , type_expr] , [cost_clause] ,
                 ( ":" , block_or_inline | NEWLINE , INDENT , [cost_clause , NEWLINE] , {stmt} , DEDENT ) ;
cost_clause = "cost" , ":" , ["<="] , expr , [ident] ;
struct_decl = "struct" , upper_ident , [generic_params] , ":" , NEWLINE , INDENT ,
              { {attr , NEWLINE} , ident , ":" , type_expr , ["=" , expr] , NEWLINE } , {attr , NEWLINE} , DEDENT ;
enum_decl = "enum" , upper_ident , [generic_params] , ["open"] , ":" , NEWLINE , INDENT ,
            { upper_ident , [ "(" , [enum_field , {"," , enum_field} , [","] ] , ")" ] , NEWLINE } , DEDENT ;
enum_field = [ident , ":"] , type_expr ;
trait_decl = "trait" , upper_ident , [generic_params] , ":" , NEWLINE , INDENT , { "type" , upper_ident , NEWLINE | trait_fn } , DEDENT ;
trait_fn = ["async"] , "fn" , ident , [generic_params] , param_list , ["->" , type_expr] , [uses_clause] , [ ":" , block_or_inline | "=" , expr , NEWLINE ] ;
impl_decl = "impl" , [generic_params] , upper_ident , [generic_params] , ["for" , (upper_ident | "[" , ident , "]") , [generic_params]] ,
            ":" , NEWLINE , INDENT , { [doc_comment] , {attr , NEWLINE} , fn_decl } , DEDENT ;
fn_decl = ["async"] , "fn" , ident , [generic_params] , param_list , ["->" , type_expr] , [uses_clause] , ( ":" , block_or_inline | "=" , expr , NEWLINE ) ;
param_list = "(" , [ param , {"," , param} , [","] ] , ")" ; param = ident , [":" , type_expr] , ["=" , expr] ;
generic_params = "<" , [ generic_param , {"," , generic_param} , [","] ] , ">" ; generic_param = ident , [ ":" , ident , {"+" , ident} ] ;
uses_clause = "uses" , "{" , [ ("*"|ident) , {"," , ("*"|ident)} , [","] ] , "}" ;
test_decl = "test" , any_str_lit , ":" , block_or_inline ; property_decl = "property" , any_str_lit , ":" , block_or_inline ;
migrate_decl = "migrate" , upper_ident , "from" , version_tok , "to" , version_tok , ":" , NEWLINE , INDENT , {stmt} , DEDENT ;
version_tok = int_lit | float_lit | ident | any_str_lit ;

(* —— statements —— *)
block_or_inline = block | stmt ; block = NEWLINE , INDENT , {stmt} , DEDENT ;
stmt = let_decl | state_decl | derived_stmt | effect_decl | on_stmt | attest_stmt | expect_val_err_stmt
     | "return" , [expr] , NEWLINE | "break" , [ident] , NEWLINE | "continue" , NEWLINE
     | for_stmt | while_stmt | loop_stmt | labeled_block | transaction_expr | handle_stmt | expr , NEWLINE ;
derived_stmt = "derived" , ident , [":" , type_expr] , "=" , ( expr , NEWLINE | block ) ;
on_stmt = "on" , hook_name , { "(" , [hook_arg , {"," , hook_arg} , [","]] , ")" } , ["when" , expr] , ":" , block_or_inline ;
hook_name = ident , {"." , ident} ; hook_arg = ident , [":" , type_expr] ;
attest_stmt = "attest" , "(" , expr , "," , "as" , ":" , upper_ident , {"," , ident , ":" , expr} , ")" , NEWLINE ;
expect_val_err_stmt = "expect_validation_error" , ":" , block_or_inline ;
for_stmt = "for" , ["await"] , pattern , "in" , expr , ["key" , "=" , expr] , ":" , block_or_inline ;
while_stmt = "while" , ["let" , pattern , "="] , expr , ":" , block_or_inline ;
loop_stmt = "loop" , ":" , block_or_inline ; labeled_block = ident , ":" , block ;
transaction_expr = "transaction" , ":" , block_or_inline ;
handle_stmt = "handle" , upper_ident , "with" , expr , ":" , block_or_inline
            | "handle" , expr , ":" , NEWLINE , INDENT , {"with" , expr , NEWLINE} , DEDENT ;

(* —— expressions (16 levels; loosest first) —— *)
expr = assignment ;
assignment = ternary , [ ("="|"+="|"-="|"*="|"/="|"??=") , assignment ] ;
ternary = coalesce , [ "?" , coalesce , ":" , ternary ] ;
coalesce = logical_or , {"??" , logical_or} ;
logical_or = logical_and , {"or" , logical_and} ;
logical_and = bit_or , {"and" , bit_or} ;
bit_or = bit_xor , {"|" , bit_xor} ; bit_xor = bit_and , {"~" , bit_and} ; bit_and = cmp , {"&" , cmp} ;
cmp = range , [ ("=="|"!="|"<"|"<="|">"|">=") , range ] ;          (* non-chaining P-104 *)
range = add , [ (".."|"..=") , add ] ; add = mul , {("+"|"-") , mul} ; mul = unary , {("*"|"·"|"/"|"%") , unary} ;
unary = ("-"|"not"|"bnot"|"&"|"&mut") , unary | power ;
power = postfix , ["^" , unary] ;
postfix = primary , { "." , ( int_lit | ident , [call_type_args] , [arg_list]) | call_type_args , arg_list | arg_list | "[" , expr , "]" | "?" } ;
call_type_args = "<" , { type_expr , [","] } , ">" ;                (* backtracking before "(" *)
arg_list = "(" , { [ident , ":"] , expr , [","] } , ")" ;
primary = literal | token_ref | ident
        | struct_lit | "(" , [ expr , {"," , expr} , [","] ] , ")"
        | "[" , "]" | "[" , ":" , "]" | "[" , expr , ":" , expr , {"," , expr , ":" , expr} , [","] , "]"
        | "[" , expr , {"," , expr} , [","] , "]"
        | if_expr | match_expr | closure
        | transaction_expr | handle_expr | declassify_expr
        | "start" , "(" , expr , ")" | "await" , unary
        | query_expr | grad_expr | "panic" , "(" , expr , ")" ;
struct_lit = upper_ident , "(" , arg_list_body , ")" ; arg_list_body = { [ident , ":"] , expr , [","] } ;
if_expr = "if" , "let" , pattern , "=" , expr , ":" , block_or_inline , [else_clause]
        | "if" , expr , "then" , expr , "else" , expr | "if" , expr , ":" , block_or_inline , [else_clause] ;
else_clause = "else" , ( if_expr | ":" , block_or_inline ) ;
match_expr = "match" , expr , ":" , NEWLINE , INDENT , {case_arm} , DEDENT ;
case_arm = "case" , pattern , ["when" , expr] , ":" , (block | expr , NEWLINE) | "default" , ":" , (block | expr , NEWLINE) ;
closure = ["async"] , ( "||" | "|" , [closure_param , {"," , closure_param} , [","]] , "|" ) , ( ":" , block_or_inline | expr ) ;
closure_param = ident , [":" , type_expr] ;
handle_expr = "handle" , upper_ident , "with" , expr , ":" , block_or_inline ;
declassify_expr = "declassify" , "(" , expr , {"," , ident , ":" , expr} , ")"
                | "declassify" , ["at" , ident , "(" , ident , ")"] , coalesce , ["," , ident , ":" , any_str_lit] , [":" , expr] ;
query_expr = "query" , "(" , ["|" , [ident_list] , "|"] , expr , ")" ;
grad_expr = "grad" , "(" , expr , ["," , [("at"|"@") , ":"] , expr] , ")" ;

(* —— patterns —— *)
pattern = atom_pattern , {"|" , atom_pattern} ;
atom_pattern = "_" | "-" , atom_pattern | int_lit , [(".."|"..=") , add] | float_lit | bool_lit | char_lit | str_lit
             | "(" , [pattern , {"," , pattern} , [","]] , ")" | "[" , [pattern , {"," , pattern} , [","]] , "]"
             | upper_ident , ["." , upper_ident] , ["(" , pat_list , ")"] | upper_ident , "{" , [struct_pat_fields] , "}"
             | ident , "@" , atom_pattern | ident , ":" , type_expr | ident ;
pat_list = [pattern , {"," , pattern} , [","]] ;
struct_pat_fields = ".." | ident , [":" , pattern] , {"," , (".."|ident , [":" , pattern])} , [","] ;

(* —— types —— *)
type_expr = type_primary , {"?"} ;
type_primary = "!" | "(" , ")" | "(" , type_expr , ")" | "(" , type_expr , "," , type_expr , {"," , type_expr} , [","] , ")"
             | "[" , type_expr , "]" | "[" , type_expr , ":" , type_expr , "]" | "&" , ["mut"] , type_expr
             | "streamed" , type_expr | "fn" , "(" , [type_expr , {"," , type_expr} , [","]] , ")" , ["->" , type_expr] , [uses_clause]
             | unit_or_named_type ;
unit_or_named_type = ident , { unit_op_tail } , [type_args] ;
unit_op_tail = ("*"|"/") , ident | "^" , ([ "-" ] , int_lit | "(" , [ "-" ] , int_lit , ["/" , int_lit] , ")" ) ;
type_args = "<" , { type_arg , [","] } , ">" ; type_arg = int_lit | ("by"|"index"|"max") , [":"] | type_expr ;

(* —— UI / style / tokens (abridged; full in §13) —— *)
component_decl = "component" , upper_ident , [param_list] , [uses_clause] , ":" , NEWLINE , INDENT , {component_member} , DEDENT ;
component_member = "logic" , ":" , NEWLINE , INDENT , {item} , DEDENT | "view" , ":" , view_block
                 | "style" , [[ "using" ] , upper_ident] , ":" , style_block | bare_logic_item ;
behavior_decl = "behavior" , upper_ident , [generic_params] , [param_list] , [uses_clause] , ":" , NEWLINE , INDENT ,
                { "logic" , ":" , NEWLINE , INDENT , {item} , DEDENT | item } , DEDENT ;
mixin_decl = "mixin" , upper_ident , [param_list] , ":" , style_block ;
view_decl = "view" , [ upper_ident , [param_list] , [uses_clause] ] , ":" , view_block ;
view_block = NEWLINE , INDENT , {view_node} , DEDENT ;                       (* see §13.1 *)
style_block = NEWLINE , INDENT , {style_item} , DEDENT ;                     (* see §13.2 *)
tokens_decl = "tokens" , upper_ident , ":" , NEWLINE , INDENT ,
              { ident , ":" , NEWLINE , INDENT , { ident , (":"|"=") , expr , NEWLINE } , DEDENT } , DEDENT ;

(* —— domain DSLs (abridged; full in §8.12–8.14) —— *)
rel_decl = "rel" , ident , "(" , [rel_param , {"," , rel_param} , [","]] , ")" ,
           ( ":" , (NEWLINE , block | expr , NEWLINE) | ":-" , rel_atom , {"," , [NEWLINE] , rel_atom} , NEWLINE ) , [rel_aggregate] ;
rel_param = ident , ":" , type_expr | expr ; rel_atom = ["not"] , expr ;
rel_aggregate = "aggregate" , ident , ":" , ident , { "monotone"|"@monotone"|"nonmonotone"|"@nonmonotone"|"support_index" , "=" , bool_lit } , NEWLINE ;
session_decl = "session" , upper_ident , "(" , [ident , ":" , type_expr , {"," , ident , ":" , type_expr} , [","]] , ")" , ":" , session_block ;
service_decl = "service" , upper_ident , ":" , NEWLINE , INDENT ,
               { "route" , any_str_lit , "to" , upper_ident , NEWLINE
               | {attr , NEWLINE} , ["async"] , "fn" , ident , [generic_params] , param_list , ["->" , type_expr] , [uses_clause] , [":" , block_or_inline] } , DEDENT ;
product_decl = "product" , upper_ident , ":" , NEWLINE , INDENT , { ident , ":" , style_props_block } , DEDENT ;
catalogue_decl = "catalogue" , upper_ident , ["@" , ident , ":" , "[" , [ident , {"," , ident}] , "]"] , ":" , NEWLINE , INDENT , {catalogue_msg} , DEDENT ;
catalogue_msg = ident , param_list , ":" , ("plural"|ident) , ":" , NEWLINE , INDENT , { ident , "->" , expr , NEWLINE } , DEDENT ;
capability_decl = "@capability" , upper_ident , ":" , NEWLINE , INDENT , {cap_entry} , DEDENT ;
cap_entry = "scope" , ":" , any_str_lit , NEWLINE | "grant_source" , ":" , upper_ident , [arg_list] , NEWLINE
          | "ops" , ":" , ident_bracket_list , NEWLINE | "attenuation" , ":" , ident_bracket_list , NEWLINE
          | "audit" , ":" , (ident_bracket_list | ident_list) , NEWLINE | "expires" , ":" , expr , NEWLINE | ident , ":" , expr , NEWLINE ;
ident_bracket_list = "[" , [ident , {"," , ident} , [","]] , "]" ;
```

---

## Appendix B — Keyword & Symbol Summary

- **85 keywords + `true`/`false`** (§3.1); **23 + positional contextual** (§3.2); `self`/`Self` ordinary; no `null`.
- **`:`** block/type/`k:v`/named/ternary/arm; **not** trailing continuation. **`->`** return/session/catalogue. **`=>`** reserved-unused. **`:-`** Datalog. **`?`/`??`/`??=`/`?`.** **`..`/`..=`.** **`|`/`||`.** **`&`/`&mut`.** **`~`.** **`!` type; `!=`; no postfix `!`.** **`@`.** **`$`.** **`·`≡`*`.** **`%`.** **`^`.** **`…`.** **`\` cont.** **`/*`/`*/` rejected.** **`#`/`###`.**
- **`.bs`,`.bst`,`bs.toml`.** **`std/`** reserved. **`module`.** **`export`.**

---

## Appendix C — Reconciliation: my spec vs `SPEC.md` / `reference/` / `docs/` / live code

| Topic | Other docs (SPEC / book / prior draft) | **This spec (verified against `crates/bs-syntax` + `bs-units` + examples + tests)** |
| :--- | :--- | :--- |
| Keywords | 83; book reserved `band,bxor,bor,cancel,null,var,class,def,function,namespace,interface,self,Self,sync,…` | **85 + true/false**; word-bitwise not reserved; `cancel` absent; `self/Self` ordinary; book list aspirational |
| Bitwise | `band`,`bxor`,`bor`,`bnot` | `&`,`~`,`\|`,`bnot` (`SPEC` itself also lists `& ~ \|`; live = symbols) |
| Unit decl | `unit cm: L = 1/100 m`; `unit nm: L = 1e-9 m` | `unit name = <unit-expr>`; **no `:Dim`; no scale**; `U-201`; `unit cm = m/100` no; builtin `cm` exists |
| Unit dims | 10 (+currency); `ℚⁿ`; `ℚ¹⁰` | **`ℚ¹²`**: 10 + isolated `px`,`pct`; `FULL_DIM_COUNT=12`; `DIM_NAMES`; `K2_DIM_NAMES` |
| `??` assoc | right | **left** (`parse_coalesce`) |
| `:` continuation | listed | **not** a continuation token |
| `=>` | match arm | reserved unused; arms `:` |
| `T?` | repeatable | `T?`; **`T??` no** (`??` token); `T? ?`; `Option<Option<…>>` |
| Trait assoc type | `type X` + binding | `type Out` only; **no `=`; `impl` fns only** |
| `const` | `decl_or_stmt` | **item-level only** |
| `cancel` | `cancel(task)` | **not keyword / not implemented** |
| Byte string | `b"0F 1A"` hex | `b"…"` UTF-8 + escapes |
| `effect` deps | `effect on (a, b)` | `effect on a, b` \| `effect (a, b)`; **not `effect on (a,b)`** |
| `declassify` | `declassify [at tier(x)] e, why:`; `to:Public reason:` | **both**; `why`/`reason`; `at tier(edge)`; `Audit`; `@edge_disclosure` |
| `@diff`/autodiff | `grad(f)`,`@diff` | `grad(f[,at:x] / @:x)`,`@diff`; runtime partial |
| `view`/`style` | `style using Theme`,`key:` | `using` optional; `key=`/`key:` view-for; `on:`/`on`; `elif` view-only; `slot`; `use`; `bind` |
| `@env`/layout | … | `@env(…)`; `when .x:`;`when :hover:`; `use`; `layout:`; 5-tier; tokens `:`/`=` |
| `rel` aggregate | `support_index=on\|off` | `support_index=true\|false`; `monotone/@monotone`; `nonmonotone/@nonmonotone` |
| `catalogue` `@locales` | `@locales` before | `@locales` **after** name, before `:` |
| `session` | `select/offer`; `S-…` | `choice at`,`case`,`->`,`loop`; **not** `select`/`offer` keywords |
| `@capability` grant | `OsGrant\|OperatorGrant\|ProxyOf` | same; `@authority`; partial |
| Patterns | `ident{…}`; `expr..expr`;`throw!`;`!` | `UpperIdent{…}`; `int_lit .. add`;`x:type`; **no `throw!`; no `!`** |
| `match`/`if` | `match/case/when/default`;`if…then…else`;`if let`;`while let` | + `cond?a:b`; block `if`; `elif` view-only; non-chaining cmp |
| `for` key | `key=` | `key=` stmt; `key=`/`key:` view |
| Fn params | `param=…`;`self`;`&self`;`&mut self`;`mut self` | `ident[:T][=default]`; `self`;`self:&Self`;`self:&mut Self`; **no `mut self` kw**; untyped + defaults parse; idiom typed |
| `state` tier | `at tier(client\|edge\|origin)`,`@tier` | `state … at IDENT`; `@tier`; **`L-105`; semantic checks partial** |
| `streamed`/`Stream` | `streamed T`,`Stream<T>`,`for await` | `streamed T`,`Stream<T>`,`for await`,`async`; cancel no |
| Capabilities | closed 16 + `Fs/Console/Env` | **20** incl `Pedersen`; `E-405`; `handle` narrowing; `@capability`; `.attenuate/.delegate/.revoke` |
| `@…` attributes | ~48 + editions | closed; **most parse; subset honored**; `@effects`/`@uses` alias; `@derive(Clone…)`; `@eq_approx`; etc. |
| `service`/`product`/`catalogue`/`migrate` | rich semantic sections | syntax; semantic depth partial |
| Spec vs implementation | "specification, not implementation" (book); `SPEC` not conformance | **book = aspirational; `crates/bs-syntax` = live**; `CHECKER-STATUS` = gaps; this spec reconciles |

**Honesty note (mirrors `CHECKER-STATUS.md`):** this repository ships a **real compiler + runtime**, but **not a conformance certificate**. Many `SPEC`/book constructs *parse* yet aren't fully checked or run (`CHECKER-STATUS §not implemented`, `TODO P1`, `[aspirational]`). The **live syntax** is `crates/bs-syntax`. Examples: `cargo test --workspace` green; `bs test tests/scripts` passes; `bs fmt`; `bs build`. See `CHECKER-STATUS.md`, `TODO.md`, `docs/ARCHITECTURE.md`.

---

## Appendix D — Unit Inventory (`crates/bs-units`; `is_known_unit_atom`; `parse_unit`)

**12 dims (`ℚ¹²`, `FULL_DIM_COUNT=12`):** `m`,`kg`,`s`,`A`,`K`,`mol`,`cd`,`byte`,`rad`,`usd`(currency),`px`,`pct`. K2 names `length,mass,time,current,temperature,amount,luminous,bytes,angle,currency,px,pct`. **Exact `Rational` `num/den`.** Currency `usd/USD eur/EUR gbp/GBP jpy/JPY`. `custom` `unit`. `Decimal`.

| Dim | Canonical | Atoms |
| :--- | :--- | :--- |
| Length | `m` | `m cm mm um µm nm km in ft yd mi m⁻¹` |
| Mass | `kg` | `kg g mg t lb oz` |
| Time | `s` | `s ms us µs ns min h hr d day wk s⁻¹` |
| Current | `A` | `A mA` |
| Temperature | `K` | `K` |
| Amount | `mol` | `mol` |
| Luminous | `cd` | `cd` |
| Derived | — | `hz Hz khz kHz mhz MHz ghz GHz N kN J kJ W kW Pa kPa V ohm Ω C` |
| Information | `byte` | `byte B b bit kb KB kib KiB mb MB mib MiB gb GB gib GiB tb TB tib TiB` |
| Angle | `rad` | `rad deg turn grad` |
| Currency | — | `usd USD eur EUR gbp GBP jpy JPY` |
| Layout (isolated) | `px`,`pct` | `px rem em vw vh vmin vmax fr pct %` (rem/em=16px scale) |

**`°`→deg. `·`→`*`. `%`.** `sin/cos/tan` need angle; `sqrt/cbrt` rational exponent scaling; `+,-,%`,cmp match dims `T-214`; `*`,`/`,`^` compose. `m^2`,`m^(1/2)`,`m^-1`,`m^(-1)`,`m²`,`m⁻¹`,`m/s^2`,`kg*m/s^2`,`m·s⁻¹`. `SPEC.md` says 10 + `B/A/C`; **live 12**.

---

## Appendix E — Prelude names (not keywords; `install_prelude`) — *not syntax, for reference*

`Some None Ok Err Self self`. `Option Result`. `Secret Tainted Linear Pinned Cap Size Saw`. `Untrusted Validated Trusted Public Internal`. `Console Fs Files Env Process Clock Random Net Storage Clipboard Camera Microphone SpatialSensor Haptics Gpu Npu Identity Audit Deploy Pedersen Fs`. `Math Spatial Json Path Str List Collections Set … Security Crypto Auth uid …`. `println print assert expect panic`. `declassify attest`. `start await`. `grad`. `query`. `@…`. `bs fmt`, `bs tokens`, `bs eval`, `bs repl`, `bs audit`, `bs fingerprint`, `bs doc`, `bs build`, `bs test`, `bs check`, `bs run`. `[not part of grammar]`

---

*End of BetterScript Language Specification. Authoritative syntax = `crates/bs-syntax`; intended semantics = `SPEC.md` + `reference/`; implemented coverage = `CHECKER-STATUS.md`. `bs fmt` canonicalizes; **`#`/`###`; `:`+4-space INDENT; no tabs; no block comments; `P-101/P-102/P-103/P-104/P-105`, `L-101/L-102/L-103/L-104/L-105`.***
