# Type System, Units, Refinements, and Ownership

BetterScript uses a single four-layer static type system across scripts, services, persistence, wire protocols, and UI components.

## 1. Core Types and Strictness

- **Primitives:** `bool` (no implicit truthiness), signed/unsigned integers (`i8`..`i64`, `u8`..`u64`), floats (`f32`, `f64`), `str`, `bytes`, `char`, `date`, `time`, `datetime`, `duration`, `color`, `did`, `PublicKey`, `Signature`, `hash<T>`, `ZkProof`, `()`, and `!`.
- **No implicit numeric widening:** `i64` does not coerce to `f64` (`T-271`); convert explicitly via `.to_f64()`.
- **Collections:** `[T]`, `[K: V]`, `Set<T>`, `table<T by key>`, `Queue<T>`, `Grid<T>`, `Rope<str>`, `vec2<U>`, `vec3<U>`, `vec4<U>`, `quat`, `mat3`, `mat4`.
- **Algebraic data types:** `struct`, closed/open `enum`, `trait`, `impl`, `Option<T>` (`Some(T)` | `None`), and `Result<T, E>` (`Ok(T)` | `Err(E)`).
- **Exhaustiveness and derivation:** Pattern matching (`match ... case ...`) checks constructor matrices and reports concrete missing-pattern witnesses (`T-260`). It rejects redundant `default:` arms for closed and built-in enums (`T-262`). `@derive(Eq, Hash, Debug, Ord, ...)` rejects `Eq` and `Ord` for floats without `@eq_approx(tol:)` (`O-311`) and rejects `Debug` and `Hash` for `Secret<T>` (`O-312`).

## 2. Dimensional Unit Checking (`T-214`)

Unit annotations form an Abelian group over length (`m`), mass (`kg`), time (`s`), current (`A`), temperature (`K`), amount (`mol`), luminosity (`cd`), information (`byte`), angle (`rad`), currency (`usd`, `eur`, ...), and UI layout (`px`, `pct`).

- Addition, subtraction, modulo, and ordered comparison require matching dimensions (`T-214`). Compatible scales, such as `5m + 20cm`, normalize automatically to a canonical unit (`5.2m`).
- Multiplication, division, and integer powers (`m / s^2`, `kg * m^2 / s^2`) compose unit exponents. `sin`, `cos`, and `tan` accept `rad` or `deg`; `sqrt` halves unit exponents.
- Custom scaled units use `unit nm: L = 1/1000000000 m`.

## 3. Refinements, Difference Logic, and Bounded Validators

- **Refinement types:** `type NonZero = i64 where self != 0` or `type Window = i64 where end <= start and start + 10 <= end`.
- **Static Difference-Logic Solver:** Quantifier-free constraints (`x - y <= c`, `x <= c`) are verified via Bellman–Ford negative-cycle detection (`T-472`) and out-of-fragment diagnostics (`T-471`).
- **`@verify(strict)` and `cost:` bounds:** `@verify(strict)` requires static discharge (`T-509`). `validator` declarations enforce pure bodies (`E-404`) and asymptotic cost bounds (`cost: <= ...`, `T-618`, `K-503` at runtime).

## 4. Ownership, Borrowing, and Linearity

- Values are affine by default, `Copy` for primitives/unit scalars/`uid<T>`/`@copy` structs, and **linear** when typed `Linear<T>` or marked `@linear`.
- `Linear<T>` resources must be consumed along every control-flow path (`O-301`) and cannot be stored inside `@sync` stores.
- Shared (`&T`) and exclusive (`&mut T`) borrows reject overlapping mutable paths (`O-320`).
