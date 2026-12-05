# Part III — The type system

---

# Chapter 10. Type-system architecture

## 10.1 The design problem

A language that must type application logic, user interfaces, persistence rows, wire messages, distributed protocols, and GPU kernels with one checker faces a genuine tension:

- **Expressiveness** wants dependent types, so that `vec3<m>` and `Scale` and "non-empty" and "this string is a URL" are all *types*.
- **Decidability** wants simple types, so that checking terminates quickly and errors are explainable.
- **Ergonomics** wants inference, so that annotations are rare.
- **Diagnosis** wants annotations, so that errors are local and messages are short.

BetterScript resolves this with a **stratified** type system: four layers, each with a different mechanism, each with a defined cost, each able to fall back to the next.

| Layer | Mechanism | Decision procedure | Fallback |
| :--- | :--- | :--- | :--- |
| L1 — Core | Hindley–Milner-style inference with bidirectional checking (Chapter 10) | decidable, near-linear | requires annotation |
| L2 — Dimensions | Abelian-group exponents over base dimensions (Chapter 12) | decidable, linear arithmetic only | explicit conversion |
| L3 — Refinements | Predicates over a decidable fragment, checked by an SMT solver or by a validator generator (Chapter 14) | semi-decidable; bounded by timeout and fragment | generated runtime validator |
| L4 — Effect/flow/protocol | Rows, label lattices, and session types (Chapters 17, 19, 38) | decidable with declared approximations | runtime enforcement |

<!--FIGURE: types | Figure 10.1 — The four layers of the type system, each with its own decision procedure and its own fallback. -->

The critical property is that **each layer degrades to a runtime check rather than to a compile error or to silence.** An unimplementable refinement does not make the program wrong; it makes the value *validated on entry*. This is invariant 5 ("safe boundaries") and invariant 11 ("honest guarantees") operating inside the type system itself.

## 10.2 Bidirectional checking

Types flow in two directions:

- **Checking** (`expr ⇐ T`): the expected type is known and pushes inward. Used for function bodies (the declared return type pushes in), arguments (the parameter type pushes in), annotated bindings, `struct` field initializers, and view nodes.
- **Synthesis** (`expr ⇒ T`): the type is computed outward. Used for literals, field accesses, calls (from the callee's signature), and most operators.

Bidirectional checking is the standard modern answer to HM's worst ergonomic property — inference that fails far from the mistake. It gives errors at the site of the mismatch, it makes most annotations optional, and it makes the *few* places that require annotations (function parameters, `state` declarations, struct fields) principled rather than arbitrary.

The rules worth stating because they explain observed behavior:

```
Γ ⊢ e ⇐ T     if Γ ⊢ e ⇒ S and S <: T          (subsumption, used sparingly)
Γ ⊢ λx. e ⇐ A → B   if Γ, x:A ⊢ e ⇐ B          (checking a closure against a function type)
Γ ⊢ [] ⇐ vec3<m>    = vector literal of arity 3 (see §10.6)
Γ ⊢ if c then a else b ⇐ T   if a ⇐ T and b ⇐ T
Γ ⊢ match e: … ⇐ T   if every arm ⇐ T
```

Subsumption is applied only at *coercion points* (assignment, argument passing, return), never inside inference of an operator's operands, because unrestricted subsumption destroys inference by making the principal type ambiguous.

## 10.3 What is nominal and what is structural

BetterScript mixes the two deliberately, and the pattern is worth memorizing:

| Nominal (name matters) | Structural (shape matters) |
| :--- | :--- |
| `struct`, `enum` — declared types, opaque outside their module | Contract descriptions derived for the wire (Chapter 37) |
| `uid<T>` — a `uid<Block>` is never a `uid<User>` | Field order in serialization is by name, not position |
| Refinement aliases — `Scale` is not `m` | Error and event payloads at boundaries, which must interoperate with systems that have no notion of BetterScript's names |
| `trait` bounds and `impl` coherence | View node property sets |

The rule of thumb: **inside the program, names are identity; at the boundary, shape is compatibility.** A `Block` is a `Block` because it was declared, not because it happens to have those fields — that is what prevents two independently evolved record types from being silently interchangeable. But the *wire format* of a `Block` is derived from its structure, because the peer on the other side may be a different language entirely, and requiring it to know BetterScript's nominal identity would make interoperability impossible.

## 10.4 Subtyping, variance, and the mutability rule

The subtype relation is small and explicit:

- Numeric widening: `u8 <: u16 <: u32 <: u64`, `i32 <: i64`, `f32 <: f64`, and integer-to-float only through explicit conversion. No `u64 <: i64`, no float-to-integer.
- Unit-compatible: `m <: m` after dimensional equality; `cm` is *convertible* to `m`, not a subtype (Chapter 12).
- Refinement: `Scale <: m`, and `m <: Scale` only with a check. Refinement subtyping is one-directional and never inferred backwards.
- Option/mutability: `&mut T <: &T` (a mutable borrow may be used as a shared borrow), never the reverse.
- Effect rows: `uses {} <: uses { Net }` — fewer effects is a subtype.
- Function types: **contravariant in parameters, covariant in results, covariant in effect rows.** The effect covariance direction is the subtle one: a function that requires *fewer* capabilities can be used where one requiring more is expected, never the reverse.
- Collections: `[T]` is **invariant** in `T`. This is the correct choice given mutable stores: covariant mutable collections are exactly the array-store bug of Java and TypeScript. `Set<T>` and map keys require `T: Eq + Hash`.

Invariance for mutable collections is one of the few places where BetterScript makes a choice that is less convenient and refuses to negotiate. The convenience alternative — covariant reads with a separate writable view — is available to library authors through `readonly [T]`-style traits if needed, but is not the default.

## 10.5 Elaboration and the internal representation

Checking produces an explicitly typed intermediate form. Between surface and core sit:

1. **Desugaring** — inline→block normalization (Chapter 9), `?` to explicit `match` on `Result`, `if let` to `match`, view sugar to node constructors, `and`/`or` to short-circuit trees.
2. **Unit insertion** — each unit literal becomes a `Quantity { value: f64, dim: Dimension }` at compile time and, where an implementation prefers, a plain machine float with the dimension in the type only (Chapter 12, §12.7).
3. **Refinement elaboration** — each place a value enters a refined type gets either a proof-carrying coercion (when the solver discharges the obligation) or a call to a generated validator.
4. **Reactive scoring** — `state`/`derived`/`lens` references are rewritten to graph node identifiers with explicit dependency edges (Chapter 23), so that the runtime never reflects on names.
5. **Effect lowering** — capability calls become operations on explicit handler values passed in the function's implicit environment.
6. **Partition annotation** — each definition is tagged with its target set (client, server, worker, edge) before codegen (Chapter 41).

Because desugaring happens *before* checking and the checks operate on core, there is exactly one meaning for each construct. It also means diagnostics must carry source spans throughout; an implementation that loses spans in desugaring produces the "error in generated code" class of messages, which is the worst possible developer experience and is entirely avoidable.

## 10.6 Type-directed disambiguation of `[…]`

As noted in Chapter 5, brackets are overloaded. The rule:

- If the expected type is `vec2<U>`, `vec3<U>`, or `vec4<U>`, a bracket literal of matching arity is a **vector literal**; element units are unified, so `[0m, 0m, 0m] : vec3<m>`.
- If the expected type is `[T]`, a bracket literal is a **list**.
- If the expected type is `[K: V]`, a bracket literal containing `k: v` pairs is a **map**.
- In `let` position with no expected type, `[…]` synthesizes as `[T]` (list). A vector must be annotated or contextual.
- A mixed literal (`[1, "a"]`) is an error listing the conflicting element types.

This is the only place where BetterScript resolves syntax by expected type, and the language pays for it by making the rule total (every bracket is decidable) and by never guessing: when there is no expected type, the list interpretation is chosen, never a vector.

## 10.7 What the type system deliberately does not include

- **No dependent types.** Length-indexed vectors, singleton types, and proofs as first-class values are out. The cost is that "this list has exactly 3 elements" cannot be expressed as a type; the benefit is that every check is quick and every error is explainable. The three-element case is handled by `vec3`.
- **No higher-kinded types.** Generic abstraction over *type constructors* (`F<_>`) is absent, which means `Functor`-style abstractions are not expressible. This limits library elegance and eliminates a well-known source of incomprehensible errors.
- **No subtyping of records.** A `Block` is not a subtype of a structural record with the fields it happens to possess. Conversions are explicit or derived.
- **No implicit numeric coercion beyond widening.** `1m + 20cm` works because both are lengths; `1 + 1.5` is an error. This is unpopular for thirty seconds and then appreciated forever.

Each omission is reversible in a future edition in the sense that adding a feature is backward compatible, whereas removing one is not. That asymmetry — *be conservative about what you add, permissive about what you keep* — is the right stance for a language that expects to live for decades, and it is why the specification's language has stayed so small while expressing so much.

---

# Chapter 11. Data types and the numeric tower

## 11.1 Primitives

| Group | Types | Notes |
| :--- | :--- | :--- |
| Boolean | `bool` | no truthiness; conditions must be `bool` |
| Signed integers | `i8`, `i16`, `i32`, `i64` | two's complement; `i128`/`u128` reserved, not in the specification |
| Unsigned integers | `u8`, `u16`, `u32`, `u64` | |
| Floating point | `f32`, `f64` | IEEE-754 binary32/binary64 |
| Text | `str` | Unicode scalar sequence; immutable; O(1) `len` and slicing by grapheme cluster where requested |
| Bytes | `bytes` | raw octets; no encoding implied |
| Character | `char` | one Unicode scalar value |
| Temporal | `date`, `time`, `datetime`, `duration` | `datetime` is absolute (UTC-based instant); `duration` is a quantity, distinct from `s` (a unit-carrying number) |
| Color | `color` | colorimetric value with declared space; `oklch(…)`, `oklab(…)`, `srgb(…)`, `p3(…)` |
| Identity/crypto | `did`, `PublicKey`, `Signature`, `hash<T>`, `ZkProof` | Chapter 21 |
| Never | `!` | type of a diverging expression (`panic`, infinite `loop`) |
| Unit | `()` | the empty value type |

Two asymmetries are worth pointing out. First, `datetime` vs `duration` vs `s`: a *timestamp* is not a *length of time*, and neither is a `s`—the last is a dimensionless-in-time quantity that participates in unit arithmetic. Conflating them is one of the most common date-handling bugs, and the type system prevents it.

Second, `hash<T>` is *parameterized by the type it hashes*. A `hash<Design>` cannot be compared with a `hash<Block>`, which prevents the "we compared hashes from two different structures" bug that shows up in every content-addressed system eventually.

## 11.2 The numeric tower

```
        f64
         ▲
        f32
         ▲
   i64 ◀ u64        (no implicit edge between i64 and u64)
    ▲     ▲
   i32    u32
    ▲     ▲
   i16    u16
    ▲     ▲
    i8     u8
```

Widening only, and only when the target can represent every value of the source. Consequences:

- `u32` → `i64` is legal (widening), `u32` → `i32` is not (may be lossy).
- `i32` → `f64` is legal (f64 represents all i32 exactly), `i64` → `f64` is **not** (f64 loses precision above 2^53) and requires `to_f64()`.
- `f64` → `i32` requires `round()`/`trunc()`/`floor()` with an explicit out-of-range policy, because every one of those is a decision.

Arithmetic overflow: integer arithmetic is **checked in debug and in any code path whose governing build profile selects checked arithmetic**; in optimized builds, wrapping must be requested explicitly with `wrapping_add` etc. or the arithmetic is saturated according to the profile. ***Elaboration.*** The specification does not fix a single default; this book recommends checked-by-default for application logic with an explicit `@unchecked_arith` attribute for hot inner loops, in the spirit of "explicit where it matters". A silent-wrap default would contradict the honesty invariant.

## 11.3 Collections

| Type | Semantics | Ordering | Complexity guarantees |
| :--- | :--- | :--- | :--- |
| `[T]` | dynamic list | insertion order | index O(1), push amortized O(1), insert O(n) |
| `[K: V]` | hash map | unordered (iteration order unspecified unless `@ordered`) | expected O(1) lookup/insert |
| `Set<T>` | hash set | unordered | expected O(1) membership |
| `table<T by k>` | keyed collection with declared key, reactive, persistent | by key index | expected O(1) point lookup; see Chapter 18 |
| `Queue<T>` | FIFO | FIFO | amortized O(1) |
| `Grid<T>` | 2D fixed-shape | row-major | O(1) |
| `Rope<str>` / `Text` | large editable text | — | Chapter 32 discusses text editing |

`table` is the most important of these and gets its own chapter (18) because it is where identity, reactivity, persistence, and replication meet. The others are ordinary collections with ordinary guarantees, and the specification is careful to phrase the guarantees as *expected* (hash-based) rather than worst-case, which is the honest description and avoids the classic "we promised O(1) and then someone adversarial found collisions" incident.

## 11.4 Option and Result

```bs
enum Option<T>:
    Some(T)
    None

enum Result<T, E>:
    Ok(T)
    Err(E)
```

Both are ordinary enums in the standard library rather than compiler magic, with three compiler privileges: `?` operates on `Result`; `Some`/`None`/`Ok`/`Err` are available unqualified in pattern position; and exhaustiveness checking treats them as closed. Being library-defined means user code can define its own two- and three-case types without special cases in the compiler, and it means `Option` can gain methods (`map`, `and_then`, `unwrap_or`) as methods rather than as built-ins.

## 11.5 Spatial types

```bs
struct Particle:
    position: vec3<m>
    velocity: vec3<m/s>
    color: color
```

`vec2<T>`, `vec3<T>`, `vec4<T>`, `quat`, `mat3`, `mat4` are parameterized over their *unit* where geometric, and fixed-precision (`f32` by default on GPU paths, `f64` where declared). The element unit participates in type checking:

```bs
let p: vec3<m> = [1m, 2m, 3m]
let v: vec3<m/s> = [1m/s, 0m/s, 0m/s]
let q: vec3<m> = p + v * 2s        # legal: (m/s) * s = m
# let bad = p + v                  # error: vec3<m> + vec3<m/s>
```

This is genuinely useful and genuinely underused in practice. Dimensional vectors eliminate an entire class of graphics and simulation bugs — adding a velocity to a position, forgetting to multiply by `dt`, mixing radians and degrees in a quaternion's angle — and the runtime cost is zero because the dimensions live only in the type.

`quat` is unit-quaternion by construction: constructing a `quat` normalizes or rejects, and `quat` arithmetic preserves unit length within a documented tolerance. The tolerance is part of the specification's honesty: quaternion drift under repeated multiplication is a numerical reality, and pretending otherwise produces the "my model slowly shears over 20 minutes" bug.

## 11.6 Text and encoding

`str` is text. Nothing in the language converts text to bytes implicitly, and nothing indexes a string by byte offset:

```bs
let s = "naïve"
s.len            # number of Unicode scalar values (5)
s.graphemes()    # user-perceived characters ("n", "a", "ï", "v", "e")
s.bytes()        # bytes under a named encoding, e.g. s.bytes(Utf8)
```

`str` is immutable and shares structure; concatenation produces new values but the implementation may use ropes internally without changing semantics. The `Text` type is for large editable documents with cursor-oriented edits (a code editor, a rich-text field), and exists separately because the performance profile of "edit one character in a 5 MB document" is incompatible with immutable flat strings.

***Elaboration.*** Sorting "by `str`" is byte-wise or code-point-wise by default and locale-aware only through an explicit `Collator`, because the default must be deterministic across devices. A locale-sensitive default would make a `table`'s iteration order differ between a user's phone and a server, which is precisely the class of bug the language tries to prevent.

## 11.7 Conversion discipline

| Conversion | Allowed | Form |
| :--- | :--- | :--- |
| Numeric widening | implicit | `u8` → `u32` |
| Numeric narrowing | explicit | `x.to_u8()` returning `Option<u8>` |
| Integer ↔ float | explicit | `to_f64()`, `round()` (with policy) |
| Unit conversion within a dimension | implicit, exact-rational where possible | `5m + 20cm` |
| Unit conversion across dimensions | never | — |
| `str` ↔ `bytes` | explicit with encoding | `s.bytes(Utf8)`, `bytes.decode(Utf8)?` |
| `T` → `hash<T>` | explicit, via a hasher | `hash_of(value)` |
| Refined → base | implicit | `Scale` → `m` |
| Base → refined | explicit or checked | `Scale.try_from(x): Result<Scale, ValidationError>` |
| Struct → structural record | explicit or derived | `to_record(block)` |

The pattern in every row: **implicit when information cannot be lost; explicit when a decision must be made.** That single sentence is the whole of BetterScript's coercion philosophy, and it explains the apparent inconsistency of allowing `5m + 20cm` (no information lost — the conversion factor is exact) while forbidding `i64` → `f64` (information lost above 2^53).

---

# Chapter 12. Units of measure

## 12.1 The problem units solve

Dimensional analysis is one of the oldest forms of mechanical verification. The Mars Climate Orbiter was lost to a pound-seconds versus newton-seconds mismatch; spacecraft, medical devices, and financial systems have all suffered from unit confusion. The error class is characterized by *type-correct but dimension-wrong* computation: `duration` divided by `length` where the intent was `length` divided by `duration`. No ordinary type system catches it, because both are `f64`.

BetterScript makes dimensions part of the type:

```bs
const distance: m = 120m
const duration: s = 12s
const speed: m/s = distance / duration
const area: m^2 = 20m * 19m
const converted: m = 5m + 20cm

# Compile error: length and angle cannot be added.
# const invalid = 5m + 45deg
```

## 12.2 The formal model

A dimension is a vector of exponents over a set of **base dimensions**. BetterScript's standard base set:

| Base dimension | Symbol | Canonical unit |
| :--- | :--- | :--- |
| Length | `L` | metre (`m`) |
| Mass | `M` | kilogram (`kg`) |
| Time | `T` | second (`s`) |
| Electric current | `I` | ampere (`A`) |
| Thermodynamic temperature | `Θ` | kelvin (`K`) |
| Amount of substance | `N` | mole (`mol`) |
| Luminous intensity | `J` | candela (`cd`) |
| Information | `B` | byte (`byte`) |
| Angle | `A` | radian (`rad`) |
| Currency (open) | `C` | per-application, e.g. `usd` |

A dimension is a vector in ℚⁿ over these bases; multiplication adds vectors, division subtracts, and exponentiation scales. Angle is deliberately its **own base dimension** rather than dimensionless, which is a contested choice with a clear payoff: `sin(x)` requires `x: rad`, and passing `45deg` requires the explicit conversion the compiler will insert (`45deg` = π/4 rad, exactly representable as a rational multiple of π). Making angle dimensionless — as SI does formally — would let `sin(45)` (degrees or radians? nobody knows) type-check, and that bug is far more common than the inconvenience of carrying an extra dimension.

Units are *named* elements of a dimension with a conversion factor to the canonical unit:

```bs
unit cm: L = 1/100 m        # exact rational factor
unit km: L = 1000 m
unit ms: T = 1/1000 s
unit deg: A = pi/180 rad
unit px:  L = 1/96 in       # screen units, defined in layout contexts (Chapter 34)
unit rem: L = 16 px         # relative unit; resolved against a layout context
unit fr:  L = 1 fr          # fractional; only meaningful in grid layout
unit usd: C                 # base for currency
```

Conversion factors must be **exact rationals or exact rational multiples of π** to be implicit. `cm` → `m` is `1/100`, exact. `deg` → `rad` is `π/180`, exact as a symbolic multiple. An inexact factor (say, a legacy unit defined by a measured constant) must be applied through an explicit conversion function that documents the rounding.

## 12.3 What is checked

Given `a: Q₁` and `b: Q₂` where `Q` denotes unit-carrying quantities:

| Operation | Requirement | Result |
| :--- | :--- | :--- |
| `a + b`, `a - b` | same dimension (convertible) | the dimension of the wider operand's unit |
| `a * b` | none | dimension product |
| `a / b` | none | dimension quotient |
| `a % b` | same dimension | left operand's unit |
| `a ^ n` | `n` a literal rational | dimension scaled by `n` |
| `a < b` etc. | same dimension | `bool` |
| `sin(a)`, `cos(a)`, `tan(a)` | `A` (angle) | `f32`/`f64` (dimensionless) |
| `sqrt(a)` | dimension exponents all even after doubling check | half dimension |
| `log(a)` | dimensionless | `f32`/`f64` |
| `exp(a)` | dimensionless | `f32`/`f64` |
| format/display | any | `str`, with the unit rendered |

The `sqrt` rule is worth stating because it is where dimensional systems usually cheat: `sqrt(4m^2) = 2m` is fine, `sqrt(2m)` has dimension `m^{1/2}` which BetterScript **permits in principle** (the exponent field is rational) but which appears in no standard unit, so it will propagate as `m^0.5` and fail at any boundary requiring a named unit. Permitting it is better than rejecting it, because rejecting it would make generic numeric code unable to be written once.

## 12.4 Refinements over quantities

The specification combines units with refinements immediately:

```bs
type Scale = m where 0.2m <= self <= 3.0m
type Coverage = f32 where 0.0 <= self <= 1.0
```

`Scale` is a length with a domain constraint. This composition is what makes units *useful* rather than merely correct: a `Scale` cannot be a negative length, a `Coverage` cannot exceed one, and both properties flow into validators, sliders, and serialization (Chapter 14).

## 12.5 Layout and screen units

Screen and layout units (`px`, `rem`, `vw`, `vh`, `fr`, `%`) exist in layout contexts and are deliberately **not** freely interchangeable with physical units:

```bs
style:
    .panel:
        width: 320px
        pad: $space.s4
        max_width: 40vw
        grid: [1fr, 280px]
```

The rationale is that a physical length and a device-independent pixel are different kinds of thing: a 2 cm border is meaningful on a printer and nonsense on a layout engine whose coordinate space is defined by CSS-pixel conventions. Mixing them requires an explicit conversion through a device-metric query, which is the point at which the developer must decide what "2 cm" means on a given display.

`%` and `fr` are *context-dependent* units: they only have meaning inside a layout container that defines the reference. The compiler enforces this by making them available only in `layout:`/`style:` property position within an appropriate solver block (Chapter 34, §34.4).

## 12.6 User-defined units and the registry problem

Applications can define units:

```bs
unit usd: C
unit bps: 1/s          # basis points per second, e.g., interest accrual
unit mol_eq: N
```

***Elaboration.*** Unit definitions are module-scoped and exported explicitly, and a unit's *name* is checked for collision across the whole program after imports, not per module. A program with two conflicting definitions of `ton` (metric vs. short) is rejected at link time with a diagnostic that shows both definitions — a scenario that is not hypothetical, and whose silent resolution would be worse than useless.

## 12.7 Runtime representation and cost

Units are **erased**. A `m` is a machine float at runtime; the dimension lives in the type. This means:

- No runtime overhead for unit-carrying arithmetic in the canonical-unit representation.
- Conversion factors are applied at compile time when exact, and as a multiply when inexact or when the value's unit is not statically known (an un-unit-annotated value read from a boundary).
- Serialization carries the *unit* in the structural description (Chapter 37), so a value written as `cm` is decoded into `m` with conversion, not silently reinterpreted. Getting this wrong is a real incident class: a JSON number that meant metres read as feet.
- Where a value's unit is dynamic (user-selected display unit), the representation carries a runtime unit tag. This is the only case where units cost memory, and it is opt-in by using the dynamic-units API in `std/math`.

***Elaboration.*** The recommended precision policy: `f64` for unit-carrying application quantities, `f32` for vectors on GPU paths, and an explicit `Quantity<f32>` (rather than an implicit downcast) when crossing into a GPU kernel, because a silent f64→f32 truncation in a coordinate system is a visible bug at scale and an invisible one at small scale.

## 12.8 Limits of the dimensional model

Units catch *dimensional* errors, not *semantic* ones. `speed = distance / duration` is dimensionally correct whether the duration is measured in the lab frame or the moving frame; a quantity in euros and a quantity in dollars have the same dimension unless the application defines distinct currency units; and a "temperature difference" and an "absolute temperature" are the same dimension but not the same kind of thing, which is why `std/math` provides distinct `Temperature` and `TemperatureDelta` nominal wrappers.

This is the honest boundary. Units are a *proof of dimension*, and the specification does not claim more.

---

# Chapter 13. Records, variants, and derivation

## 13.1 Structs

```bs
struct Block:
    id: uid<Block>
    name: NonEmpty
    shape: Shape = Shape.Cube
    position: vec3<m> = [0m, 0m, 0m]
    scale: Scale = 1.0m
    anchor: Option<uid<Block>> = None
```

A struct is a nominal product type with named fields. Fields may have defaults; a field without a default must be supplied at construction. Construction is always explicit by field name:

```bs
let b = Block(id: id, name: "New Block")          # shape, position, scale, anchor defaulted
let c = Block(id: id, name: "New Block", shape: Shape.Sphere, position: [1m, 0m, 2m])
```

Positional construction is not permitted. This is a trade of verbosity for readability at the call site, and it is the right trade for data whose fields are frequently of the same type: `Point(1m, 2m)` and `Point(2m, 1m)` are indistinguishable to a reader, while `Point(x: 1m, y: 2m)` is not.

Field defaults are evaluated per construction, not once: a default of `[]` produces a fresh empty list each time. A default that requires a capability is an error (a default must be pure), which prevents the "every constructed value secretly reads the clock" pattern.

**Mutability of fields** is a property of the *borrow*, not the declaration: a `Block` value owned by a mutable binding can have its fields assigned; a `&Block` cannot. There is no per-field `readonly` modifier, because the borrow checker already expresses the distinction and two mechanisms for one property is exactly what invariant 1 forbids.

## 13.2 Enums

```bs
enum Shape:
    Cube
    Sphere
    Cylinder(radius: m, height: m)

enum StudioIntent:
    Create(shape: Shape, name: NonEmpty, position: vec3<m>, scale: Scale)
    Move(target: uid<Block>, offset: vec3<m>)
    Delete(target: uid<Block>)
    NoAction
```

An enum is a nominal sum type. Variants may be nullary (`Cube`) or carry named payloads (`Cylinder(radius: m, height: m)`). Payloads are named, not positional: `Cylinder(radius: 2m, height: 5m)` at the construction site, and patterns may use positional binding shorthand (`case Shape.Cylinder(r, h):`) when the payload's meaning is obvious from context.

**Closed by default.** Matching on a closed enum must be exhaustive. An enum declared `open` permits extension by other modules and therefore permits (and warns about) exhaustive matching degradation. Open enums exist because protocols and plugin interfaces need them (Chapter 37), and they are marked because they give up one of the type system's strongest guarantees.

**No subtyping between enums**, and no "optional payload" sugar beyond `Option`. A variant that may or may not carry data is `Foo(Option<T>)`, explicitly.

## 13.3 Derivation

The compiler can derive a set of operations for a type when the fields support them:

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

The rejection rules are the interesting part, and each corresponds to a real hazard:

- **Floats are not `Eq`.** `NaN != NaN`, `0.0 == -0.0` in IEEE, and `1.0 + 2.0 - 3.0 != 0.0` in general. Deriving `Eq` on a struct with a float field produces an equality relation that is not an equivalence relation, which then breaks `Hash`, sets, and map lookups in ways that are almost impossible to debug. BetterScript requires an explicit tolerance: `@eq_approx(tol: 1e-9)` or a wrapper type with a declared semantics.
- **`Debug` on a secret is a leak.** This is the single most common information-flow incident in practice — the value is logged by a `{:?}`-style formatter nobody thought about. Chapter 17 makes it a compile error.
- **Resources are not serializable.** A `Linear<Bond>` represents an obligation that exists in the world; writing it to JSON and reading it back would duplicate it. Chapter 16 develops this.
- **Handlers are not serializable.** A capability handler is authority; serializing authority is how capability systems are broken.

Derivation is opt-in per operation, with a shorthand:

```bs
@derive(Eq, Hash, Debug, Serialize)
struct Layer:
    id: uid<Layer>
    name: NonEmpty
    opacity: f32          # error: f32 with derived Eq — use @eq_approx
```

***Elaboration.*** Where a whole program wants a default policy (derive `Eq`, `Hash`, `Debug`, `Serialize` for every eligible struct), the specification permits a project-level `@derive_default(…)` policy attribute in the module manifest. This is a build policy, not a language change, and its output must appear in the module's interface so that a change of policy is visible as an interface change.

## 13.4 Canonical serialization

Derived serialization has a **canonical form**, which matters for hashing, signatures, and content addressing:

- Struct fields are ordered by **field name in code-point order**, not declaration order. Reordering fields in source therefore does not change the wire format or the fingerprint — a small rule that removes an entire class of spurious "released a breaking change by moving a line" incidents.
- Units are carried as a unit tag plus a canonical-unit value, so `1m` and `100cm` serialize identically (`1.0` with unit `m`).
- Absent optional fields are omitted; `Some(None)` and absent are distinct in the encoding.
- Maps serialize key-sorted, since iteration order is unspecified.
- Floats serialize as IEEE-754 bit patterns in a canonical width (f64), with `NaN`, `±0`, and `±∞` having defined encodings.
- No field-name abbreviations, no implicit type coercion at decode time.

Canonical form is what makes `hash<T>` meaningful: two structurally equal values hash identically regardless of how they were constructed. Without it, content addressing is unreliable, and content-addressed systems that skip canonicalization eventually discover hash collisions between semantically identical objects — which then look like integrity failures.

## 13.5 Structural description and fingerprints

From any serializable type the compiler derives a **structural description**: a deterministic, order-normalized summary of fields, variants, units, refinements, and labels. Its hash is the type's **fingerprint** (Chapter 37). The description is what peers exchange to decide compatibility, and the fingerprint is what the product manifest embeds.

The derivation is stable across builds (no dependency on declaration order, no pointer addresses, no compiler version in the digest), which is a hard requirement: a fingerprint that changes when the compiler is upgraded makes every deployed client incompatible with every server, which is the update-mechanism failure mode that takes products down.

---

# Chapter 14. Refinement types and boundary validation

## 14.1 The core idea

A refinement type is a base type plus a predicate over the value:

```bs
type Scale = m where 0.2m <= self <= 3.0m
type Coverage = f32 where 0.0 <= self <= 1.0
type NonEmpty = str where self.len > 0
type Percentage = f32 where 0.0 <= self <= 100.0
```

`self` denotes the candidate value. The predicate is checked in two ways depending on what the compiler knows:

1. **Prove** — when the compiler can discharge the predicate from available facts (literal bounds, a previous check, a branch condition), no code is emitted.
2. **Validate** — when it cannot, and a value crosses a boundary, the compiler emits a validator and the result is a `Result`-typed failure.

This is the *liquid types* idea (Rondon, Kawaguchi, Jhala) in a practical, deliberately limited form: predicates come from a decidable fragment (quantifier-free linear arithmetic over reals/integers, string length and prefix/suffix, set membership, enum membership, and conjunctions/disjunctions/negations thereof), checks are discharged by an SMT solver with a per-obligation timeout, and *failure to decide is not failure to compile* — it degrades to a validator.

## 14.2 Where proofs come from

```bs
const normal_scale: Scale = 1.5m           # proved: 0.2 <= 1.5 <= 3.0 by arithmetic

fn clamp_scale(x: m) -> Scale:
    if x < 0.2m then 0.2m
    else if x > 3.0m then 3.0m
    else: x                                 # proved on this branch: bounds hold

fn scaled(block: Block, factor: Scale) -> m:
    block.scale * factor                    # both sides carry refinements
```

The solver's inputs are *facts in scope*: refinements on parameters, branch conditions, and the results of previous checks. A `match` arm binds facts (`case Some(x) when x > 0:` gives `x > 0` to the body). A failed proof attempt is not an error; it produces a validation site, which the IDE shows as an inlay annotation so that the developer can see exactly where proofs became checks.

***Elaboration.*** The recommended default solver timeout is 200 ms per module with a per-obligation cap of 1 s, all results cached by obligation hash (which makes incremental builds cheap). Obligations that time out are recorded and reported at the end of a build so that the developer knows the validator count — a *quality metric*, not an error. Teams should track that number over time; a rising count means the refinements have outgrown the fragment.

## 14.3 Boundaries force validation

The specification's rule is unambiguous: *"Invalid external data becomes a typed validation error; it is never accepted merely because its source claimed to have the correct type."*

The boundary set is closed and enumerable, which is what makes the rule enforceable:

| Boundary | Validator is emitted |
| :--- | :--- |
| HTTP request body / query / path parameter | yes, on decode |
| WebSocket / WebRTC / protocol message | yes, on decode |
| Replicated store delta from a peer | yes, on merge |
| Durable storage read (from a prior version) | yes, when the contract changed |
| Form field submission | yes, on submit |
| File/stream ingest | yes |
| Device/sensor reading | yes |
| Model output (structured decode) | yes (Chapter 43) |
| `Storage`/`Net` capability results typed as a refined type | yes |
| `unsafe` interop boundary (JS/WASM calls in) | yes |

And the non-boundaries:

| Context | Validator emitted |
| :--- | :--- |
| Literal construction in pure code | no (proved or rejected at compile time) |
| Function-to-function passing of an already-refined value | no (refinement is carried by the type) |
| Deserialization of a value the program itself just serialized | no, *if* the compiler can see both ends in the same artifact (an optimization with a correctness obligation) |

The last row is the interesting one: the compiler may skip a validator only when it can prove the value came from a value of the same type in the same version of the same artifact. Across artifacts, across versions, or across trust boundaries, validation is mandatory.

## 14.4 Validation is a first-class value

Validators are values of type `Validator<T>`, usable and composable:

```bs
let v: Validator<Scale> = Scale.validate
match v.check(user_input):
    case Ok(scale): apply(scale)
    case Err(e): show_error(e.summary, at: e.path)
```

`Validator<T>` composes: `Validator.all([...])`, `Validator.optional`, `Validator.list`, and struct-derived validators that report **all** failing paths rather than the first. This matters for forms: a form with four invalid fields should mark four fields, and a validator that stops at the first error forces the user into a serial fix loop.

Validation errors carry a *path* (`order.items[3].quantity`), a *rule* (the failing predicate, rendered), and a *message template*. The path is what lets the view facet attach the error to the right field automatically (Chapter 32, §32.6).

## 14.5 Refinements flow into interfaces

The specification's most under-appreciated claim is that refinement information is *reusable by the interface layer*:

```bs
field label="Scale":
    slider bind=&mut block.scale
```

The `slider` node needs `min`, `max`, and a step. Because `block.scale: Scale` and `Scale = m where 0.2m <= self <= 3.0m`, the compiler supplies `min = 0.2m`, `max = 3.0m` automatically, and the slider cannot produce an out-of-range value *by construction* — not because a validator rejects it afterwards, but because the control's range is the type's range. When the type changes, the control changes. There is exactly one description of the constraint.

The same flow applies to:

- **Network decoding**: the decoder applies the predicate before accepting (Chapter 37).
- **Database constraints**: the server artifact emits the predicate as a column constraint where the store is durable and the backend supports it (Chapter 35).
- **Documentation**: the generated docs state the constraint once.
- **Test generation**: property tests sample the refined domain (Chapter 49).
- **Zero-knowledge circuits**: a refinement is a natural predicate to prove (Chapter 40).

This is invariant 2 doing real work rather than being asserted.

## 14.6 What refinements cannot do

- **No relational refinements.** `type Interval = ... where self.start <= self.end` — a predicate about *two fields* — is not expressible in the fragment. The workaround is a smart constructor (`Interval.new(start, end) -> Result<Interval, _>`), and the specification is silent on whether relational refinements will be added. ***Open question.*** A restricted relational form (linear inequalities between fields of the same struct) would cover most of the demand at the cost of a much harder solver interaction. → **Closed in edition 3** (P3, §56.1): linear difference atoms are admitted, decided by cycle detection in polynomial time and reported with a witness; products of variables and disjunctive relations stay refused (R3).
- **No quantified refinements.** `[T] where all(self, |x| x > 0)` is not in the fragment. Lists of refined elements (`[Positive]`) express the common case.
- **No refinement on `f64` equality/identity.** Predicates are inequalities and membership; exact float equality is not offered, consistent with §13.3's rejection of derived `Eq` on floats.
- **Refinement is not a security label.** `Secret<T>` and `T where P` are orthogonal: a value can be both, and the compiler tracks them separately.

## 14.7 The cost, honestly

Refinement checking costs build time (solver calls), code size (validators), and developer attention (the fragment's boundaries are visible in error messages). The mitigations are caching, a bounded fragment, and a documented fallback that is *correct by default* — a validator, not an assumption. The failure mode this design is built to avoid is the one liquid-type systems have historically hit: using predicates the solver cannot decide, which produces either a build that hangs or a system that silently assumes.

Chapter 49 discusses how to test validators, and Chapter 53 states the soundness claim precisely: **no value of a refined type exists in the program that has not been either proved or validated.** That is a strong and checkable property, and it is stronger than anything a schema-plus-assertions stack can claim.
