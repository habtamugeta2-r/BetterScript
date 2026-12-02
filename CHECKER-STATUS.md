# Static checker — implementation status (this pass)

This pass closes the highest-impact gaps between the checker and
`LANGUAGE-REFERENCE.md`. All 50 tests pass (`cargo test --release`),
including the 14 new tests in `tests/checker_completeness_tests.rs`.

## What changed

### `compiler/src/checker/types.rs`
- `check_assignable` is now a real structural compatibility gate. It checks
  primitives, integer widening (§3.1), float conversions (`T-271`), quantities,
  vectors, lists, maps, options, results, tuples, borrows, nominal types and
  function types. Previously almost every pair fell through a no-op arm.
- Function types participate in **effect-row subtyping**: a callee with
  `uses { Random }` is assignable to `uses { Random, Net }`, not the reverse.
- Call sites check **arity and parameter types** against the declared signature.
- Field, index and several method results are now inferred from struct and
  collection metadata instead of always returning `Ty::Unknown`.
- `while` conditions and `match` guards must be boolean (`T-214`).
- Undefined identifiers are reported (`N-201`). Imported bindings, struct /
  enum / relation / catalogue / session names and prelude globals are known.
- All `@derive` rules from §3.2 are enforced: `Hash` (`O-313`),
  `Serialize`/`Deserialize` (`O-314`), `Default` (`O-315`), `Ord` (`O-311`),
  and unknown derive names (`O-316`), in addition to the pre-existing `Eq`,
  `Ord`, `Debug`, and `Display` rules. `@derive(Display)` rejects
  `Secret`-bearing fields (`O-312`). `Debug`, `Display`, `Hash`, `Serialize`,
  and `Secret` detection now looks through containers.

### `compiler/src/checker/authority.rs`
- The **closed capability vocabulary** (16 nominal capabilities, §7.1) is
  validated in `uses` rows (`E-405`). Implementation-provided namespaces
  (`Console`, `Fs`, `Env`, …) are accepted as a compatibility extension.
- Flow labels now propagate through fields, indexes, lists, maps, tuples,
  struct literals, assignments, `?`, ranges, closures, `if let`, `match`,
  `start`/`await` and `panic` instead of defaulting to trusted-public.
- `declassify` without `why:` is rejected (`C-511`).
- `attest` targets must be an integrity label (`Validated`/`Trusted`, `F-504`).
- `state` declarations participate in integrity checks (`F-503`).

### `compiler/src/checker/refinement.rs`
- Validator `cost:` bounds are **verified** against a static step count
  (`T-617`). `len`/`size`/`log2` sizes resolve through the product's
  `limits:` section, which is no longer dead state. Validators without a
  bound now produce a `T-617` warning.
- `T-472` reports a **minimal inconsistent cycle** reconstructed from the
  Bellman-Ford predecessor links, as the module documentation promised.

### `compiler/src/checker/ownership.rs`
- `active_mut_tables` is no longer dead: overlapping `get_mut` paths are
  detected anywhere in one statement's expression tree (`O-320`).
- Shared/exclusive **borrow conflicts** are tracked (`O-320`): `&x` and
  `&mut x` cannot both be live in the same expression.

### `tests/checker_completeness_tests.rs`
14 regression tests covering all of the above, plus a guard that the
existing `spatial_studio` example still checks cleanly.

## New diagnostic codes

| Code | Meaning |
| :--- | :--- |
| `E-405` | unknown capability in a `uses` row |
| `C-511` | `declassify` missing `why:` |
| `O-313` / `O-314` / `O-315` | `Hash` / `Serialize` / `Default` derive violations |
| `O-316` | unknown derived operation (warning) |

`T-214`, `T-217`-style structural mismatches, `T-271`, `N-201`, `T-617`,
`F-501`, `F-503`, `F-504`, `O-320` and `T-472` now cover considerably more
programs than before.

## What is still not implemented

This is still a specification-driven implementation, not a conformance
certificate. Rational unit exponents (`m^(1/2)`, `m^(2/3)`, `m^(-1/2)`)
are normalized in `compiler/src/units.rs` (`Unit.dims` is
`[Rational; FULL_DIM_COUNT]`); `Math.sqrt`/`Math.cbrt` lower through
`Unit::pow_rational`. Remaining gaps include fixed-point/decimal types, typestate (`@state`), most of the
48 attributes, validator generation from failed refinements, typestate
transitions, endpoint projection for sessions, runtime `handle` narrowing of capability tokens,
and several accessibility codes. The Rust checker remains a partial but now
much more substantive implementation of the reference.

## Standard library expansion (continuing the same pass)

The static-checker work above was paired with a broad standard-library
expansion (sources in `stdlib/src/modules.rs` and `stdlib/src/core.rs`):

- `std/math`: added `lerp`, `gcd`, `lcm`, `radians`, `degrees`, `is_nan`,
  `is_infinite`, `sign`, `log(x, base?)` and `range(min, max, step?)` alongside
  the transcendental, linear-algebra, statistical and fixed-point surface.
- `std/collections`: added map operations (`map_get`, `map_insert`,
  `map_remove`, `map_keys`, `map_values`, `map_merge`), set operations
  (`set_add`, `set_has`, `set_size`, `set_union`) and list helpers
  (`list_flatten`, `list_index_of`) on top of the queue/priority-queue/index
  additions from the previous pass.
- `std/str`: added `trim`, `trim_start`, `trim_end`, `upper`, `lower`,
  `contains`, `starts_with`, `ends_with`, `replace`, `repeat`.
- `std/random`: added `choice` and `shuffle`.
- `std/test`: added `assert_eq`, `assert_true`, `assert_false`.
- `std/net`: added typed verbs `post` / `put` / `delete` / `head` / `patch`,
  gated behind the `Net` capability handler (`E-403` when unhandled).
- `std/clock` / `std/time`: added `now_ns` and duration `add`.
- `std/fs`: added `read_lines`, `copy`, `rename`.
- `std/env`: added `has`.
- `std/security`: added `kdf`.
- `std/ai`: added `complete` and `embed`.
- The prelude now binds the standard-library module namespaces `Str`, `List`,
  `Collections`, `Web`, `AI`, `Deploy`, `Product`, `Media` and `Spatial` (on top
  of the pre-existing `Math`, `Json`, `Clock`, …) and the checker recognises them,
  so library calls resolve without imports.

A demonstration exercising the new surface is kept at
`examples/stdlib_wave2.bs`; all of its tests pass, and the full suite
(`cargo test --release`, `bs check`, `bs test tests/scripts`) is green.
