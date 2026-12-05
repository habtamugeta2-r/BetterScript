# BetterScript — the language, in one reference

**Syntax and the standard library, read out of the book of record.** Everything below is derived from
`BOOK.md` — document v52.0, 86 chapters, 152,811 words,
429 print pages — the grammars from Appendix A, the keywords and symbols from Appendix B,
the attributes from Appendix C, the capabilities from Appendix D, the modules from Chapter 48. Tables are parsed from the book by `make_language_reference.py`; no list here is retyped by
hand, so this file cannot drift from the source it summarises.

Two honesty notes before the syntax, because the book makes them loudly:

- **BetterScript is a specification, not an implementation.** There is no compiler, no runtime and no
  package to install. The grammar is a reference grammar; the type system, the solver integration and the
  runtime behaviour are specified, not built.
- **The standard library is an outline.** The specification names 13 modules and their design rules;
  it does not enumerate every signature. Where this document gives a signature, it is one the book itself
  writes down, and the chapter is named beside it.

**Contents.** 1. lexis and layout · 2. declarations · 3. types · 4. expressions and control flow ·
5. patterns · 6. the three facets (`logic:`, `view:`, `style:`) · 7. authority (effects and capabilities) ·
8. reactivity, concurrency, history · 9. data, distribution, persistence · 10. placement and heterogeneous
compute · 11. testing, validation, product surface · 12. the attribute set · 13. keywords and symbols ·
14. the standard library · 15. what the editions changed · 16. where each part is specified.

---

## 1. Lexis and layout

### 1.1 Comments

```bs
# a line comment runs to the end of the line
### a documentation comment: attaches to the declaration below it
```

There is no block comment syntax, and this is deliberate: unterminated block comments are a recurring
source of confusion and nested block comments have no standard semantics (Chapter 5).

### 1.2 Literals

| Form | Examples | Notes |
| :--- | :--- | :--- |
| integer | `42`, `0xFF`, `0b1011` | decimal, hex (`0x`), binary (`0b`), with an optional unit suffix |
| float | `1.5`, `2.0e-3` | a decimal point or an exponent, optional unit suffix; `f32`/`f64` are IEEE-754 binary32/binary64 |
| quantity | `9.81m/s^2`, `45deg`, `6m^2` | a number with a unit suffix, **no whitespace**: `unit_atom { ('*' \| '/') unit_atom }` |
| string | `"text {count} items"` | `{expr}` interpolates; escapes are `\" \\ \n \t \r \{ \}` |
| raw string | `r"no \escapes or {interpolation} here"` | `r"…"` |
| bytes | `b"0F 1A"` | `b"…"`, hex bytes and escapes |
| character | `'x'` | a single character, escapes as in strings |
| list / map | `[1, 2, 3]`, `["a": 1]` | see A.8 for how `[…]` is resolved by the expected type |
| struct | `Block(id: id, name: "New Block")` | always by field name, never positional (Chapter 13) |

### 1.3 Layout

BetterScript is layout-sensitive: indentation produces `INDENT` / `DEDENT` tokens.

```text
At the start of each logical line, compare its indentation to the stack top:
  greater  → emit INDENT, push
  equal    → emit nothing
  less     → emit DEDENT until equal; a mismatch that never equals is an error (P-101)
At end of file, emit a DEDENT per remaining entry.
```

A logical line continues when the previous physical line ends with an operator, a comma, `and`, `or`,
`??`, `=`, `->`, `:`, `uses`, an open delimiter (`(`, `[`, `<`) or a trailing `\`. A line beginning with
`.` continues the previous line, which is what makes method chains readable. Blank lines are ignored for
layout and preserved for the formatter. **Tabs in leading whitespace are an error (P-102).**

---

## 2. Declarations

There are no synonyms. If a construct is not in this table it is not a declaration — there is no `var`,
no `class`, no `interface`, no `namespace`, no `function`, no `def` (Chapter 7).

| Keyword | Declares | Legal in | Notes |
| :--- | :--- | :--- | :--- |
| `const` | compile-time or module-level immutable value | module, `logic:` | value is fixed at build time where possible |
| `let` | immutable local binding | any block |  |
| `let mut` | reassignable local binding | any block | not reactive |
| `state` | reactive mutable value | `component`, `behavior` | triggers the reactive graph |
| `store` | structured transactional data | `component`, `behavior`, service | durable and/or replicated on request |
| `derived` | pure computed value | `component`, `behavior` | memoized, dependency-tracked |
| `lens` | tracked path to a value | `component`, `behavior` | used for binding and surgical updates |
| `effect:` | post-commit side effect | `component`, `behavior` | runs after the transaction commits |
| `fn` | function | module, `logic:`, `trait`, `service` | may be `async`, may declare `uses` |
| `type` | alias or refinement | module, `logic:` | `type X = T where P` |
| `struct` | record type | module | fields with defaults |
| `enum` | closed sum type | module | variants may carry data |
| `trait` | contract over types | module |  |
| `impl` | trait implementation | module |  |
| `component` | reusable unit with facets | module | public params + `uses` |
| `behavior` | reusable interaction logic | module | attachable |
| `mixin` | reusable presentation rules | module | parameterized |
| `view` | local sub-view | module, `logic:` | composition unit |
| `session` | global protocol | module | endpoint APIs generated |
| `rel` | relation | module | Datalog-style |
| `service` | server-owned operations | module | not shipped to clients |
| `product` | the deliverable declaration | module | exactly one per product |
| `tokens` | design token group | `.bst` module | colors, spacing, materials |
| `transaction:` | grouped writes | `logic:` | atomic commit |
| `handle … with …` | capability substitution | module, `logic:` | narrows authority |
| `on …` | event/lifecycle subscription | `component`, `behavior` | registered at attach time |

### 2.1 Module, import, export

```ebnf
file            = [ module_decl ] , { import_decl } , { declaration } ;
module_decl     = "module" , path ;
path            = ident , { "/" , ident } ;
```

`export` prefixes a declaration to make it visible outside the module (`export struct Project`,
`export fn format_bytes(n: u64) -> str`). Imports name what they bring in: `import … from …`, with `as`
for aliasing.

### 2.2 Bindings and reactive bindings

```bs
const gravity: m/s^2 = 9.81m/s^2      # compile-time where the initializer is pure
let threshold = gravity * 2s * 1s / 1m
let mut retries: u32 = 0

state selected_id: Option<uid<Block>> = None     # reactive; type annotation required
store blocks: table<Block by id> = []            # transactional data
derived progress: f32 = playhead / duration      # pure, memoized, dependency-tracked
lens playhead_position: &mut s = &mut playhead   # a tracked path to one value
```

A `const` whose initializer needs a capability is a compile error. `let mut` is not a small `state`:
neither participates in the reactive graph, and writing a `let mut` schedules no render (Chapter 7).

### 2.3 Functions

```bs
fn area(w: m, h: m) -> m^2 = w * h

fn move_block(block: &mut Block, next: vec3<m>):
    block.position = next

async fn fetch(url: Url) -> Result<bytes, NetError> uses { Net }:
    Net.get(url).await

export fn format_bytes(n: u64) -> str:
    # …
```

| Rule | Statement |
| :--- | :--- |
| signature | optional `async`, `fn`, name, generic parameters, parameters, optional return type (default `()`), optional `uses { … }` row, then a block or an inline body |
| parameters | `name: type`; **no default parameter values** in functions — defaults describe configuration and live in `struct` fields and component parameters |
| return type | may be elided only for `()`; a non-unit function must declare it |
| effects | inferred inside a function, checked at its boundary; an exported function must write its row |

### 2.4 Traits, impls, generics

```bs
trait Display:
    fn to_str(self) -> str

impl Display for Block:
    fn to_str(self) -> str:
        self.name

fn first<T>(items: [T]) -> Option<T>:
    if items.len == 0 then None else Some(items[0])

export behavior Selectable<T>(id: T, selected: &mut Option<T>):
    logic:
        on click.stop:
            selected = Some(id)
```

```ebnf
generic_params  = "<" , generic_param , { "," , generic_param } , ">" ;
generic_param   = upper_ident , [ ":" , bound_list ] ;
bound_list      = bound , { "+" , bound } ;
```

### 2.5 Every other declaration form

| Declaration | Shape | Chapter |
| :--- | :--- | :--- |
| `type` | `type Name = T where P` — alias or refinement | 7, 14 |
| `struct` | field list with optional defaults, constructed by field name | 13 |
| `enum` | closed sum; `enum X open:` permits extension; never subtyped | 13 |
| `component` | parameters + `uses` row + `logic:` / `view:` / `style:` facets | 31 |
| `behavior` | reusable interaction logic, attachable | 29 |
| `mixin` | reusable presentation rules, parameterised | 30 |
| `view` | a named sub-view | 32 |
| `service` | server-owned operations, not shipped to clients | 45 |
| `session` | a global protocol, projected to each participant | 38 |
| `rel` | a Datalog-style relation over application data | 39 |
| `product` | the deliverable declaration, exactly one per product | 4, 46 |
| `tokens` | a typed design-token group in a `.bst` module | 34 |
| `handle … with …` | capability substitution, narrowing authority | 20 |
| `on …` | an event or lifecycle subscription | 31 |
| `transaction:` | grouped writes, committed atomically | 23 |
| `effect:` | a post-commit side effect | 23 |
| `test` | a test declaration; `expect`, `expect_validation_error` from `std/test` | 49 |
| `validator` | a refinement's validator with a cost budget | 56 |
| `migrate` | a data migration between versions | 35 |
| `catalogue` | a typed message catalogue with plural arms | 58 |
| `@capability` | a signed capability descriptor (toolchain modules only) | 55 |

---

## 3. Types

```ebnf
type            = type_atom , { type_suffix } ;
type_suffix     = "?" | "[" , expr , "]" | "[" , type , "]" | "^" , expr ;
type_atom       = ident , [ generic_args ]
                | "(" , type , { "," , type } , ")"
                | "[" , type , "]"                                  (* list *)
                | "[" , type , ":" , type , "]"                      (* map *)
                | "{" , type , "}"                                   (* singleton *)
                | "&" , [ "mut" ] , type
                | "fn" , "(" , [ type_list ] , ")" , [ "->" , type ] , [ "uses" , cap_block ]
                | unit_type ;
unit_type       = unit_atom , { ( "*" | "/" ) , unit_atom } ;
```

| Type form | Meaning | Chapter |
| :--- | :--- | :--- |
| `T?` | optional — sugar for `Option<T>` | 11 |
| `[T]` | list | 11 |
| `[K: V]` | map | 11 |
| `table<T by k>` | indexed table, with a size index `<type by field, max: n>` | 18 |
| `{T}` | singleton type | 11 |
| `&T`, `&mut T` | shared / exclusive borrow | 15 |
| `fn(T) -> U uses { … }` | function type with an effect row | 9, 19 |
| `m`, `m/s`, `m^2`, `deg` | units as types: a quantity is a number with a dimension | 12 |
| `Linear<T>` | resource: must be consumed exactly once | 16 |
| `Secret<T>`, `str<Untrusted>`, `str<Validated>` | information-flow labels | 17 |
| `streamed T` | a value that carries an `as_of` time | 57 |
| `Pinned<T>` | a value pinned to a principal | 61 |
| `Size<…>`, `…<n, max: m>` | size index on a boundary type | 61 |

### 3.1 The numeric tower and units

Integers of declared width (`u8`–`u64`, `i8`–`i64`, …), floating point (`f32`, `f64`), fixed-point and
decimal types, and quantities that carry a dimension. A unit is part of the type: `vec3<m> + vec3<m/s>`
does not compile. Unit algebra is exponent arithmetic — `m^2`, `m/s`, `m^-1`, `kg*m/s^2` — with an
explicit `rational` exponent form `m^(1/2)`. Arithmetic on quantities follows the dimension rules in
Appendix E; comparison across dimensions is a compile error, not a warning (Chapter 12).

### 3.2 Records, variants, derivation

```bs
struct Block:
    id: uid<Block>
    name: NonEmpty
    shape: Shape = Shape.Cube
    position: vec3<m> = [0m, 0m, 0m]

enum Shape:
    Cube
    Sphere
    Cylinder(radius: m, height: m)
```

| Derived operation | Requires | Rejected when |
| :--- | :--- | :--- |
| `Eq` | all fields `Eq` | a field is `f32`/`f64` without explicit `@eq_approx(tol:)` |
| `Hash` | all fields `Hash` | a field is `f32`/`f64`, a `Secret<T>`, or a resource |
| `Debug` | all fields `Debug` | a field is `Secret<T>` (would print a secret) |
| `Serialize`/`Deserialize` (canonical) | all fields serializable | a field is a resource (`Linear<T>`), a handler, or a `Secret<T>` without a declared policy |
| `Display` | all fields `Display` | — |
| `Default` | all fields `Default` or have struct defaults | a field is a resource |
| `Ord` | all fields `Ord`, no float fields | floating-point fields |
| `Lens` accessors | — | — |

### 3.3 Refinements

```bs
type Scale = m where 0.2m <= self <= 3.0m
type Coverage = f32 where 0.0 <= self <= 1.0
type NonEmpty = str where self.len > 0
```

`self` is the candidate value. The predicate is **proved** where the compiler can discharge it from facts
in scope, and otherwise **validated** at a boundary, returning a `Result`-typed failure. Failure to decide
is not failure to compile: it degrades to a validator, and the count of validators is a quality metric
worth tracking (Chapter 14).

### 3.4 Ownership, resources, typestate

```bs
fn place_bid(amount: usd, bond: Linear<Bond>) uses { Net }:
    BidAward.at(issuer).send(Sealed(commit: Pedersen.seal(amount), bond: bond))
```

| Discipline | Duplicable | Droppable | Declared as |
| :--- | :--- | :--- | :--- |
| affine (default) | no | yes, implicitly | the default for non-`Copy` types |
| linear | no | **no** — must be consumed | `Linear<T>` |
| copy | yes | — | `@copy` or a primitive |

Typestate is `@state` on a struct with named transitions; a value that has not made a transition cannot
call the operations that require it (Chapter 16).

### 3.5 Information-flow labels

`Public ⊑ Internal ⊑ Secret` for confidentiality, with `Untrusted ⊑ Validated ⊑ Trusted` for provenance.
Labels are part of the type, join at every operation (`join(label(a), label(b))`), and are lowered by an
explicit `declassify … why: "…"` or raised by an `attest(…)` statement. A `Secret<T>` cannot be printed
by a derived `Debug` impl, hashed, or serialised without a declared policy (Chapter 17).

---

## 4. Expressions and control flow

```ebnf
expr            = assignment ;
assignment      = ternary , [ assign_op , expr ] ;
assign_op       = "=" | "+=" | "-=" | "*=" | "/=" | "??=" ;
ternary         = coalesce , [ "if" , expr , "else" , ternary ] ;
coalesce        = or_expr , [ "??" , coalesce ] ;
or_expr         = and_expr , { "or" , and_expr } ;
and_expr        = cmp_expr , { "and" , cmp_expr } ;
cmp_expr        = range_expr , [ cmp_op , range_expr ] ;
range_expr      = add_expr , [ ( ".." | "..=" ) , add_expr ] ;
add_expr        = mul_expr , { ( "+" | "-" ) , mul_expr } ;
mul_expr        = unary , { ( "*" | "/" | "%" ) , unary } ;
unary           = [ "-" | "not" ] , postfix ;
```

The precedence chain is normative and is also a *grammar rule*: `coalesce → or → and → cmp → range →
add → mul → unary → postfix`. Members of one declared chain are one construct, so a leading token pair
shared across two chains is diagnostic `L-104` (Appendix A.8.1, A.11).

| Form | Syntax | Note |
| :--- | :--- | :--- |
| conditional expression | `if c then a else b` | one line, `then`/`else` required |
| conditional statement | `if c:` … `else:` … | block form; the inline form desugars to it |
| refutable binding | `if let Some(x) = e:` … | with optional `else` |
| match | `match e:` `case Pat when cond:` … `default:` … | exhaustive over closed enums |
| loops | `while c:` … / `while let Pat = e:` … / `loop:` … | `break`, `break label`, `continue` |
| iteration | `for Pat in e:` … / `for Pat in e key=expr:` … / `for await Pat in e:` … | `key=` iterates with the key |
| ranges | `0..n`, `0..=n` | exclusive / inclusive |
| error propagation | `expr?` | `?` postfix |
| coalescing | `a ?? b`, and `??=` | optional chain |
| closures | `\|x\| x + 1`, `\|\| 42` | `\|param\|` or `\|\|` for none |
| pipelines | `a.b().c()` | a line starting with `.` continues the chain |
| transaction | `transaction:` … | atomic group of writes |
| task | `start(expr)` | starts a structured task |
| declassification | `declassify [at tier(…)] expr, why: "…"` | lowers a label, records why (Chapter 55) |
| disclosure record | `Saw(at: tier, by: expr, why: "…")` | an append-only record of what was seen (Chapter 55) |
| attestation | `attest(expr, as: Validated, evidence: …, audit: …)` | raises provenance with evidence (Chapter 55) |
| non-chaining comparison | `a < b < c` | **rejected**: comparisons do not chain |

`!` is not an operator in expression position — use `not`. Postfix `!` exists only as a logical-not
marker in *pattern* position, and is otherwise reserved and rejected with a clear diagnostic (A.8).

---

## 5. Patterns

```ebnf
pattern         = alt_pattern ;
alt_pattern     = atom_pattern , { "|" , atom_pattern } ;
atom_pattern    = "_"
                | literal
                | ident , [ "@" , pattern ]
                | upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | upper_ident , "." , upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | "(" , pattern , { "," , pattern } , ")"
                | "[" , pattern , { "," , pattern } , "]"
                | expr , ( ".." | "..=" ) , expr
                | expr , ":" , type
                | ident , "{" , [ pat_field , { "," , pat_field } ] , [ ".." ] , "}" ;
```

| Pattern | Example | Meaning |
| :--- | :--- | :--- |
| wildcard | `_` | matches anything, binds nothing |
| literal | `case 0:` | equality |
| binding | `case x:` | binds the whole value |
| binding + subpattern | `case x @ Some(_):` | binds and destructures |
| variant | `case Ok(v):`, `case Shape.Cylinder(r, h):` | positional shorthand for named payloads |
| tuple / list | `case (a, b):`, `case [first, ..]:` | destructuring |
| range | `case 0..=9:` | interval |
| type test | `case x: NonEmpty:` | refines the binding |
| record | `case Block{ name, shape, .. }:` | field patterns, rest optional |
| alternatives | `case Red \| Green:` | one arm, several shapes |

---

## 6. The three facets

A component is parameters, an effect row, and up to three facets. Everything else is private: internal
`state` cannot be written from outside, internal functions cannot be called.

```bs
export component StudioPanel(
    project_id: NonEmpty,
    project_name: NonEmpty = "Orbital Studio"
) uses { Identity, Net, Npu }:
    logic:
        state selected_id: Option<uid<Block>> = None
        derived count: Nat = blocks.len

        on click.insert:
            transaction:
                blocks.insert(Block(id: uid.new<Block>(), name: "New"))

        effect on blocks:
            Historian.record(blocks.len)

    view:
        main.studio label="Collaborative spatial studio":
            h1.title "{project_name}"
            form.command on:submit.prevent=run_command:
                input.command_text:
                    label: "Describe a change"
                    bind: &mut command_text
                button.primary "Apply" kind=submit

    style using StudioTheme:
        .title:
            type: $type.title
            color: $color.ink
        @env(prefers-color-scheme: dark):
            .title:
                color: $color.ink-inverse
```

| Facet | Owns | Optional |
| :--- | :--- | :--- |
| `logic:` | state, stores, derived, lenses, functions, effects, handlers, transactions, child views | yes |
| `view:` | semantic content and interactive structure | yes — a headless component |
| `style:` | visual rules, tokens in scope, layout | yes |

Parameter kinds are part of the component's public surface:

| Kind | Meaning | Direction |
| :--- | :--- | :--- |
| `x: T` | a value passed in; changes when the parent re-renders | parent → child |
| `x: &mut T` | a lens the child may read and write — replaces two-way binding and context stores | two-way, explicit |
| `on_x: fn(…)` | an event the child raises | child → parent |
| `x: T = default` | optional, with a default (defaults are configuration, which is why they exist here and not in functions) | parent → child |

### 6.1 `logic:` items

| Item | Form |
| :--- | :--- |
| reactive value | `state name: T = expr` |
| transactional data | `store name: <collection> = expr`, with `invariant:` and `on remove: cascade(x via field)` clauses |
| computed value | `derived name: T = expr` or a block |
| tracked path | `lens name: T = expr` |
| atomic group | `transaction:` block |
| post-commit effect | `effect [on x, y] [when cond]:` block |
| event / lifecycle | `on click[.stop]:`, `on key(…):`, `on init:`, `on mount:`, `on update:`, `on unmount:`, `on error:`, `on recv:` |
| capability substitution | `handle Cap with Handler()`, and `handle C with C.attenuate(…)` |

### 6.2 `view:` node syntax

```ebnf
node            = element , { "." , class } , [ "[" , prop_list , "]" ] ,
                  ( string_lit [ on_binding ]
                  | "on" , ":" , hook , "=" , expr
                  | ":" , INDENT , { node_property | node | use_clause } , DEDENT ) ;
```

In one line: `element.class[property=value] content_or_children`. Classes are local style hooks for the
component's own `style:` facet, not global selectors. The tree is typed: every element resolves to a known
interface with required and optional properties, and required accessible names are checked (`A-101`…).

| Role | Elements |
| :--- | :--- |
| Document structure | `main`, `header`, `nav`, `section`, `article`, `aside`, `footer`, `fieldset` |
| Text | `h1`–`h6`, `p`, `text`, `inline`, `code`, `output`, `label`, `abbr`, `time` |
| Layout | `box`, `row`, `column`, `grid`, `list`, `table` |
| Controls | `button`, `link`, `form`, `field`, `input`, `textarea`, `select`, `option`, `checkbox`, `radio`, `switch`, `slider`, `combobox`, `dialog` |
| Media | `image`, `audio`, `video`, `canvas`, `iframe` |
| Spatial | `volume`, `solid`, `model`, `mesh`, `particles`, `camera`, `light`, `sky`, `surface` |
| Graphics | `rect`, `circle`, `path`, `polygon`, `group`, `line`, `curve`, `wave` |

Node properties include `label = "…"`, `kind = …`, `bind: &mut lens`, any presentation attribute, and
handlers (`on click:`, `on:submit.prevent=expr`). `use Component(args)` instantiates a sub-view.

### 6.3 `style:` rules

```ebnf
style_rule      = selector , ":" , INDENT , { property | when_rule } , DEDENT ;
selector        = "." , class , { "." , class } | ident , { "." , class } ;
when_rule       = "when" , state_cond , ":" , INDENT , { property } , DEDENT ;
env_block       = "@env" , "(" , env_cond , { "," , env_cond } , ")" , ":" , INDENT , { style_rule } , DEDENT ;
```

Resolution order is fixed: base rules and inherited tokens, then composed mixins, then environment
conditions, then component state variants (`.selected`, `.active`, `.disabled`, `.invalid`, `.dragging`),
then interaction states (`:hover`, `:focus-visible`, `:pressed`, `:active`).

Design tokens are typed values referenced with `$`:

```bs
tokens Theme:
    color:
        canvas: oklch(14% 0.012 255)
        accent: oklch(65% 0.19 260)
    material:
        steel: pbr(roughness: 0.28, metalness: 0.92)
```

| Group | Type | Notes |
| :--- | :--- | :--- |
| `color` | `color` (with declared space) | oklch/oklab/srgb/p3 |
| `space` | length (`px`/`rem`) | spacing scale |
| `radius` | length |  |
| `shadow` | `Shadow` | offsets, blur, spread, color, layers |
| `border` | `Border` | width, style, color |
| `type` | `TypeStyle` | family, size, weight, line-height, tracking |
| `material` | `Material` | PBR for spatial; surface treatment for 2D |
| `motion` | `MotionCurve` | duration, easing, and reduced-motion alternative |
| `breakpoint` | length |  |

`bg: $color.accent` type-checks; `bg: $space.s3` does not. A `motion` token carries its reduced-motion
variant, so the accessibility rule is satisfied by construction.

---

## 7. Authority: effects and capabilities

A function is pure unless its `uses` row says otherwise. The row is part of the type, participates in
subtyping (`uses { Random }` is a subtype of `uses { Random, Net }`), and is inferred inside the body
but checked at the boundary.

```bs
fn create_random_block() -> Block uses { Random, Identity }:
    let id = uid.new<Block>()
    let x = Random.range(-4m, 4m)
    Block(id: id, name: "Module", position: [x, 0m, 0m])

handle UntrustedPlugin():
    Net with Net.scoped(hosts: ["plugin.example.com"]).rate(10/s)
    Storage with Storage.ephemeral(quota: 4MiB)
```

Handlers are uniformly available: `deny()`, `mock(…)`, `record(…)`, `replay(…)`, `rate(…)`, `trace(…)`,
`ephemeral(…)`, `scoped(…)`, plus `attenuate(…)` and `delegate(to: did)` for delegation. Narrowing is
enforced monotonically: a handler can only reduce authority, never widen it (Chapter 20).

### 7.1 The closed capability set (16 nominal capabilities)

| Capability | Operations (representative) | Targets | Denial error |
| :--- | :--- | :--- | :--- |
| `Clock` | `now()`, `monotonic()`, `sleep(d)`, `after(d)`, `timer(interval)` | all | `CapabilityDenied` |
| `Random` | `bytes(n)`, `range(lo, hi)`, `pick(list)`, `shuffle(list)`, `seeded(seed)` | all | `CapabilityDenied` |
| `Net` | `get`, `post`, `subscribe`, `send`, `open(session)`, `scoped(hosts)`, `deny`, `mock`, `record`, `replay`, `rate(n/s)` | client, edge, server | `CapabilityDenied` / `NetError.Offline` |
| `Storage` | `read`, `write`, `delete`, `list`, `transaction`, `durable`, `ephemeral(quota)`, `scoped(path)` | client, server | `StorageError.*` |
| `Clipboard` | `read()`, `write(text)`, `write(html)` | client | `CapabilityDenied` |
| `Camera` | `stream(constraints)`, `photo()`, `deny()` | client | `CapabilityDenied` |
| `Microphone` | `stream()`, `level()`, `deny()` | client | `CapabilityDenied` |
| `SpatialSensor` | `pose()`, `depth()`, `planes()`, `mesh()` | client (XR) | `CapabilityUnavailable` |
| `Haptics` | `pulse(pattern)`, `deny()` | client | `CapabilityDenied` |
| `Gpu` | `adapter()`, `buffer(bytes)`, `dispatch(fn)`, `required(limits)` | client, server | `CapabilityUnavailable` |
| `Npu` | `local(model)`, `remote(provider, max_classification)`, `stub(out)`, `deny()` | client, edge, server | `InferenceError.Unavailable` |
| `Identity` | `new_key()`, `sign`, `verify`, `session(principal)`, `uid.new<T>()`, `delegate` | client, server, production | `CapabilityDenied` |
| `Audit` | `append(record)`, `query`, `verify_chain()` | server, production | `CapabilityDenied` |
| `Files` | `read`, `write`, `list`, `watch`, `scoped(dir)` | desktop, server | `IoError.*` |
| `Process` | `spawn`, `exec`, `env`, `scoped(user)` | server, desktop | `CapabilityDenied` |
| `Deploy` | `publish(artifact)`, `rollout(policy)`, `rollback(seq)`, `gate(feature)` | production only | `CapabilityDenied` |

The vocabulary is **closed**: an application cannot define a new ambient capability. It can define a
service (a typed remote interface) or a handler over existing capabilities — but "unlimited ambient
authority under a new name" is not expressible (Chapter 19).

### 7.2 Descriptor-defined capabilities

The one controlled exception is a *signed descriptor* distributed with the toolchain:

```bs
@capability Hsio
    scope: host "vendor.example.com/hsio-v2"
    grant_source: OsGrant(entitlement: "com.vendor.hsio")
    ops: [open, configure, close]
    attenuation: [rate, ttl, recipient]
    audit: grant, deny, revoke
```

| Rule | Requirement |
| :--- | :--- |
| Who may declare | only a descriptor module distributed with the toolchain (`C-311`) |
| Where authority comes from | `OsGrant`, `OperatorGrant` or `ProxyOf(existing)` — always explicit; there is no ambient form (`C-312`) |
| Narrowing | applications may attenuate and declare facades (`C-313` on a widening `ProxyOf`) |
| Trust | the descriptor digest must appear in the signed toolchain bundle (`C-314`, `X-441`) |
| Audit | `grant`, `deny`, `revoke` are recorded with the source |

---

## 8. Reactivity, concurrency, history

| Construct | Syntax | Chapter |
| :--- | :--- | :--- |
| reactive value | `state x: T = expr` | 7, 23 |
| computed value | `derived x: T = expr`, pure and memoized | 24 |
| tracked path | `lens x: T = expr`, written through `&mut` | 15, 24 |
| atomic commit | `transaction:` … | 23 |
| post-commit effect | `effect on x:` … | 23 |
| lifecycle | `on init:`, `on mount:`, `on update:`, `on unmount:`, `on error:` | 25 |
| structured task | `start(expr)`, `await expr` | 26 |
| stream | `Stream<T>`, `for await x in s:` | 26 |
| back-pressure | declared buffer bound; policy `block`, `drop_oldest`, `fail` | 26 |
| cancellation | a task value, awaited or cancelled as a value | 26 |
| history | `@history(limit: n, overflow: …)` on a store | 27 |
| determinism | `@pure`, `@deterministic` on functions and derived values | 27 |

A stream has a declared buffer bound and a declared overflow policy — an unbounded buffer is a memory leak
with a nice API, and the specification does not provide one (Chapter 26).

---

## 9. Data, distribution, persistence

| Construct | Syntax | Chapter |
| :--- | :--- | :--- |
| transactional store | `store s: table<T by id> = []` | 7, 35 |
| persistence | `@durable(scope: …, encryption: …, quota: …)` | 35 |
| size bound | `@quota(size: …, overflow: …)` | 35 |
| replication | `@sync(room: "…", consistency: causal, mode: …, register: …, arbiter: …, compaction: …)` | 36 |
| history | `@history(limit: …, overflow: …)` | 27 |
| referential checks | `@require_integrity` | 18 |
| compatibility | `@preserve_unknown`, `@drop_unknown`, `@alias(old_name)`, `@boundary_checked` | 37 |
| migration | `migrate Document from 1 to 2:` … | 35 |
| relation | `rel anchored_on(parent: uid<Block>, child: uid<Block>):` condition | 39 |
| derived relation | `rel supports(p, c) :- anchored_on(p, c)`, recursion allowed | 39 |
| query | `query(\|id\| supports(root, id))` | 39 |
| protocol | `session Approval(a: did, b: did):` with `A -> B: Msg(payload)` and `choice at P:` | 38 |
| zero-knowledge | `@zk(backend: …)` on the function that generates the circuit | 40 |
| staleness policy | `product P:` `staleness:` / `on_stale:` blocks, `@pinned_until(date)` | 63 |

```bs
session Approval(architect: did, regulator: did):
    architect -> regulator:
        Submit(design_hash: hash<Design>, proof: ZkProof)

    choice at regulator:
        case Approve:
            regulator -> architect:
                Certified(design_hash: hash<Design>)
        case Reject:
            regulator -> architect:
                Denied(reasons: NonEmpty)
```

```bs
product Studio:
    staleness:
        identity:   7d
        revocation: 4h
        contract:   0
    on_stale:
        identity:   read_only
        revocation: refuse
        contract:   refuse
```

---

## 10. Placement and heterogeneous compute

| Attribute | On | Parameters |
| :--- | :--- | :--- |
| `@server`, `@client`, `@edge` | `fn`, `component`, `service` | — |
| `@gpu` | `fn` | `workgroup`, `precision`, `deterministic` |
| `@wasm` | `fn` | `simd`, `threads` |
| `@npu` | `fn` | `prefer`, `max_latency`, `model` |
| `@cpu` | `fn` | — (opt out of acceleration) |
| `@required`, `@fallback(fn)` | placement | mandatory target / fallback implementation |
| `@diff` | `fn` | `smooth`, `max_tape` — differentiability |
| `@memo` | `fn` | `bounded` |
| `@tier(client/edge/origin)` | `derived`, `state` | force or declare placement (unsound placement is `X-311`) |
| `@fresh(within: duration)` | `derived`, streamed reads | checked against the tier's propagation bound |

State can also declare its tier directly: `state x: T = expr at client` (edition 3), with `tier` one of
`client`, `edge`, `origin`.

---

## 11. Testing, validation, product surface

```bs
test "area is dimensional":
    let a = area(2m, 3m)
    expect a == 6m^2

test "refinement rejects out of range":
    expect_validation_error:
        let bad: Scale = 9m

validator Interval.ordered(i: Interval) -> Bool
    cost: ≤ 8 steps
```

| Surface | Syntax | Chapter |
| :--- | :--- | :--- |
| test | `test "name":` block; `property` for property tests | 49 |
| assertion | `expect`, `expect_validation_error:` | 49 |
| validator | `validator T.name(x: T) -> Bool` with `cost: ≤ …` | 56 |
| strict verification | `@verify(strict)` on a module, `fn` or `impl`; `@verify(exempt)` with a justification | 56 |
| message catalogue | `catalogue Name` with `key(params): plural` and `one`/`plural` arms | 58 |
| locale set | `@locales: [de, pl, ar, ja]` on a catalogue | 58 |
| plural categories | `zero`, `one`, `two`, `few`, `many`, `other` — checked against CLDR per locale | 58 |
| explicit collation | `Collation.for(locale)` — `str` deliberately has no default ordering | 58 |
| product | `product Name:` with `entry`, `platforms`, `offline`, `integrity`, `loading`, `updates`, `placement`, `limits`, `staleness`, `on_stale` | 4, 46 |
| capability declaration | `@capability` descriptor, in a toolchain module only | 55 |

```bs
export product SpatialStudioProduct:
    client:
        entry: SpatialStudio
        platforms: [browser, desktop]
        offline: cached
    server:
        services: [SpatialStudioService]
        placement: managed
    delivery:
        integrity: signed
        loading: on_demand
        updates: atomic
```

| Block | Keys | Values |
| :--- | :--- | :--- |
| `client:` | `entry`, `platforms`, `offline` | a component, a platform list, `cached` / a policy |
| `server:` | `services`, `placement` | service names, `managed` |
| `delivery:` | `integrity` | `signed` (required in production), `none` (development only) |
| | `loading` | `eager`, `on_demand`, `streamed` |
| | `updates` | `atomic`, `manual` |
| `limits:` | `default` and per-type maxima | size-index defaults for boundary types |
| `staleness:` | `identity`, `revocation`, `contract` | durations (default `0`: only fresh evidence is usable) |
| `on_stale:` | `identity`, `revocation`, `contract` | `refuse`, `read_only`, `degrade(feature)` |

---

## 12. The attributes (48, plus 6 added by editions 4–12)

Attributes are a **closed set**, applied as `@name(key: value, …)` on their own line above a declaration.
Each one has a defined effect on the type system, the runtime, or the artifact — an attribute that did
nothing would be a lie.

### 12.1 The core set

| Attribute | Applies to | Effect |
| :--- | :--- | :--- |
| `@sync` | `store`, `state` | replication (Ch. 36) |
| `@history` | `store` | operation log (Ch. 27) |
| `@durable` | `store` | persistence (Ch. 35) |
| `@quota` | `store`, `state` | bounded size (Ch. 35) |
| `@derive` | `struct`, `enum` | derived impls (Ch. 13) |
| `@derive_default` | module manifest | project-wide derivation policy (Ch. 13) |
| `@copy` | `struct` | permit implicit copy (Ch. 16) |
| `@eq_approx` | `struct` field / `struct` | approximate equality for floats (Ch. 13) |
| `@linear` | `struct` | mark as a resource (Ch. 16) |
| `@state` | `struct` | typestate transitions (Ch. 16) |
| `@preserve_unknown` | `struct`, `store` | carry unknown fields (Ch. 37); the paired policy is `@drop_unknown`, listed below |
| `@alias` | `struct` field | compatibility alias (Ch. 37) |
| `@boundary_checked` | refinement | receiver validates; makes refinement addition compatible (Ch. 37) |
| `@gpu` | `fn` | GPU placement (Ch. 41) |
| `@wasm` | `fn` | WASM placement (Ch. 51) |
| `@npu` | `fn` | inference placement (Ch. 43) |
| `@cpu` | `fn` | opt out of acceleration (Ch. 41) |
| `@required` | placement attrs | mandatory target (Ch. 41) |
| `@fallback` | `fn` | fallback implementation (Ch. 41) |
| `@diff` | `fn` | differentiability (Ch. 42) |
| `@zk` | `fn` | circuit generation (Ch. 40) |
| `@memo` | `fn` | memoization (Ch. 24) |
| `@render` | graphics node | backend preference (Ch. 32) |
| `@ordered` | collection | deterministic iteration (Ch. 11) |
| `@env` | style block | environment condition (Ch. 34) |
| `@focus_order` | view node | explicit focus order (Ch. 32) |
| `@consequential` | `enum` variant / `fn` | requires confirmation (Ch. 43) |
| `@trusted_js` | `fn` | interop boundary (Ch. 51) |
| `@wasm_import` | `fn` | foreign module import (Ch. 51) |
| `@shared` | data declaration | permit shared-memory crossing (Ch. 50) |
| `@unchecked_arith` | `fn` | wrapping/saturating arithmetic (Ch. 11) |
| `@max_rows` | `rel` | relation size bound (Ch. 39) |
| `@server`, `@client`, `@edge` | `fn`, `component`, `service` | explicit placement (Ch. 41) |
| `@drop_unknown` | `struct`, `store` | the opposite policy: unknown fields are dropped rather than carried; only permitted where the contract declares __drop, so a schema that adds a field cannot arrive silently (Ch. 37, Ch. 39) |
| `@require_integrity` | `store` | referential checks (Ch. 18) |
| `@autonomous` | `fn` | permits applying consequential intents without confirmation (Ch. 43) |
| `@verify(strict)` | module, `fn`, `impl` | every obligation in scope must be discharged; validators are errors (`T-509`) (Ch. 56) |
| `@verify(exempt)` | `fn` | opaque call permitted in a strict scope, must be listed in the manifest (`X-442`) (Ch. 59) |
| `@pure` | `fn`, `derived` | no effects, no ambient state; the checkable form of Ch. 27's requirement |
| `@deterministic` | `fn`, `derived` | same inputs and recorded effects give the same result (Ch. 27) |
| `@tier(client)`, `@tier(edge)`, `@tier(origin)` | `derived`, `state` | force or declare placement; unsound placement is `X-311` (Ch. 57) |
| `@fresh(within: duration)` | `derived`, streamed reads | checked against the tier's declared propagation bound (`X-318`) (Ch. 59) |
| `@capability` | descriptor module only | introduces a capability nominal (Ch. 55) |
| `@nonmonotone` | `aggregate` | full recompute with a declared budget (Ch. 57) |
| `@locales` | `catalogue` | declares the locale set that completeness is checked against (Ch. 59) |
| `@plural_rule(fn)` | `catalogue` | explicit plural-selection override, trusted and audited (Ch. 58) |
| `@keep` | `catalogue` entry | silences the unused-key diagnostic (Ch. 58) |
| `@additive` | declaration | issued by the compiler, never written: marks a removal or change as additive-compatible (Ch. 57) |

### 12.2 Added in editions 4–12

| Attribute | Applies to | Effect | Release |
| :--- | :--- | :--- | :--- |
| `@budget(size: field)` | `fn` (validators) | the static cost bound is computed from the declared size rather than being a constant; the fuel counter may be lower, never higher (S11) | v5.0 |
| `@checkpoint_floor(n)` | `struct`, `type`, `store` | the key-event log is promised never to be truncated below `n`; a store that cannot honour it refuses the write (`X-820`) | v7.0 |
| `@authority(root, max_depth, quorum, revocable)` | `@capability` descriptor | pins the descriptor chain's origin, bounds its depth, requires a quorum for root rotation (S14) | v8.0 |
| `@edge_disclosure { labels, tiers, review }` | product manifest | the product-level permission for a declassification outside the origin (`C-510`) | v9.0 |
| `@pinned_until(date)` | field or value | an individual value's pin expires on this date, independent of its class bound (S15) | v10.0 |
| `@evidence(class)` | emitted only | written by the compiler into the package's evidence ledger; never written by hand (S16, `X-840`) | v11.0 |

`@additive` and `@evidence(class)` are emitted by the compiler and never written by hand. The remaining
declaration keys of that decade (`limits:`, `canon_version:`) are product or manifest syntax rather than
attributes.

### 12.3 The leading-token law

Every production carries a leading-token pair, and within each of the four context classes the mapping
from pair to production must be injective (`L-104`). This is why a decade of editions could add constructs
without adding a single reserved word: a construct that needs a new keyword to be distinguishable is a
construct that has not been named properly (Chapter 61).

---

## 13. Keywords and symbols

### 13.1 Reserved keywords

| Category | Keywords |
| :--- | :--- |
| Modules | `module`, `import`, `from`, `export`, `as` |
| Bindings | `const`, `let`, `mut`, `state`, `store`, `derived`, `lens`, `effect` |
| Types | `type`, `struct`, `enum`, `trait`, `impl`, `for`, `where`, `open`, `self`, `Self` |
| Composition | `component`, `behavior`, `mixin`, `view`, `use`, `logic`, `style`, `tokens`, `using` |
| Distribution | `session`, `rel`, `query`, `sync`, `product`, `service`, `client`, `server`, `delivery` |
| Functions | `fn`, `async`, `await`, `start`, `return` |
| Effects | `uses`, `handle`, `with`, `deny`, `analyze` |
| Control flow | `if`, `then`, `else`, `match`, `case`, `default`, `when`, `for`, `in`, `while`, `loop`, `break`, `continue`, `key` |
| Operators (word) | `and`, `or`, `not` |
| Modules of truth | `true`, `false`, `None`, `Some`, `Ok`, `Err` (prelude, not reserved) |
| Product | `entry`, `platforms`, `offline`, `integrity`, `loading`, `updates`, `placement` |
| Testing | `test`, `property`, `expect`, `expect_validation_error` (the last two from `std/test`) |
| Migration | `migrate`, `from`, `to` |
| Third edition (Part XI) | `catalogue`, `plural`, `attest`, `streamed`, `aggregate`, `at` |
| Third edition, contextual | `monotone`, `support_index` (inside `aggregate`); `zero`, `one`, `two`, `few`, `many`, `other` (inside a `plural` arm) |
| Editions 4–12 (Part XII) | **none.** No reserved word is added in ten editions: `Pinned`, `Size`, `package` and the staleness blocks introduce type constructors, vocabulary and declaration keys, not keywords. The leading-token law (§61.1) is what keeps this possible — a construct that needs a new keyword to be distinguishable is a construct that has not been named properly |

Two observations about this set, both checkable against Appendix A:

- **`analyze`** is listed as an effect keyword, but no production in Appendix A uses it; the book's prose
  uses the word only in the ordinary sense ("analyze reactivity"). Where the keyword is intended to land is
  not specified, and this reference does not fill the gap.
- **`client`, `server`, `delivery`, `entry`, `platforms`, `offline`, `integrity`, `loading`, `updates`,
  `placement`** are keys of the product declaration rather than operators: they are reserved so a product
  manifest cannot be ambiguous, and they appear only inside `product:` blocks.

### 13.2 Symbols

| Symbol | Meaning | Chapter |
| :--- | :--- | :--- |
| `:` | block opener; type ascription; property separator | 5, 7 |
| `=` | binding, assignment, default value | 7 |
| `->` | return type; message direction in sessions | 9, 38 |
| `&`, `&mut` | shared / exclusive borrow; two-way binding | 15 |
| `?` | error propagation | 8 |
| `??` | optional coalescing | 8 |
| `@` | attribute marker | C |
| `$` | design token reference (`$color.accent`) | 34 |
| `#` | comment | 5 |
| `###` | documentation comment | 9 |
| `\|x\|` | closure parameters | 8 |
| `\|` | pattern alternative; bitwise-or is `bor` | 8 |
| `..`, `..=` | exclusive / inclusive range | 8 |
| `^` | power (numeric), exponent (units) | 8, 12 |
| `:_:`, `:-` | relation rule separator | 39 |
| `Linear<T>`, `Secret<T>` | discipline/label wrappers | 16, 17 |
| `<...>` | generic arguments; label arguments in edition 3 (`str<Untrusted>`) | 9, 55 |
| `≤`, `<=` | cost budget bound in a validator declaration | 56 |
| `FSI` … `PDI` | bidi isolate controls: emitted by the compiler, never written by hand | 58 |

---

## 14. The standard library

The specification specifies the standard library **in outline**: 13 modules and the rules they obey.
Its design rules matter more than its contents, and they are the part a reader should hold on to:

1. **Typed capabilities, not ambient globals.** Every module that touches the world does so through a
   capability. `std/net` cannot be used without a `Net` handler; its API is not `fetch(url)`.
2. **No hidden effects.** A function's `uses` row is complete. If it allocates, the documentation says so;
   if it can fail, it returns `Result`.
3. **Units everywhere they apply.** `std/math`, `std/time` and `std/spatial` use the unit system, and a
   function taking a bare `f32` where a length is meant is a bug in the library.
4. **No global mutable state.** No singletons, no registries, no configuration globals. Configuration is
   passed as values.
5. **Stable, small surface.** A small API with good defaults beats a large one; deprecation is a
   multi-release process with a migration fix.
6. **Portability is declared.** Each function documents the targets where it is available and its
   fallback.

### 14.1 Module map

| Module | Provides | Notes |
| :--- | :--- | :--- |
| `std/collections` | lists, maps, sets, tables, indexes, queues, priority queues, concurrent structures, CRDT collections | Chapter 11, 18, 36 |
| `std/math` | numeric ops, units, linear algebra, statistics, geometry, random distributions, fixed-point | units are the differentiator |
| `std/time` | clocks, instants, durations, calendars, time zones, timers, scheduling | `datetime` ≠ `duration` ≠ `s` |
| `std/net` | HTTP, WebSocket, WebRTC, streaming, typed requests, retries, offline queue | always through `Net` |
| `std/web` | navigation, URLs, routes, forms, focus, platform events, accessibility utilities | Chapter 32 |
| `std/storage` | memory, browser storage, durable local databases, files, remote persistence | scope-aware |
| `std/security` | identity, keys, profiles, capabilities, audit, secrets | Chapter 21 |
| `std/media` | images, audio, video, camera, microphone, media streams, codecs | capability-gated |
| `std/spatial` | geometry, scene graphs, rigs, interaction, WebXR, physics, SDF | Chapter 33 |
| `std/ai` | model discovery, structured inference, embeddings, token streams, providers | Chapter 43 |
| `std/test` | assertions, property tests, fixtures, capability mocks, convergence harness | Chapter 49 |
| `std/product` | manifests, build metadata, artifact integrity, client capability declarations, distribution contracts | product edition |
| `std/deploy` | services, environment configuration, health checks, rollout policies, observability | product edition |

### 14.2 The APIs the book actually writes down

The outline does not enumerate signatures. These are the library calls the book writes down in its prose
and examples; the operations of each capability are in §7.1, and nothing below is invented — where the book
does not name a module, the table says so rather than guessing.

| Call | Module | What it is | Chapter |
| :--- | :--- | :--- | :--- |
| `Clock.trusted()` / `Clock.wall()` | `std/time` | monotonic guarantee versus display time | 48 |
| `Net.get("/projects/{id}")` | `std/net` | typed request; the path template is checked against the route | 48 |
| `Net.subscribe("/projects/{id}/changes")` | `std/net` | a stream of changes | 26, 48 |
| `queue(durable: true, max_age: 7d, dedupe: id)` | `std/net` | the offline queue with declared semantics | 48 |
| `storage.durability()` | `std/storage` | what the backend actually guarantees | 48 |
| `Collation.for(locale)` | `std/web` | explicit collation, since `str` has no default ordering | 58 |
| `uid.new<Block>()` | — (requires `Identity`) | identifier creation | 9 |
| `Random.range(lo, hi)` | — (requires `Random`) | uniform value in a range | 9 |
| `await_or_cancelled(t)` | — | cancellation as a value | 26 |
| `Pedersen.seal(amount)` | — | a commitment | 16 |
| `Test.probe()`, `probe.watch(\|\| expr)` | `std/test` | observe a reactive dependency in a test | 49 |
| `expect`, `expect_validation_error:` | `std/test` | assertion forms (keywords, above) | 49 |
| `pbr(roughness:, metalness:)` | `std/spatial` / tokens | a material value | 34 |
| `Deploy.publish / rollout / rollback / gate` | `std/deploy` | the typed interface to production operations | 46, 48 |

### 14.3 What the standard library deliberately lacks

| Not provided | Because |
| :--- | :--- |
| a UI component library | the view facet's vocabulary is the component library; a widget library is a product decision |
| a state-management library | the reactive graph is the state manager |
| a validation library | refinements are the validator |
| a routing library | routes are a language construct |
| an i18n framework | **was** a gap, closed in edition 3: catalogues are typed declarations, plural categories are checked against CLDR, placeholders are typed, `str` loses its default ordering, and untrusted text is bidi-isolated by the compiler |
| an ORM | the store is the persistence model; SQL appears only in the server backend's implementation |

---

## 15. What the editions changed in the grammar

The grammar is stable by construction, and the stability is auditable rather than asserted.

| Release range | What it added to the surface |
| :--- | :--- |
| editions 1–3 | four constructs (`catalogue`, `@capability`, `aggregate`, `attest`) and six annotations; two forms parameterised (`streamed T`, label arguments) |
| editions 4–12 | two type constructors, three expression or statement forms, three declaration blocks, and the leading-token law itself; **no reserved word** |
| editions 13–22 | **nothing.** Appendix A.12 says so outright; the only grammar-visible change is a *restriction* (`on_stale.identity` loses one value, R16) |
| editions 23–52 | no surface: the gate math re-derives `13 → 1` classes and `1 → 16` guarantees with the surface unchanged |

The current document is v52.0: 86 chapters, 17 parts,
19 appendices, 37 refusals, 54 questions of
which 13 are open. The conformance profile is `v42-census` — of
16 stated guarantees, **0 covered, 8 partial, 8 uncovered** — and the
book refuses to describe mapping as measurement (R32). A reference like this one is a description of a
design, not evidence that the design runs.

---

## 16. Where each part is specified

| Topic | Appendix or chapter |
| :--- | :--- |
| grammar, layout, ambiguity rules, edition productions | Appendix A (§A.1–A.12) |
| keywords and symbols | Appendix B |
| attributes | Appendix C |
| capabilities | Appendix D; Chapter 19, 20 |
| units and dimensions | Appendix E; Chapter 12 |
| diagnostics | Appendix F |
| edition delta | Appendix G; Chapter 59 |
| view elements and properties | Appendix K; Chapter 32 |
| the standard library | Chapter 48 |
| the gate, test classes, profile | Appendix O; Chapters 65–69 |
| the kernel and its fragment | Appendix Q; Chapters 75–79 |
| the exponential register | Appendix S; Chapters 81–86 |

*Generated from `BOOK.md` by `make_language_reference.py`. Every table above is parsed from the book;
every number above is computed from `conformance/figures.json` and `build-stats.json`.*
