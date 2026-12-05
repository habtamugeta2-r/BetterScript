# Part II — The core language

---

# Chapter 5. Lexical structure, layout, and formatting

## 5.1 Source units

A BetterScript source file is a sequence of Unicode scalar values encoded in UTF-8. Two extensions matter:

- `.bs` — modules: types, functions, components, behaviors, services, products, tests.
- `.bst` — token (theme) modules: design tokens such as colors, spacing, typography, radii, shadows, materials, and motion curves (Chapter 34). A `.bst` file is a module whose top-level declarations are token groups; it can be imported like any other module.

A file MUST begin with an optional module header (`module studio`), then imports, then declarations. The module header is optional when the file name determines the module name; the canonical formatter inserts it for top-level modules and omits it for leaf modules, which keeps diffs small.

***Elaboration.*** Files SHOULD be limited to roughly 400–800 lines. The specification does not mandate a limit; the reasoning is that a reader's ability to hold a module's exports in mind degrades sharply past that point, and small modules make the compiler's unused-code elimination and the production pipeline's per-module caching more effective.

## 5.2 Character set, comments, and whitespace

```
# A line comment runs to the end of the line.

# There is no block comment syntax; comment out with #
# on each line. This is deliberate: unterminated block
# comments are a recurring source of confusion, and
# nested block comments have no standard semantics.
```

- **Comments** begin with `#` and extend to the end of the line. A `#` inside a string literal is ordinary text.
- **Blank lines** are insignificant except inside layout blocks, where a blank line MAY be used to group declarations and MUST NOT affect meaning.
- **Tabs** are forbidden in indentation. The formatter rejects them with a dedicated diagnostic rather than silently converting, because silent conversion makes a file's meaning depend on editor settings.
- **Trailing whitespace** is insignificant and is stripped by the formatter.

The absence of block comments is a deliberate clarity trade. It costs the convenience of commenting out a region, and buys unambiguous lexical structure and a formatter that can never disagree with the parser about where a comment begins.

## 5.3 Layout: indentation defines blocks

BetterScript uses **layout-sensitive syntax**. Eight rules define it.

1. **A block opens with `:` at the end of a line** and continues on the following lines, indented strictly deeper than the line that opened it.
2. **Four spaces per indentation level** is the canonical width. The parser accepts any consistent depth increase, but the formatter normalizes to four. Mixing widths within one file is a warning; mixing within one block is an error.
3. **A block closes** when a line's indentation returns to or below the indentation of the opening line, or at end of file.
4. **Continuation lines** — lines that continue an expression because the previous line ends with an operator, a comma, an open delimiter, or the `and`/`or` keywords — are exempt from block rules. This is what makes the following legal:

```bs
let snap = sin(position.x / 1m * pi)^2
         + sin(position.z / 1m * pi)^2
```

5. **Inline forms** exist for short declarations. A declaration of one line with no block is inline. Where a block form exists, the two MUST be semantically identical (Chapter 9, §9.4).
6. **Explicit delimiters** `(`…`)`, `[`…`]`, and property blocks `:` … (indented `key: value` lines) are available where layout would be ambiguous.
7. **No braces for ordinary blocks.** Braces are not part of the language for grouping statements; `{` and `}` appear only inside string interpolation delimiters and inside record/variant syntax where noted in Appendix A.
8. **A vertical property block is preferred** whenever a node has more than about three properties.

### Why layout rather than braces

Layout-sensitive syntax has a well-known cost: the parse depends on invisible characters, which means tools that reflow text can break code, and copy-paste through media that mangle leading whitespace is dangerous. Languages have adopted it anyway (Haskell, Python, F#, Elm, YAML) because it enforces the property that matters most for review: **the code on screen shows its own structure.** A brace language permits a misleadingly indented block; a layout language cannot.

BetterScript mitigates the standard risks:

- The formatter is canonical and idempotent; there is exactly one formatted representation of an abstract syntax tree.
- Tabs are rejected, so indentation cannot be ambiguous across editors.
- The parser reports the *opening line* of an unterminated or mis-indented block, not merely the offending line, because the common error is a block that was never closed several lines earlier.
- Inline forms mean that a one-liner does not require a block at all, so simple code stays flat.

## 5.4 Identifiers and naming

| Form | Example | Rule |
| :--- | :--- | :--- |
| Value, function, field, parameter | `blocks`, `selected_id`, `parse_intent` | `snake_case` |
| Type, trait, enum case, component, behavior, mixin, product, service | `Block`, `Shape`, `OrbitRig`, `SpatialStudio` | `PascalCase` |
| Module | `studio`, `std/spatial` | `snake_case`, path-separated for standard-library modules |
| Generic parameter | `T`, `E`, `K`, `V` | single uppercase letter, or `PascalCase` if it carries meaning |
| Token group | `StudioTheme`, `color`, `material` | `PascalCase` for the module, `snake_case` for tokens |
| Attribute | `@sync`, `@history`, `@zk` | lowercase; `@server`/`@client`-style placement attributes are reserved (Chapter 41) |
| Lifecycle/event hook | `on click`, `on frame`, `on key(...)` | the hook name is the framework's vocabulary, not an identifier |
| Struct literal field | `Block(id: id, name: …)` | field name is `snake_case` |

Identifiers are Unicode letters, digits, and underscores, must not begin with a digit, and are compared case-sensitively. Keywords (Appendix B) are reserved. The naming conventions are **checked by the linter, not the parser**: the parser accepts `let Selected_Id = 1`, the toolchain warns. This separation matters because a hard syntactic rule would make it impossible to generate identifiers mechanically from external systems' field names without a mapping layer, and mapping layers are exactly the "two descriptions of one fact" problem Chapter 1 named.

## 5.5 Literals

### Numbers and units

A numeric literal is an integer or floating-point value, optionally followed **immediately** (no space) by a **unit suffix**:

```bs
let count = 42
let ratio = 0.9975
let distance = 120m
let duration = 12s
let speed = 120m / 12s            # type: m/s
let mass = 2.5kg
let angle = 45deg
let ratio_hex = 0xCAFED00D        # Random.seeded(seed: 0xCAFED00D)
let bytes = 5mb                   # storage quotas: mb, gb, kib …
```

The adjacency rule is load-bearing: `120 m` is the number `120` followed by an expression `m`, which is a parse error in most contexts and a confusing one everywhere. The suffix is part of the literal token.

Composite units appear in type position and in expressions as products and quotients: `m/s`, `m/s^2`, `m^2`, `kg·m/s^2` (written `kg*m/s^2` in source). Unit arithmetic is checked by the type system (Chapter 12), so `120m * 12s` has type `m*s` and cannot be assigned to `m`.

### Strings

```bs
let name = "Orbital Studio"
let quoted = "He said \"go\" — or did he?"   # escapes: \" \\ \n \t \r \{ \}
let brace = "A literal \{ brace"             # \{ escapes interpolation
let greeting = "Project: {project_name}"     # interpolation of an expression
let computed = "{blocks.len} blocks in {project_name}"
```

- Strings are **Unicode text**, not byte arrays; `str` is a sequence of scalar values with O(1) length for ASCII-only fast paths and O(1) `len` for all strings (length is a stored property of the string's canonical representation).
- **Interpolation** uses `{expr}`. Only *pure* expressions may be interpolated: an interpolation site is a rendering site, and rendering is a public output for information-flow purposes (Chapter 17). Interpolating a `Secret<T>` is therefore an error unless declassified.
- **Bytes** are distinct: `bytes` literals use `b"..."` and are not text. Conversion between `str` and `bytes` requires an explicit encoding call, because "which encoding" is exactly the sort of ambiguous conversion the specification forbids (Chapter 11).
- **Raw strings** are written `r"..."`; no escapes, no interpolation. Useful for regular expressions and for embedding other languages' source.

### Other literals

```bs
let flag = true
let nothing = None
let list = [1, 2, 3]
let map = ["a": 1, "b": 2]
let vec = [0m, 0m, 0m]                 # vec3<m>, from the ascription context
let point = Point(x: 1m, y: 2m)        # struct literal
let chosen = Shape.Cube                # enum case
let c = 'x'                            # char
let col = oklch(65% 0.19 260)          # color, from the color vocabulary
let day = 30d                          # duration literal with day unit
```

Note that `[ … ]` is overloaded by *context* — list, map, or vector — and that this is resolved by the expected type, not by the contents. This is the one place where BetterScript accepts genuine syntactic ambiguity resolved by type-directed elaboration, and it is a deliberate concession to readability: `[0m, 0m, 0m]` reads as a vector, and requiring `vec3(0m, 0m, 0m)` at every site would be noise. The elaboration rule (Chapter 10, §10.6) makes it well-defined: if the expected type is `vec2`/`vec3`/`vec4`, brackets denote a vector literal of that arity; otherwise brackets denote a list, and `[k: v, …]` denotes a map.

## 5.6 The canonical formatter

The toolchain includes a formatter whose output is **canonical**: for any abstract syntax tree there is exactly one formatted text, and formatting a formatted file is a no-op. The formatter's rules are normative for style review and non-normative for semantics. Notable rules:

- One declaration per line unless the declaration is inline by form.
- Property blocks always vertical when there are three or more properties.
- Binary operator chains broken at the operator, with the operator leading the continuation line.
- Import groups sorted by kind (standard library, external, relative), then alphabetically.
- Line length target 90 columns; the formatter will not break a token, a string literal, or an indented block to meet it. Exceeding the target is a style warning, never an error, because the specification explicitly says line length is a guideline.

The last point deserves emphasis because it is a *language-design* statement disguised as a style rule: a formatter that is allowed to fail (by leaving a long line) is strictly better than one that is allowed to mangle, and a language whose style guide is enforced by a formatter has no arguments about style at all.

---

# Chapter 6. Modules, imports, visibility, and dependency resolution

## 6.1 Modules

A module is the unit of compilation, of visibility, and of incremental checking. A module may contain types, functions, components, behaviors, mixins, traits, services, products, sessions, relations, and tests.

```bs
module studio

import { OrbitRig, PlaneDrag } from "std/spatial"
import StudioTheme from "./StudioTheme.bst"

export struct Project:
    id: uid<Project>
    name: NonEmpty
```

The `module` declaration names the module. A module's public interface is exactly its `export`ed declarations; everything else is private to the module. There is no `protected`/`internal` tier: two visibility levels are enough, and a third invites the "which one means what" problem that clearer languages avoid.

## 6.2 The import forms

| Form | Meaning |
| :--- | :--- |
| `import { A, B } from "std/spatial"` | Named imports from a module |
| `import StudioTheme from "./StudioTheme.bst"` | Default/nominal import — the module's exported name binding |
| `import * as spatial from "std/spatial"` | Namespace import (accepted; discouraged in review because it defeats unused-import elimination and makes call sites less legible) |
| `import { type Block } from "./model"` | Type-only import; erased entirely from output where possible |

Import specifiers beginning with `std/` resolve to the standard library (Chapter 48). Specifiers beginning with `./` or `../` resolve to relative module paths. Bare specifiers resolve through the project's dependency manifest (Chapter 46). `std/` is reserved and cannot be shadowed by a local module — a rule that prevents the classic supply-chain attack in which a malicious package registers a name that looks standard.

Imports are **explicit and static**. There is no dynamic `import()` in the language; code splitting is the compiler's decision, driven by reachability and by the `product` declaration's `loading:` policy (Chapter 4). This removes a large class of bugs — a dynamic import is a place where the type checker cannot see the dependency graph — at the cost of making "load this only when needed" a declaration rather than an imperative action. The specification's product model is what makes that trade affordable.

## 6.3 Resolution and the dependency graph

The compiler resolves imports as follows:

1. **Parse** each module to a canonical syntax tree, independently. Parsing is embarrassingly parallel and never requires resolution.
2. **Build the import graph.** Cycles between modules are permitted only for *type* references, never for *value* initialization that would require an ordering. A cyclic value initialization is a compile error reported with the cycle path.
3. **Resolve names** against the imported interfaces. Name resolution is per-module and deterministic: the ordering rules are (a) local declarations shadow imports, (b) imports shadow prelude names, (c) ambiguity between two imports is an error requiring an alias, never a silent first-match.
4. **Check interfaces**, then bodies. Interface checking is what makes incremental builds possible: a module whose interface is unchanged does not force re-checking of its dependents.

***Elaboration.*** An implementation should cache interface hashes per module and re-check only the transitive dependents of changed interfaces. In practice this turns a large project's clean build from minutes into seconds for incremental edits, and it is the single largest developer-experience lever available to a compiler of this shape.

## 6.4 Public interfaces and the "explicit export" rule

A module's exported interface includes, for each exported declaration:

- Its name and kind.
- Its type, with generic parameters (including *inferred* effect rows — Chapter 19).
- For `struct`/`enum`, the field/variant structure, plus which derived operations are provided.
- For `component`, its parameters and its declared `uses { … }` capabilities.
- For `behavior`/`mixin`, their parameters and the surface they require.
- For `service`, its operations and their effects.
- For `product`, its full declaration.

Crucially, the interface also includes the **structural fingerprint** of each data type (Chapter 37). That fingerprint is what makes cross-version compatibility decidable, and it is why "public interface" in BetterScript is a richer notion than "exported symbols".

## 6.5 Unused-code elimination and the artifact boundary

The specification promises that the compiler removes unused code "when it is safe to do so". The safety conditions are worth spelling out, because tree-shaking bugs are common in the wild:

- **Reachability** is computed from the product's entry points (`product.client.entry`, `product.server.services`, plus any declared workers and jobs).
- **Reflection-free:** BetterScript has no runtime name lookup for declarations, so unreachable code has no way to re-enter. The one exception is *protocol dispatch* (Chapter 38), where session types generate dispatch tables that the compiler must treat as roots.
- **Side-effect-preserving:** a top-level `let` whose initializer has effects cannot be dropped merely because its binding is unused. The compiler treats effectful initializers as roots. This is why the effect system matters beyond security: it is what makes dead-code elimination *sound*.
- **Metadata-independent:** pruning must not alter structural fingerprints of exported types, or cross-version compatibility would change depending on build optimization. Fingerprints are computed before pruning.
- **Server/client partition safety:** pruning runs after partition, so a symbol reachable from the server artifact is not removed because it is unreachable from the client artifact.

The last two conditions are the interesting ones, and both exist because of the product model: an optimization must never change a *contract* or a *placement*.

## 6.6 Tests, fixtures, and module-private testing

A module may declare tests. Tests are part of the module's source, are type-checked with it, and are excluded from production artifacts unless the product declares otherwise:

```bs
module studio

# …

test "area is dimensional":
    let a = area(2m, 3m)
    expect a == 6m^2

test "scale rejects out-of-range":
    expect_validation_error:
        let bad: Scale = 9m
```

The `test` declaration is a module-level construct; `expect` and `expect_validation_error` are `std/test` facilities. Chapter 49 covers the testing strategy in depth.

---

# Chapter 7. Declarations and binding forms

## 7.1 The complete set

BetterScript has a small number of declaration keywords, each with one purpose. The full list, with where each is legal, is:

| Keyword | Declares | Legal in | Mutability | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `const` | compile-time or module-level immutable value | module, `logic:` | none | value is fixed at build time where possible |
| `let` | immutable local binding | any block | none | |
| `let mut` | reassignable local binding | any block | reassignment | not reactive |
| `state` | reactive mutable value | `component`, `behavior` | write via assignment | triggers the reactive graph |
| `store` | structured transactional data | `component`, `behavior`, service | transactional | durable and/or replicated on request |
| `derived` | pure computed value | `component`, `behavior` | none | memoized, dependency-tracked |
| `lens` | tracked path to a value | `component`, `behavior` | through `&mut` | used for binding and surgical updates |
| `effect:` | post-commit side effect | `component`, `behavior` | — | runs after the transaction commits |
| `fn` | function | module, `logic:`, `trait`, `service` | — | may be `async`, may declare `uses` |
| `type` | alias or refinement | module, `logic:` | — | `type X = T where P` |
| `struct` | record type | module | — | fields with defaults |
| `enum` | closed sum type | module | — | variants may carry data |
| `trait` | contract over types | module | — | |
| `impl` | trait implementation | module | — | |
| `component` | reusable unit with facets | module | — | public params + `uses` |
| `behavior` | reusable interaction logic | module | — | attachable |
| `mixin` | reusable presentation rules | module | — | parameterized |
| `view` | local sub-view | module, `logic:` | — | composition unit |
| `session` | global protocol | module | — | endpoint APIs generated |
| `rel` | relation | module | — | Datalog-style |
| `service` | server-owned operations | module | — | not shipped to clients |
| `product` | the deliverable declaration | module | — | exactly one per product |
| `tokens` | design token group | `.bst` module | — | colors, spacing, materials |
| `transaction:` | grouped writes | `logic:` | — | atomic commit |
| `handle … with …` | capability substitution | module, `logic:` | — | narrows authority |
| `on …` | event/lifecycle subscription | `component`, `behavior` | — | registered at attach time |

If a construct is not in this table it is not a declaration. In particular there is no `var`, no `class`, no `interface`, no `namespace`, no `function`, no `def`. The absence of synonyms is invariant 1 in practice: one symbol, one meaning, one way to say a thing.

## 7.2 `const`, `let`, and `let mut`

```bs
const gravity: m/s^2 = 9.81m/s^2
const max_retries: u32 = 5

fn process(items: [Item]) -> Result<(), Error>:
    let threshold = gravity * 2s * 1s / 1m      # type inferred: dimensionless ratio
    let mut retries: u32 = 0

    while retries < max_retries:
        match attempt(items):
            case Ok(_): return Ok(())
            case Err(_): retries += 1
    Err(Error.Exhausted)
```

`const` values are evaluated at compile time when their initializer is pure and its effects are compile-time computable (units and literal arithmetic are). A `const` whose initializer requires a capability is a compile error — a constant cannot read the clock, because a "constant" that varies is a lie.

`let` bindings are immutable; `let mut` permits reassignment of the binding. Neither participates in the reactive graph. **`let mut` is not a small `state`.** A component that wants a UI update must use `state`; a local scratch variable must use `let mut`. The distinction is checked: assigning to `let mut` inside an `on` handler does not schedule a render, and the linter warns when a `let mut` is written in a handler that also produces no observable output — a common early mistake.

## 7.3 `state`

```bs
state selected_id: Option<uid<Block>> = None
state command_text: str = ""
state smooth_blend: bool = true
```

`state` is initialized once per instance and is written with ordinary assignment. Every write is a *mutation event* that the reactive graph records and processes at commit time (Chapter 23). The type annotation is required — reactive state has no inference from its initial value, deliberately: a `state` is part of a component's interface to its own logic and to any parent that binds to it, and making it explicit keeps that surface readable.

***Elaboration.*** `state` variables are conventionally initialized to a value that is valid for the *first frame*: the specification permits `None` as an initial value for optional state, but a component that renders `blocks` before its first load SHOULD declare an explicit empty value (`[]`) and a separate `loading: bool` rather than relying on `None` to mean "not yet".

## 7.4 `store`

```bs
store blocks: table<Block by id> = []
@history(limit: 500)
store documents: table<Document by id> = []
@sync(room: "studio:{project_id}", consistency: causal)
store layers: table<Layer by id> = []
```

A `store` is structured application data with transactional updates. Its type must be a *collection* type — `table<T by k>`, `[T]`, `[K: V]`, `Set<T>` — or a `struct` of such types. A scalar cannot be a store: scalars are `state`, and forcing the distinction keeps the transactional machinery (indexes, history, replication) attached to things that can be transactional.

Store operations are transactional by default: a sequence of writes inside one event handler commits atomically, and no observer sees a partial state (Chapter 23, §23.4).

## 7.5 `derived`

```bs
derived progress: f32 = playhead / duration
derived blend_radius: m = if smooth_blend then 0.25m else 0m
derived label: str = "{blocks.len} blocks"
derived impacted: [uid<Block>] =
    match selected_id:
        case Some(root): query(|id| supports(root, id))
        case None: []
```

A `derived` value is **pure**: its body may read `state`, `store`, `const`, other `derived` values, and its own parameters, and may call pure functions. It may not perform effects, allocate unboundedly declared resources, or read capabilities. This restriction is what makes memoization sound and what makes the reactive graph's dependency tracking complete — a pure body's only inputs are the values it read, so recording them is a complete record of its dependencies.

`derived` values are **lazily evaluated and memoized**, recomputed when a dependency's committed value changes (Chapter 24). They are *not* recomputed on every read, and they are *not* recomputed speculatively during a transaction.

## 7.6 `lens`

```bs
lens selected_block: Option<&mut Block> =
    selected_id.and_then(|id| blocks.get_mut(id))

lens playhead_position: &mut s = &mut playhead
```

A `lens` is a compiler-tracked path to one value. It is the mechanism behind `bind:` in the view facet and behind surgical updates: writing through a lens notifies subscribers of that path, not subscribers of the whole store.

The specification is explicit about the limits: *a lens is not a promise that every operation takes constant time*. A lens through a table index is O(1) expected; a lens through a computed search is not. The compiler reports the expected cost class of a lens where it can (Appendix F, diagnostic `L-104`), and the formatter shows it in hover documentation.

## 7.7 `effect:`

```bs
effect:
    Storage.persist(blocks.snapshot())

effect on selected_id:
    Net.track("selection_changed", selected_id)
```

An `effect:` block runs **after the current state transaction commits**, with the committed values visible. It is the only place where a component's logic may perform capability-requiring work in response to state, and it is the reason handlers can stay synchronous and predictable.

`effect on x:` names a dependency explicitly. Without a dependency list, the effect runs after any commit that could have changed a value the body reads — the compiler infers the read set from the body, but an explicit `on` clause is preferred in review because it documents intent and avoids surprise re-runs.

## 7.8 Functions, types, and composition declarations

These are covered in their own chapters: `fn` and generics in Chapter 9; `type`/`struct`/`enum` in Chapters 11–13; `trait`/`impl` in Chapter 28; `behavior` in Chapter 29; `mixin` in Chapter 30; `component` in Chapter 31; `session` in Chapter 38; `rel` in Chapter 39; `service` and `product` in Chapter 4 and Chapter 41.

## 7.9 Declaration order and initialization

Within a module, declaration order is irrelevant for values that have no effects; the compiler forms a dependency order. For `const` and pure `let`, forward references are legal. Within a `logic:` facet, `state`/`store`/`derived`/`lens` may reference each other in any order subject to the acyclicity rule (Chapter 24): a cycle among `derived` values, or between a `lens` and a `derived`, is a compile error naming the cycle. A cycle between a `state` and a `derived` is legal and common (`derived x = f(state)`, and the reverse direction goes through a handler).

## 7.10 Attributes attach to declarations

```bs
@history(limit: 500)
store documents: table<Document by id> = []

@sync(room: "studio:{project_id}", consistency: strong)
store escrow: table<Bond by id> = []
    invariant: escrow.total_locked <= treasury.balance

@npu(prefer: local, max_latency: 40ms)
fn parse_intent(text: str, context: [Block]) -> Result<StudioIntent, InferenceError>
    uses { Npu }
```

Attributes are compiler-recognised properties, not a general macro system. There is no user-defined attribute macro; the set is closed and specified (Appendix C). The rationale is toolability: every attribute has a defined effect on the type system, the runtime, or the artifact, and the compiler can therefore reason about the complete set. A macro system would reintroduce exactly the "compiler cannot see the dependency graph" problem that the missing dynamic import avoids.

---

# Chapter 8. Expressions, control flow, and pattern matching

## 8.1 Everything is an expression (almost)

BetterScript is expression-oriented: `if`, `match`, blocks, and `transaction:` produce values. Statements are expressions of type `()` used for effect.

```bs
let message = if is_saved then "Saved" else "Unsaved"

let status = match selected_id:
    case Some(_): "selected"
    case None: "empty"

fn classify(n: u32) -> str:
    if n == 0: "none"
    else if n < 10: "few"
    else: "many"
```

A block's value is its last expression. `if` without a concluding `else` whose branches produce values is an error, not a silent `()`. This one rule eliminates the class of bug where a branch forgets to return.

## 8.2 Operators and precedence

The operator set is deliberately small.

| Precedence | Operators | Associativity |
| :--- | :--- | :--- |
| 1 (tightest) | `.` (field/method), `()` (call), `[]` (index), `?` (error propagation), `^` (power, right) | left (except `^`) |
| 2 | unary `-`, `not` | prefix |
| 3 | `*`, `/`, `%` | left |
| 4 | `+`, `-` | left |
| 5 | `..`, `..=` (ranges) | none |
| 6 | `<`, `<=`, `>`, `>=`, `==`, `!=` | none (non-chaining) |
| 7 | `and` | left |
| 8 | `or` | left |
| 9 | `??` (optional coalescing) | right |
| 10 (loosest) | `=` (assignment), `+=`, `-=`, `*=` | right |

Three decisions are worth defending:

- **`and`/`or`/`not` are keywords, not `&&`/`||`/`!`.** They read as English, they cannot be confused with bitwise operators (which are `band`, `bor`, `bxor`, `bnot`), and they leave `|` free for its two real uses: closure parameter lists (`|id| …`) and pattern alternatives (`backspace | delete`). The specification uses `|` for both, and the parse is unambiguous because closures appear in expression position and pattern alternatives in pattern position.
- **Comparison does not chain.** `a < b < c` is a parse error. Chained comparison means different things in different languages; in a language with units, `a < b` across incompatible dimensions is already a type error, and silent chaining invites `1m < 2s < 3kg` style mistakes.
- **Assignment is an expression of type `()`, and its value cannot be used.** `x = (y = 1)` is an error. This prevents the assignment-in-condition family of bugs entirely.

Unit-carrying operands are checked by dimension (Chapter 12): `5m + 20cm` is legal (the compiler inserts the conversion), `5m + 45deg` is a compile error. The precedence table is unaffected by units, which is why units can be a type-level concern rather than a syntactic one.

## 8.3 Pattern matching

```bs
match selected:
    case Some(block): inspect(block)
    case None: show_empty_state()

match intent:
    case StudioIntent.Create(shape, name, position, scale):
        blocks.insert(Block(id: uid.new<Block>(), name: name, shape: shape,
                            position: position, scale: scale))
    case StudioIntent.Move(target, offset):
        if let Some(block) = blocks.get_mut(target):
            block.position += offset
    case StudioIntent.Delete(target):
        blocks.remove(target)
    case StudioIntent.NoAction:
        ()
```

Pattern forms:

| Pattern | Example | Notes |
| :--- | :--- | :--- |
| Wildcard | `_` | matches anything, binds nothing |
| Binding | `block` | binds the whole value |
| Constant | `0`, `"ok"` | equality against a literal |
| Tuple/positional | `(a, b)` | fixed arity |
| Struct | `Block(name, shape)` or `Block { name, .. }` | field patterns; `..` rest |
| Variant | `Shape.Cube`, `Option.Some(x)` | closed enums |
| Option sugar | `Some(x)`, `None` | shorthand for `Option.Some`/`Option.None` |
| Alternatives | `backspace \| delete` | same bindings required in each arm |
| Guard | `case Some(x) when x > 0:` | `when` clause |
| Range | `case 0..=9:` | numeric/unit ranges |
| Binding with type test | `case x: Scale:` | refinement narrowing (Chapter 14) |

### Exhaustiveness

Match must be exhaustive over `Option`, `Result`, and user-defined enums, "unless the developer explicitly handles an unknown case." The mechanism for the exception is a `default:` arm:

```bs
match shape:
    case Shape.Cube: "box"
    case Shape.Sphere: "ball"
    default: "other"
```

`default:` is permitted on enums only when the enum is declared `open` (which makes it extensible by any module) — a closed enum with a `default:` arm is a **warning**, because a `default:` over a closed set silently absorbs every future variant, which is precisely the bug exhaustive matching exists to prevent. On `Option` and `Result` a `default:` is an error.

***Elaboration.*** The recommended checking algorithm is *usefulness* checking (Maranget's algorithm, as used by OCaml, Rust, and Elm), which reports not merely "non-exhaustive" but the *witness*: a minimal example of an unmatched value, such as `Shape.Cylinder(_, _)`. Rust's experience is decisive here: witness reporting converts the most frustrating diagnostic in ML-family languages into a usable one.

### Refutable `if let` and `while let`

```bs
if let Some(id) = selected_id:
    blocks.remove(id)

while let Some(frame) = queue.pop():
    process(frame)
```

`if let` is the single-arm case; a missing `else` is fine because no value is required. Assignment-from-matching in `let` position (`let Some(x) = f()` without `if`) is an error: it would be a partially defined binding.

## 8.4 Loops

```bs
for block in blocks key=block.id:
    render_block(block)

for i in 0..10:
    total += i

for [key, value] in map:
    log("{key} = {value}")

while retries < max_retries:
    retries += 1

loop:
    let event = await events.next()?
    if event.is_terminal: break
```

The `key=` clause is not decoration. In a view context, `for` over a collection is a **keyed reconciliation**: the key identifies the element across renders so that state, focus, animation, and DOM nodes follow the element rather than the index (Chapter 32, §32.6). In a non-view context, `key=` is a hint that has no semantic effect and is rejected as an error, so that a copy-pasted view loop cannot silently acquire meaning it does not have.

`break` and `continue` are unlabelled; nested loops that need to exit more than one level use a named block:

```bs
search:
    for row in grid:
        for cell in row:
            if cell.matches(q): break search
```

## 8.5 Error handling

```bs
async fn load_project(id: uid<Project>) -> Result<Project, LoadError> uses { Net }:
    let response = await Net.get("/projects/{id}")?
    response.decode<Project>()?
```

- `Result<T, E>` represents expected failure; `Option<T>` represents absence. They are distinct, and there is no implicit conversion between them: turning a `Result` into an `Option` is an explicit call (`ok()`), because discarding *why* something failed is a decision.
- The `?` operator propagates an error in a function whose return type is a compatible `Result`. "Compatible" permits widening through a declared `From`-style conversion (`impl From<LoadError> for ApiError`), which is how a service method can use `?` on a nested call and still return its own error type.
- `?` is **not** permitted in `derived` bodies or `const` initializers: those contexts have no error channel, so a fallible operation there must be handled explicitly. This is a small rule with a large effect: it stops `derived` values from acquiring hidden failure states.
- Panics exist (`panic("…")`), are intended for invariant violations only, and are a distinct type of failure from `Result`. A panic in a component is caught at the component boundary, rendered as an error state, and reported; it does not take down the client. In a `service`, a panic aborts the request and is logged with a trace.

The `?` operator's soundness requirement is stated in Chapter 26 alongside structured concurrency, because cancellation and error propagation interact: a `?` inside a cancelled scope must yield `Cancelled`, not the error that happened to be in flight.

## 8.6 Closures

```bs
selected_id.and_then(|id| blocks.get_mut(id))
button "Add cube" on:click=(|| add_block(Shape.Cube))
query(|id| supports(root, id))

let scale_by = |factor: f32| |x: f32| x * factor
```

Closures use `|params| body`; a zero-parameter closure is `|| body`. Capture is by move or by shared borrow, inferred from use; a closure that mutates a captured variable requires the enclosing binding to be `let mut` or a `state` write, and is checked by the borrow checker (Chapter 15). A closure may not capture a `Secret<T>` into a context with a lower label (Chapter 17).

Closures are not implicitly `async`. An `async` closure is written `async |x| …` and produces a `Future`; the runtime governs where it may be awaited.

---

# Chapter 9. Functions, generics, closures, and sub-views

## 9.1 Function declarations

```bs
fn area(width: m, height: m) -> m^2:
    width * height

fn move_block(block: &mut Block, next: vec3<m>):
    block.position = next

async fn fetch(url: Url) -> Result<bytes, NetError> uses { Net }:
    Net.get(url).await

export fn format_bytes(n: u64) -> str:
    # …
```

A function signature is: optional `async`, `fn`, name, generic parameters, parameter list, optional return type (default `()`), optional `uses { … }` effect row, then a block or `=`-less inline body. Parameters are `name: type`; there are no default parameter values in functions (defaults exist only in `struct` fields and in component/behavior/mixin parameters, where they describe *configuration* rather than *calls*). The rationale: default arguments pit readability against versioning — adding one changes a call's meaning silently. Configured things get defaults; called things get explicit arguments.

Return type elision is permitted only for `()`. A non-unit function must declare its return type: inference across a function boundary is what makes error messages in large codebases unreadable, and the specification's clarity invariant is explicit about this trade.

## 9.2 Effects in signatures

`uses { Clock, Random }` declares the capabilities a function requires. Effects are inferred *within* a function and checked *at* the boundary: a function may call another that requires `Net` only if its own row includes `Net`, or if it handles the capability locally (Chapter 20). Effect rows are part of the type, participate in subtyping (a function requiring fewer capabilities is usable where one requiring more is expected), and appear in hover documentation.

```bs
fn create_random_block() -> Block uses { Random, Identity }:
    let id = uid.new<Block>()
    let x = Random.range(-4m, 4m)
    Block(id: id, name: "Module", position: [x, 0m, 0m])
```

Note that `uid.new<Block>()` requires `Identity` while `Random.range` requires `Random`: the row is the union of what the body needs, inferred and then displayed. The author does not have to compute the union by hand; the compiler does, and reports it in the editor as an inlay hint.

## 9.3 Generics

```bs
export behavior Selectable<T>(id: T, selected: &mut Option<T>):
    logic:
        on click.stop:
            selected = Some(id)

fn first<T>(items: [T]) -> Option<T>:
    if items.len == 0 then None else Some(items[0])

trait Display:
    fn display(self: &Self) -> str

fn joined<T: Display>(items: [T], sep: str) -> str:
    # …
```

Generic parameters are `<T>`, optionally with trait bounds `<T: Display>`. Where the specification shows generics without explicit bounds (as in `Selectable<T>`), the bound is inferred from use: `selected: &mut Option<T>` and `selected = Some(id)` force `T: Eq + Clone`, and the compiler reports inferred bounds in documentation rather than requiring them in source. This is a deliberate ergonomic choice in the spirit of *let the compiler state what it inferred*, and it has a well-known cost (inferred bounds can surprise on refactor); the specification's answer is that the inferred set is shown in the interface and any change to it is a breaking-change event for the module (Chapter 28, §28.6).

**Monomorphization vs. dictionary passing.** ***Elaboration.*** A compiler targeting WASM and browser runtimes should monomorphize for concrete-type instantiations in performance-critical paths and fall back to dictionary passing for large generic surfaces, to bound code size. The observable semantics must be identical; the choice is an optimization.

## 9.4 Inline and block forms must be equivalent

The specification requires that the parser treat equivalent inline and block forms consistently:

```bs
button.primary "Save" on:click=save

button.primary:
    label: "Save changes"
    disabled: not is_dirty
    on click: save()
```

The equivalence rule is structural: an inline node is **desugared to the block form** before any checking, so there is exactly one internal representation. Consequences:

- There is no "inline-only" or "block-only" feature. Anything expressible inline is expressible in a block and vice versa.
- Formatting decisions cannot change semantics, which is what makes the canonical formatter safe.
- Diagnostics report in the form the author wrote, by retaining source spans through desugaring.

This is a small rule with a large payoff: it removes an entire category of specification drift, namely two code paths through the compiler that must be kept in agreement.

## 9.5 Sub-views

```bs
view ToolButton(label: str, action: fn()):
    button.tool "{label}" on:click=action
```

A sub-view is a parameterized fragment of the view tree, declared near its use. It is a **composition unit**, not a component: it has no `logic:` facet, no state, no capabilities of its own (it inherits the enclosing component's), and no lifecycle. It is the right tool for the "I have a five-line fragment used three times in this component" case, which in other frameworks forces either copy-paste or a premature component extraction.

The distinction between `view` and `component` is one of BetterScript's better ergonomic decisions, because the usual framework pressure is to make everything a component, which then requires state plumbing, prop drilling, and a lifecycle that the fragment never needed.

## 9.6 Calling conventions and the meaning of `&`, `&mut`, and move

| Parameter type | Meaning at the call site | Borrow checker obligation |
| :--- | :--- | :--- |
| `T` | ownership moves to the callee | caller may not use the value afterwards unless `T: Copy` |
| `&T` | shared borrow | no mutable borrow may overlap the call |
| `&mut T` | exclusive borrow | no other borrow (shared or mutable) may overlap |
| `Linear<T>` | move-only resource, consumed | callee must consume or return it on every path (Chapter 16) |
| `Secret<T>` | labeled value | callee's label context must permit (Chapter 17) |

`Copy` types are the primitives, unit-carrying scalars, `uid<T>`, and small structs of `Copy` fields declared `@copy`. Collections, stores, and resources are not `Copy`, which is what makes `blocks.insert(new_block)` a move and forces the author to notice that `new_block` cannot be used afterwards. That noticing is the entire point (Chapter 15).

## 9.7 Higher-order functions and the `fn()` type

```bs
view ToolButton(label: str, action: fn())

fn apply_ops(x: f32, ops: [fn(f32) -> f32]) -> f32:
    let mut acc = x
    for op in ops:
        acc = op(acc)
    acc
```

`fn(A) -> B` denotes a function value. It may capture nothing (a reference to a declared `fn`) or be a closure (in which case the type is `fn(A) -> B` with an inferred capture set, not expressible by the author). Effects of a function value are part of its type: `fn() uses { Net }`. Passing a `fn() uses { Net }` where `fn()` is expected is an error — the callee would silently acquire network authority, which is exactly the invariant-4 leak the effect system exists to prevent.

## 9.8 Documentation comments

```bs
### Computes the area of a rectangle.
### Dimensions must be lengths; the result carries the squared unit.
fn area(width: m, height: m) -> m^2:
```

`###` introduces a documentation comment attached to the following declaration. Documentation is extracted by the toolchain (Chapter 47), type-checked for example snippets where they are marked as such, and shown by the language server. Units in prose are a documentation responsibility that the compiler cannot enforce — with one exception: a doc comment's declared unit in the first line is checked against the signature's return unit by the documentation generator, catching the depressingly common "doc says metres, code returns seconds" error.
