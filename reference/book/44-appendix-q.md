# Appendix Q. The BS-Core kernel: rules, theorems, and the fragment boundary

Normative text for Part XV. Everything a reader needs in order to check the kernel themselves — the syntax, the type relation, the semantics including substitution, the two theorems, the fixture family, and the list of what the kernel deliberately does not contain.

## Q.1 Syntax and types

```
T  ::= Bool | Nat | Unit | T × T | T → T
t  ::= true | false | zero | unit | x
     | succ t | pred t | iszero t
     | ⟨t, t⟩ | fst t | snd t
     | if t then t       (implicit else: unit)
     | if t then t else t
     | λx:T. t | t t
     | let x = t in t
```

Values are `true`, `false`, `zero`, `unit`, `succ v`, `⟨v, v⟩`, and `λx:T. t`. Evaluation is call-by-value, left to right.

## Q.2 The rules

**Typing.** The context is a finite map from names to types; `x:T` extends it, shadowing freely.

| Rule | Premises | Conclusion |
| :--- | :--- | :--- |
| T-True/False | — | `Γ ⊢ true : Bool`, `Γ ⊢ false : Bool` |
| T-Zero | — | `Γ ⊢ zero : Nat` |
| T-Unit | — | `Γ ⊢ unit : Unit` |
| T-Var | `x:T ∈ Γ` | `Γ ⊢ x : T` |
| T-Succ | `Γ ⊢ t : Nat` | `Γ ⊢ succ t : Nat` |
| T-Pred | `Γ ⊢ t : Nat` **(load-bearing, kern-001)** | `Γ ⊢ pred t : Nat` |
| T-IsZero | `Γ ⊢ t : Nat` **(load-bearing, kern-001)** | `Γ ⊢ iszero t : Bool` |
| T-Pair | `Γ ⊢ t₁ : T₁`, `Γ ⊢ t₂ : T₂` | `Γ ⊢ ⟨t₁,t₂⟩ : T₁ × T₂` |
| T-Fst / T-Snd | `Γ ⊢ t : T₁ × T₂` (defensive, §77.4) | `Γ ⊢ fst t : T₁` / `Γ ⊢ snd t : T₂` |
| T-If | `Γ ⊢ t₁ : Bool` **(load-bearing, kern-002)**, `Γ ⊢ t₂ : T`, and `unit : T` | `Γ ⊢ if t₁ then t₂ : T` — hence `T = Unit` |
| T-IfElse | `Γ ⊢ t₁ : Bool` **(load-bearing)**, `Γ ⊢ t₂ : T`, `Γ ⊢ t₃ : T` (defensive) | `Γ ⊢ if t₁ then t₂ else t₃ : T` |
| T-Abs | `Γ, x:T₁ ⊢ t : T₂` | `Γ ⊢ λx:T₁. t : T₁ → T₂` |
| T-App | `Γ ⊢ t₁ : T₁ → T₂`, `Γ ⊢ t₂ : T₁` | `Γ ⊢ t₁ t₂ : T₂` |
| T-Let | `Γ ⊢ t₁ : T₁`, `Γ, x:T₁ ⊢ t₂ : T₂` | `Γ ⊢ let x = t₁ in t₂ : T₂` |

**Semantics.** Congruence rules in call-by-value order, plus:

```
pred zero            → zero
pred (succ v)        → v
iszero zero          → true
iszero (succ v)      → false
fst ⟨v₁,v₂⟩          → v₁
snd ⟨v₁,v₂⟩          → v₂
(λx:T. t) v          → t[x := v]
let x = v in t       → t[x := v]
if true  then t      → t
if false then t      → unit
if true  then t₁ else t₂ → t₁
if false then t₁ else t₂ → t₂
```

**Substitution (normative, edition 34.0).**

```
x[x := v]            = v
y[x := v]            = y                                   (y ≠ x)
c[x := v]            = c                                   (c a constant)
(λy:T. t)[x := v]    = λy:T. t                             if y = x
                     = λy:T. (t[z := y])[x := v]           if y ≠ x and y ∈ FV(v), z fresh
                     = λy:T. (t[x := v])                   otherwise
```

and the same three-way rule for `let`. Renaming preserves types, and no rule depends on bound names being distinct.

## Q.3 The theorems, with scope

**77.1 progress.** `⊢ t : T`, `t` closed → `t` is a value or `t → t′`. **Scope: BS-Core only.**

**77.2 preservation.** `⊢ t : T` and `t → t′` → `⊢ t′ : T`. **Scope: BS-Core only, under Q.2's substitution.**

Both were proved on paper (§77.2) and exhaustively tested by class T11: every closed term enumerated up to size six — 298,930 terms, 9,218 well typed — with no stuck term and no type change under reduction. The bound is the bound; see P3 and R21.

## Q.4 What is not in the kernel

| Excluded | Reason | Consequence for the ledger |
| :--- | :--- | :--- |
| ownership, borrowing, linearity | a linear kernel is a different calculus (R22); contexts split and the proofs stop fitting in an afternoon | S3 has fixtures (T3), no kernel evidence |
| effects, capabilities, handlers | needs a second judgement and a monotonicity result, not preservation | S4, S14 as at v32.0 |
| information-flow labels | the theorem is noninterference — relational, over two runs | S5' as at v32.0 |
| units, refinements, indexed types | the theorem needs a solver, and a solver is a separate claim | not in scope at any rung |
| records, variants, protocols, components, views | surface: they must elaborate (§78.1), and elaboration is unverified | the whole of Parts II–VI sits behind the seam |
| recursion, mutation, concurrency | preservation holds, termination does not; the kernel would need a step index | excluded, and the exclusion is why `BS-Core` normalises |
| modules, packages, deployment | nothing in the two theorems refers to them | S7', S8'', S12, S15, S16 untouched |

Q.4 is the most important table in this book for anyone evaluating its claims, because it is the list of what "the kernel is sound" does **not** cover — which is nearly everything the language exists for.

## Q.5 Classes, scopes, and the arithmetic at v42.0

**T11 — kernel progress and preservation.** Fixtures are terms with expected verdicts (§76.3); the pass criterion is that no well-typed closed term within the bound is stuck or changes type, and that the loose relations of Q.2 are refuted by their named terms.

**T12 — elaboration.** Specified at v40.0, **unexecuted**: for each surface construct with an elaboration rule, a surface term, its kernel translation and the expected kernel type; for each construct in Q.4, a refusal fixture. Executing T12 requires an implementation, which §64.6 forbids.

The ladder is indexed by **(guarantee, scope)** — scopes `kernel`, `source`, `artefact` — never by guarantee alone. The profile name is `v42-kernel`. At v42.0: E4 0 · E3 8 (S1 at kernel scope counts as one rung, printed as `S1(kernel) E3 / S1(source) E1`) · E2 5 · E1 3 · **covered 0**, because C1–C4 are evaluated per scope and no scope satisfies C4.

## Q.6 What the kernel licenses, in one paragraph

It licenses the sentence *"for eleven term forms, a well-typed closed term does not get stuck and does not change type, proved on paper and exhaustively tested to size six"*. It does not license *"BetterScript is type-sound"*, because the surface elaborates into the kernel through an unchecked translation (T12), the features the language is built around are excluded by design (Q.4), and the theorems were never reviewed by anyone but their author (C4). The distance between those two sentences is the honest measure of forty-two editions of work.

## Q.7 Incidents and refusals registered here

| Id | Kind | Content |
| :--- | :--- | :--- |
| **F4** | specification defect | naive substitution made preservation false; found by exhaustion on `let x = true in λx:Nat. x`; fixed in the document as Q.2's capture-avoiding rule |
| **R21** | refusal | "exhausted" and "proved" are not synonyms, and this book will not use the vocabulary of verification for a bounded search |
| **R22** | refusal | linearity is not in the kernel, and this is a refusal rather than a deferral: the fragment's audibility is worth more than the theorem it would buy |
| **Q35** | closed question | does the kernel need linearity to be worth having? — no, and the answer is R22 |
| **Q38** | open question | are kernel results transferable to a surface language at all, or is the surface trusted on fixtures forever? |
