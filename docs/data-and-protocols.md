# Relational Logic, Protocols, Automatic Differentiation, and Canonical Fingerprints

Beyond scripting and UI, BetterScript includes stratified Datalog, session types, automatic differentiation, localization, and structural fingerprinting.

## 1. Stratified Datalog Relations (`rel`)

- Declare extensional/intensional facts and recursive rules directly in `.bs` source:
  ```bs
  rel anchored(parent: str, child: str):
      false
  rel supports(a, b) :- anchored(a, b)
  rel supports(a, c) :- supports(a, b), anchored(b, c)
  ```
- Assert/retract facts at runtime (`anchored.assert(...)`) and query (`query(|x| supports("base", x))`) using semi-naive bottom-up fixpoint evaluation.
- Static stratification checking rejects unstratifiable negative recursion (`R-604`).

## 2. Multiparty Session Types (`session`)

- `session` declarations define global message choreographies (`A -> B: Msg`) and choice branches (`select`/`offer`).
- The checker validates role symmetry and endpoint projection coherence (`S-701`, `S-702`, `S-604`).

## 3. Dimensional Automatic Differentiation (`@diff` and `grad`)

- Annotate scalar differentiable functions with `@diff` and differentiate with `grad(f)`.
- Forward-mode dual-number evaluation propagates derivatives accurately and computes output dimensions (`out_unit - arg_unit`). For `grad(f)`, `x: m -> m^2` produces a unit of `m`, while `x: m -> f64` produces `1/m`.

## 4. Internationalization Catalogues (`catalogue`)

- `catalogue` blocks map locale keys and Unicode CLDR plural categories (`zero`, `one`, `two`, `few`, `many`, `other`) with compile-time completeness checks (`G-210`, `G-212`).

## 5. Canonical Encoding and SHA-256 Fingerprints (`K1`–`K7`)

BetterScript normalizes schemas, row types, effect sets, and contract descriptors through order-invariant canonical rules `K1`–`K7` before hashing with pure-Rust SHA-256:

```bash
bs fingerprint <file.bs>
```

Reordering fields, record keys, or capability rows preserves identical canonical SHA-256 digests (`C-501`–`C-506`).
