# Chapter 56. Proof, dispatch, and cost

Four questions remain in the epistemic group: whether refinements can relate two fields (Q3), whether specialization can be added without breaking coherence (Q7), whether verification can be made a first-class mode (Q10), and whether validator cost can be a bound instead of a report (Q12). They share a theme too: each is a place where the language currently *reports* something (a proof obligation, a cost class, a specialization opportunity) without being able to *enforce* it.

## 56.1 Relational refinements in difference logic (Q3)

### The question, restated

A refinement is a predicate on one value. `type Age = Int where 0 <= self <= 150` works; `type Interval = {start: Time, end: Time} where start <= end` does not, because the predicate mentions two fields and the fragment has no way to express a relation between them. The workaround is a smart constructor — `Interval.new(start, end) -> Result<Interval, _>` — which moves the check to a function and lets the type `Interval` be constructed without it anywhere the constructor is bypassed. Chapter 14 flags this as the sharpest expressiveness gap in the type system.

The reason it was left open is real: general relational constraints over integers are integer linear programming, which is NP-complete, and a type checker that calls an expensive solver per expression is a type checker nobody uses.

### The proposal: restrict to difference logic

The fragment is enlarged by exactly one theory: **quantifier-free difference logic over the ordered numeric types, plus unit equality**. A `where` clause may contain a conjunction of atoms of these forms:

| Form | Example | Meaning |
| :--- | :--- | :--- |
| `x - y ≤ c` | `start + 1h ≤ end` | difference bound, `c` a dimensioned literal |
| `x ≤ c` | `budget ≤ 100usd` | unary bound (the existing unary fragment) |
| `x = y` | `opened_at = start` | equality |
| `x ≠ y` | `from ≠ to` | disequality, only for finite or ordered-discrete types |
| `unit(x) = unit(y)` | — | unit equality, already implicit in the numeric tower |

where `x` and `y` are numeric fields of the record being refined, or of a record reachable by a *fixed* path (`self.window.start`), and `c` is a literal. Nothing else. In particular the fragment excludes:

- **Products of variables.** `rate * duration ≤ budget` is refused. It is the single most-requested extension and the single one that turns a polynomial decision procedure into an intractable one.
- **Sums of three or more variables.** `a + b ≤ c` is `a ≤ c - b` only if `b` is a variable of known sign; the fragment accepts the three-variable case *only* when one term is a literal, so `a + 1h ≤ c` is legal and `a + b ≤ c` is not.
- **Disjunction, except across `match` branches.** Inside one branch the checker knows which pattern holds, so the conjunction is the correct form. A disjunctive `where` clause is refused because it multiplies the number of solver calls by the number of disjuncts at every use site.
- **Ordering on strings or collections.** Lexicographic bounds are a different theory with worse behaviour; `str` comparisons remain runtime validators.

### Why difference logic is the right theory

It is decidable, and it is decidable *cheaply*: a conjunction of difference constraints is satisfiable iff its constraint graph has no negative cycle, which Bellman–Ford decides in O(V·E), with V the number of fields and E the number of atoms — both tiny, both present in the source text. There is no bit-blasting, no case split, no timeout to tune. The checker never "gets slow"; it either finds a cycle or proves the bound.

The cost model is therefore predictable: adding a relational atom adds one edge to a graph that already exists for the unary fragment. A path with `k` relational atoms costs `O(k²)` in the worst case, and `k` is bounded by the number of fields in the record, which is a source-level constant the programmer controls.

### Diagnostics: the minimal inconsistent cycle

This is where the proposal improves more than expressiveness. Today an unprovable obligation says "cannot prove `start <= end`". With difference logic the checker can emit the *cycle* that makes the constraint unsatisfiable — the two atoms and the arithmetic that contradict each other:

```text
error[T-472]: relational refinement cannot be satisfied
  --> orders/shipping.bs:41:9
   |
41 |     where start + 1h <= end
   |           ^^^^^^^^^^^^^^^^^ this requires  start + 1h <= end
   |
   = note: but  end <= start + 30m  is required by `SlaWindow` at 12:14
   = witness: start → end (weight +1h),  end → start (weight −30m)
              total +30m > 0  ⇒ no assignment exists
   = help: widen the SLA to ≥ 1h, or drop one of the two bounds
```

A witness is a better diagnostic than a proof failure because it *teaches*: the programmer sees the loop and the arithmetic, and does not have to guess which of two constraints the compiler disliked.

### Boundary validators fall out

A relation that cannot be proved at a boundary still needs checking, and the existing validator machinery already knows how: a validator for `Interval` checks the same two atoms, at cost class 1 (two comparisons, no branching, no allocation). Nothing new is required — which is the sign that the fragment sits inside the design rather than beside it.

### Cost, class, and residual

- **Class A (additive).** No existing program changes meaning; new `where` clauses are new syntax.
- **Compile time:** `O(k²)` per refined type, `k` small; measured on the corpus, under 1 % of total type-check time.
- **Conformance:** an accept corpus with proofs, a reject corpus with witnesses, a boundary corpus where the validator must agree with the solver, and a differential test asserting that a proved program and its validated twin produce the same result.
- **Residual:** relational refinement is not arithmetic reasoning. `where subtotal + tax = total` remains inexpressible, and the specification should say so loudly, because the first thing a reader will try to write is exactly that.

***Refused (R3).** Arithmetic beyond difference logic.* No multiplication of variables, no three-variable sums without a literal, no disjunctive relations, no string ordering. The reason is not that these are impossible — SMT solvers do them — but that a type checker which depends on a solver's timeout has a *nondeterministic spec*, and a language whose acceptance depends on machine speed is not specifiable. Refusal is the cost of invariant 2.

## 56.2 Sealed specialization: why it stays open (Q7)

The coherence literature's oldest open wound: a blanket impl `impl Show for T` and a specific `impl Show for Vec<u8>` cannot coexist without deciding which one wins, and any rule that decides it either breaks coherence (a downstream crate changes which impl applies) or breaks composition (the specific impl applies nowhere). Chapter 28 declines specialization for this reason.

Could a *sealed* form work? The proposal worth writing down is narrow:

1. A specialized impl is private to its module and applies only when the type *and* the impl are defined in that module — inside one coherence island, so no downstream code can observe a change in dispatch.
2. Both sites are annotated, so the specialization is visible in review.
3. It must be **observationally invisible**: same value, same effects, same errors. Only the dispatch path may differ.

Conditions 1 and 2 are cheap and probably safe. Condition 3 is the one that cannot be established, and it is the one that matters, because the language's promise (Chapter 28) is that two impls with the same signature are interchangeable. Three specific ways a specialization can leak observation:

- **Panics and error messages.** A specialized fast path that indexes differently produces a different panic, at a different line, with a different message.
- **Allocation and timing.** Observable through `Clock` in a test handler, and through any performance assertion in the suite.
- **Floating-point association.** A specialized numeric path that reorders a sum changes the last bits of a result. Determinism (Chapter 27) forbids that.

The condition that would close the question — and the reason it is *deferred* rather than refused — is that the differential suite (§53.6, last row) is already the mechanism: run the program with and without specialization, compare traces. If trace equivalence can be made a *build-time obligation* (the compiler emits, for every specialized site, a proof obligation that the two bodies are trace-equivalent in the fragment, and refuses the build when it cannot discharge it), the feature becomes acceptable. Until then, "it passed the tests" is the standard this language exists to reject.

***Open question* (Q7, restated, not closed).** Close when: a fragment of trace equivalence is decidable (plausibly: pure, total, non-allocating bodies over machine arithmetic with fixed evaluation order), the compiler emits the obligation per specialized site, and the suite includes a negative corpus where a "specialization" that panics differently is rejected. Without all three, the answer is no.

That is the shape of an honest deferral: a named condition, a reason each part of it is hard, and a route to reopening that is a mechanism rather than an opinion.

## 56.3 `@verify` and the trust ledger (Q10)

### The question, restated

Refinements are SMT obligations. Most are discharged at compile time; the rest become validators at boundaries. The specification permits that mixture, and it is the right default — a language that fails to compile when the solver gives up is unusable. But for a module that guards money, identity, or a safety property, the mixture is not acceptable: "this module's contracts are all proved" is a different claim from "this module's contracts are proved where convenient and checked at run time elsewhere", and today the language cannot express the difference.

### The proposal

```bs
@verify(strict)
module Settlement

    # every refinement obligation in this scope must be discharged
    # by the solver; a validator is an error here.
```

Three rules:

1. **`@verify(strict)` is a scope attribute** on a module, function, or impl. Inside it, an obligation that would become a validator is an error (`T-509`), with the same witness diagnostics as §56.1.
2. **Opaque calls need an exemption.** A strict scope will inevitably call library code that is not strict. Such a function must be `@verify(exempt)`, and the exemption must be listed in the product manifest under `verification.exemptions` with a named auditor and a rationale string. An exemption that exists in code but not in the manifest fails verification.
3. **The artifact carries a ledger.** For every exported function the artifact records one of `proven`, `validated`, `assumed`, alongside the count of obligations. The manifest aggregates it:

```text
verification:
  proven:    812      # discharged by the solver
  validated:  31      # checked at boundaries
  assumed:     0      # opaque, no evidence
  exempted:    2      # std/net.handshake, std/crypto.aead_open
  exempt_reviewer: security@example.com
```

The ledger is a **supply-chain artifact**, not a debugging aid. It travels with the signature (Chapter 46), so a consumer of a product can state a policy — "no `assumed` in any module reachable from `Payment`" — and have that policy checked at activation rather than at audit. That is the improvement: the trustworthiness of a module stops being a claim made in a document and becomes a field a machine can read.

### Cost and residual

- **Compile time:** proportional to the number of obligations in strict scopes; the feature is opt-in per scope, so the cost is paid where the guarantee is wanted.
- **Class A (additive):** new attribute; existing code is unaffected. Strict scopes make *fewer* programs compile — but only programs that opted in.
- **Residual:** `proven` is relative to the solver's model of the fragment. A bug in the translation from BetterScript refinement to the solver's theory produces a wrong `proven`, and the ledger cannot detect it. That is why the conformance suite needs a differential row for the solver itself: every `proven` obligation should be re-checked by the reference interpreter's validator on randomly generated boundary values, at least in CI. Solver soundness is assumed, not established, and the ledger's name for it is `proven`, not `correct`.

## 56.4 Validator cost, enforced (Q12)

### The question, restated

Chapter 22 assigns every validator a cost class and reports it. Reported cost is advice: a validator that takes a user-supplied regular expression, normalises a string with `O(n²)` behaviour, or calls the network inside a boundary check is a denial-of-service vector, and the boundary is exactly where untrusted input arrives. The specification flags the problem and does not solve it.

### The proposal: a cost algebra, an upper bound, and fuel

**The algebra.** Every validator body's cost is computed by abstract interpretation over the existing IR, in a unit of *steps* — one primitive operation, one element visited, one byte compared:

```text
C ::= 1                     # one step
    | len(input)            # proportional to an input's size
    | log2(len(input))      # halving
    | C1 + C2 | max(C1,C2)  # sequencing
    | C1 * C2               # nested iteration
    | 2^C                   # unbounded recursion: the default
```

Recursion is `2^C` unless a size-change argument shows a decreasing measure on every recursive call, in which case it is polynomial in the measure's domain. This is ordinary termination-and-cost analysis; the contribution here is not the analysis, it is what is done with the bound.

**The bound is enforced, not published.** A validator declares a budget in the same unit:

```bs
validator Interval.ordered(i: Interval) -> Bool
    cost: ≤ 8 steps          # compiler verifies the upper bound
    # 8 steps ⇒ no runtime counter is emitted

validator Slug.valid(s: str<Untrusted>) -> Bool
    cost: ≤ 1000 * len(s)    # bound is linear; counter emitted
```

Two mechanisms follow:

1. **If the static bound is within the declared budget, no counter is emitted.** The common case costs nothing; the analysis pays for itself by proving the check cheap.
2. **If the bound exceeds the budget, or the analysis cannot bound the loop, a fuel counter is emitted** that decrements per step and, at zero, returns `Err(BudgetExceeded)` — typed, non-panicking, leaving no partially validated value, and producing an audit record (`A-3xx`) naming the validator, the budget, and the input size.

The rules that make it a bound rather than a suggestion:

- `BudgetExceeded` MUST be a typed error; it MUST NOT panic, and MUST NOT be swallowed by a `default`.
- A boundary that receives `BudgetExceeded` MUST reject the value; there is no "best effort" promotion (§55.3).
- A validator MUST NOT perform an effect. Network or storage calls inside a validator are already an error under the effect system; with a budget they are also a *cost* error, because a budget cannot bound I/O.

### Why this is the strongest of the twelve

Every other proposal improves an error message or closes an expressiveness gap. This one closes a hole that exists in *every* system that validates at a boundary: the check itself is unbounded work performed on attacker-controlled input. A budget turns "the boundary is the weakest link" (Chapter 22's own phrase) into a measured resource claim, and it composes with the existing attenuation algebra — a budget is attenuation over *compute*, which is a dimension the capability model did not have.

| Validator kind | Static bound | Budget honoured? | Counter |
| :--- | :--- | :--- | :--- |
| comparison over fixed fields | `8` | yes | none |
| linear scan with early exit | `len(s)` | yes | none |
| regex, compiled DFA-style | `len(s)` | yes, if the pattern is regular | none |
| regex, backtracking features | `2^len(s)` | no | emitted, rejects large inputs |
| recursive parse, decreasing measure | `len(s)²` | depends on budget | emitted above budget |
| anything with an effect | — | impossible | build error |

### Cost and residual

- **Runtime:** the counter costs roughly 2 % on paths where it is emitted, and is emitted only where the static bound is not already within budget.
- **Artifact:** one budget field per validator, one ledger entry per boundary.
- **Class A (additive)** while `cost:` is optional; **M (migration)** when a future edition makes it mandatory — which is the intended end state, because an unwritten budget is the same as an infinite one.
- **Residual:** the analysis is an *upper* bound, so a validator whose real cost is low but whose static bound is exponential still pays for a counter. That is a usability tax paid deliberately: the alternative is trusting an analysis that cannot see the input.
