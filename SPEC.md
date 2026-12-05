# The BetterScript Programming Language Specification

**BetterScript** (`.bs` source modules and `.bst` design-token modules) is a unified, statically checked, capability-safe, unit-aware language for scripting and application development. It combines logic, dimensional physics, refinement constraints, ownership and linearity, information-flow security, transactional reactivity, Datalog relations, session protocols, and semantic UI and styling in one coherent syntax.

---

## 1. Design Principles and Core Invariants

1. **Clarity:** One symbol, one meaning. `:` opens blocks or separates types/properties; no braces for ordinary blocks; no `var`, `class`, `interface`, `def`, or `function` synonyms.
2. **One type system:** Logic, data contracts, persistence, wire formats, and UI share one four-layer type system:
   - **L1 (Core):** Bidirectional Hindley–Milner type inference.
   - **L2 (Dimensions):** Abelian-group dimensional unit checking (`ℚ¹²` over 10 physical dimensions + isolated layout `px`/`pct`).
   - **L3 (Refinements):** Quantifier-free difference-logic predicates (`where`) with static proof or bounded runtime boundary validators (`cost:`).
   - **L4 (Authority, Flow, and Protocols):** Capability effect rows (`uses { ... }`), a two-axis `(Confidentiality, Integrity)` lattice, and multiparty `session` projection.
3. **Explicit mutation:** `let` creates immutable bindings; `let mut` creates local mutable bindings; `state` and `store` are reactive and transactional; `&mut` borrows and `lens` paths are exclusive.
4. **No Ambient Authority:** Imports confer API names, never authority. Capabilities are granted via `uses { ... }` and narrowed/mocked via `handle ... with ...:`.
5. **Safe Boundaries:** No unchecked `as` casts. Untrusted boundary data (`str<Untrusted>`) enters through generated two-phase atomic validators (`Result<T, E>`).
6. **Privacy by Construction:** `Secret<T>` values cannot reach public sinks (`Console`, interpolation, logs, presence) without audited `declassify`.
7. **Local-first and honest distribution:** `store`s are local by default; `@sync` declares `eventual`, `causal`, `strong`, or `presence` consistency.
8. **Native semantic web and accessibility:** `component` (`logic:`, `view:`, `style:`) compiles to semantic HTML5 and deterministic CSS with five tiers, and passes compile-time accessibility checks (`A-101`–`A-112`).
9. **Evidence over assertion:** Structural contract fingerprints (`K1`–`K7`), verification ledgers (`proven`, `validated`, `assumed`), and signed manifests.

---

## 2. Lexical Structure and Layout Rules

- **Source encoding:** UTF-8. Extensions: `.bs` (modules and scripts) and `.bst` (design-token themes).
- **File structure:** An optional `module path/name`, followed by `import` declarations and then top-level declarations and statements.
- **Comments:** `#` line comments (no block comments); `###` doc comments (first-line unit checked against return unit).
- **Indentation and blocks:**
  - `:` at end of line opens an `INDENT` block; canonical indentation is **4 spaces**.
  - **Tabs are forbidden** (`P-102`). Inconsistent dedents are rejected (`P-101`).
  - Continuation lines may end with an operator, `,`, `and`, `or`, `??`, `=`, `->`, `uses`, an open `(`, `[`, or `<`, `\`, or may begin with `.` for a method chain.
  - Inline forms (e.g. `fn double(x: i64) -> i64 = x * 2` or `button.primary "Save" on:click=save`) desugar identically to block forms.
- **Literals:**
  - Integers (`42`, `0xCAFED00D`, `0b1010`), floats (`0.9975`, `1.5e-3`), optional immediate unit suffix (`120m`, `9.81m/s^2`, `45deg`, `5mb`, `30d`).
  - Strings (`"hello {name}"`), raw strings (`r"..."`), byte strings (`b"..."`), and characters (`'x'`). String interpolation `{expr}` accepts only pure expressions that do not contain `Secret` values.
  - Colors (`oklch(65% 0.19 260)`, `oklab(...)`, `srgb(...)`, `p3(...)`).
  - Context-resolved `[ ... ]`: `vec2`/`vec3`/`vec4` when expected, `[k: v]` map, or `[T]` list.

---

## 3. Modules, Visibility, and Imports

- **Visibility:** `export` makes a declaration public; all others are module-private.
- **Imports:**
  - `import { A, B as C, type T } from "std/spatial"`
  - `import StudioTheme from "./StudioTheme.bst"`
  - `import * as ns from "./helpers"`
- The `std/` prefix is reserved for the standard library and cannot be shadowed. Dynamic `import()` is not supported.
- Value initialization cycles are compile errors (`N-201` shadowing, `N-202` ambiguity).

---

## 4. Types, Units, Refinements, and Ownership

### 4.1 Primitives and Collections
- `bool` (no implicit truthiness), `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `f32`, `f64`, `str`, `bytes`, `char`, `date`, `time`, `datetime`, `duration`, `color`, `did`, `PublicKey`, `Signature`, `hash<T>`, `ZkProof`, `()`, `!`.
- `i64` does **not** widen implicitly to `f64` (`T-271`; use `.to_f64()`).
- Collections: `[T]` (List), `[K: V]` (Map), `Set<T>`, `table<T by k>`, `Queue<T>`, `Grid<T>`, `Rope<str>`, `vec2<U>`, `vec3<U>`, `vec4<U>`, `quat`, `mat3`, `mat4`.
- Built-in enums: `Option<T>` (`Some(T)` | `None`), `Result<T, E>` (`Ok(T)` | `Err(E)`).

### 4.2 Dimensional Units (`L, M, T, I, Θ, N, J, B, A, C` + Layout `px, pct`)
- Base canonical units: `m`, `kg`, `s`, `A`, `K`, `mol`, `cd`, `byte`, `rad`, plus currency (`usd`, `eur`, ...), and isolated layout units (`px`, `pct`).
- Derived and prefixed units: `cm`, `mm`, `km`, `in`, `ft`, `yd`, `mi`, `g`, `mg`, `t`, `lb`, `oz`, `ms`, `us`, `ns`, `min`, `h`, `d`, `deg`, `turn`, `grad`, `hz`/`Hz`, `N`, `J`, `Pa`, `W`, `C`, `V`, `kb`/`kib`/`mb`/`mib`/`gb`/`gib`, `px`, `rem`, `vw`, `vh`, `fr`, `%`.
- Custom derived units: `unit Area = m * m` (custom scaled units like `unit cm = 1/100 m` are aspirational and rejected `U-201` today; built-in scaled units are already provided).
- `+`, `-`, `%`, and comparisons require matching dimensions (`T-214`); `*`, `/`, `^` compose dimensions; `sin`/`cos`/`tan` require angle (`rad`/`deg`); `sqrt` halves exponents.

### 4.3 Algebraic Data Types and Derivation
- `struct Name:` (named-field construction only; optional defaults must be pure).
- `enum Name [open]:` (closed by default; `match` must be exhaustive with witness reporting `T-260`; `default:` warns on closed enum `T-262` and errors on `Option`/`Result`).
- `trait Name:` (associated types, default bodies) and `impl [Trait for] Type:` (coherence enforced).
- `@derive(Eq, Hash, Debug, Display, Serialize, Deserialize, Default, Ord)`: `Eq`/`Ord` reject floats without `@eq_approx(tol:)` (`O-311`); `Debug`/`Hash` reject `Secret<T>` (`O-312`).

### 4.4 Refinements, Difference Logic, and Bounded Validators
- `type Scale = m where 0.2m <= self <= 3.0m`
- Difference-logic fragment (`x - y <= c`, `x <= c`, `x = y`, `unit(x) = unit(y)`) checked by Bellman–Ford (`T-472` witness cycle, `T-471` outside fragment).
- `@verify(strict)` requires static discharge (`T-509`); `@verify(exempt)` logs manifest exemption (`X-442`).
- `validator Name(x: T) -> bool cost: <= 1000 * len(x)` enforces bounded pure validation (`E-404`, `K-503` `BudgetExceeded`).
- Boundary sizing: `str<256>`, `Bytes<4096>`, `table<T by id, max: 50000>`, `@budget(size: field)` (`T-617`, `T-618`).

### 4.5 Ownership, Borrowing, Lenses, and Linearity
- Values are affine by default, `Copy` when primitive / unit scalar / `uid<T>` / `@copy` struct, and **linear** when `Linear<T>` or `@linear`.
- `Linear<T>` must be consumed on every CFG path (`O-301`); `Linear<T>` inside `@sync` store is rejected.
- `@state(Next = ..., Rejected = ...)` models typestate transitions.
- `&T` (shared) and `&mut T` (exclusive) borrows; overlapping mutable paths on tables fail (`O-320`).
- `lens` declares reactive mutable paths (`O(1)` vs `O(n)` `L-104`, unstable lens `L-211`).

---

## 5. Authority, Cryptography, and Information Flow

### 5.1 Capabilities and Handlers
- Closed capability vocabulary (20 capabilities): `Clock`, `Random`, `Net`, `Storage`, `Clipboard`, `Camera`, `Microphone`, `SpatialSensor`, `Haptics`, `Gpu`, `Npu`, `Identity`, `Audit`, `Files`, `Process`, `Deploy`, `Pedersen`, `Console`, `Fs`, `Env`. (`Security` is a stdlib namespace, not a `uses` capability.)
- Functions declare `uses { ... }` (`E-401` on missing capability); `export fn` requires explicit `uses`.
- `handle ... with ...:` substitutes capability handlers with **monotonic narrowing** (`E-402` on widening).
- `.attenuate(...)`, `.delegate(to: did)`, `.revoke(child)` (transitive revocation checked at use `E-403`).
- `@capability` descriptors with `grant_source: OsGrant | OperatorGrant | ProxyOf` and `@authority(root, max_depth, quorum, revocable)`.
- Key rotation via `KeyEvent` (`Inception`, `Rotate`, `Checkpoint`, `Deactivate`) and `Pinned<Principal>` + `@checkpoint_floor(n)`.

### 5.2 Product Information-Flow Lattice `(C, I)`
- **Confidentiality:** `Public < Internal < Secret` (join = `max`).
- **Integrity:** `Untrusted < Validated < Trusted` (meet = `min`; `F-503` on integrity drop).
- `Secret<T>` cannot reach public sinks (`F-501`) without `declassify` + `Audit` (`F-502`) or `declassify at tier(edge) ..., why: "..."` (`C-510`).
- `Untrusted` promotes to `Validated` via refinement validators or registered sanitizers (`F-505`), and to `Trusted` via `attest(val, as: Trusted, evidence: ..., audit: ...)` (`F-504`).

---

## 6. Reactivity, Structured Concurrency, UI, and Heterogeneous Compute

- **Transactional Reactivity:** `state`, `store` (`invariant:`, `on remove: cascade(...)`), pure memoized `derived` (`R-601` cycle, `R-602` effect forbidden), `transaction:` atomic batch, post-commit `effect [on deps] [when cond]:`, `@history(limit: n)` undo/redo.
- **Structured Concurrency:** `async fn`, `start(expr)` → `Task<T>`, `await`, `cancel(task)`, `Stream<T>`, `for await x in stream:`.
- **Composition, view, and style:** `behavior`, `mixin`, `view`, and `component` (`logic:`, `view:`, `style using Theme:`); `.bst` `tokens` (`color`, `space`, `radius`, `shadow`, `border`, `type`, `material`, `motion`, `breakpoint`); five-tier deterministic styling; `@env(...)`; `when :hover:` and `when .selected:`; layout solvers (`stack`, `grid`, `flow`, `pin`, `orbit`, `free`, `overlay`); 12 static accessibility checks (`A-101`–`A-112`) and `V-301` (`key=`).
- **Distribution, relations, and protocols:** `@durable`; `@sync(consistency: eventual|causal|strong|presence)`; stratified semi-naive Datalog with `rel` and `aggregate ... monotone|@nonmonotone`; multiparty session protocols with role typestate projection; `migrate`; canonicalization `K1`–`K7`; and SHA-256 fingerprints (`C-501`–`C-506`).
- **Heterogeneous Compute:** `@cpu`, `@wasm`, `@gpu`, `@npu`, `@required`, `@fallback`, `@diff` (`grad(f)` with inverted dimensional units), `@zk` pure predicate circuits, `@consequential`, `catalogue` i18n with CLDR plural rules, `service` and `product` (`staleness:`, `on_stale:`, `limits:`, `budgets:`).

---

## 7. Control Flow and Operators

- Precedence (tightest → loosest): `. () [] ?` → `^` → unary `- not bnot & &mut` → `* · / %` → `+ -` → `.. ..=` → `== != < <= > >=` (non-chaining) → `&` → `~` → `|` → `and` → `or` → `??` → `? :` → `= += -= *= /= ??=` (evaluates to `()`).
- Expression-oriented `if ... then ... else ...`, block `if`/`else if`/`else`, `if let`, `match`/`case`/`when`/`default`, `for`, `for await`, `while`, `while let`, `loop`, labeled blocks (`label:`), `break`, `continue`, `return`, `?`, `??`, `panic(...)`.

---

## 8. Toolchain (`bs`)

| Command | Purpose |
| :--- | :--- |
| `bs run <file.bs> [args]` | Statically check and execute a script/program |
| `bs check <file.bs>` | Run full static checker (types, units, refinements, ownership/linearity, effects, flow, a11y, Datalog, sessions) |
| `bs build <file.bs> [-o dir]` | Compile `component`/`tokens`/`product` to HTML5 + deterministic CSS + JS + signed manifest |
| `bs test [path]` | Run `test` and `property` blocks |
| `bs fmt [--check] <file.bs>` | Canonical zero-config idempotent formatter |
| `bs fingerprint <file.bs>` | Compute `K1`–`K7` canonical encodings and SHA-256 contract fingerprints |
| `bs audit <file.bs>` | Generate Authority Map, Sink/Declassify Inventory, and Boundary Validator Cost Inventory |
| `bs doc <file.bs>` | Extract `###` docs and validate return-unit annotations |
| `bs repl` | Interactive REPL (`:help`, `:check`, `:type`, `:state`, `:env`, `:reset`, `:quit`) |
