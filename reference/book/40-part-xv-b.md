# Chapter 76. Editions thirty-three to thirty-five: BS-Core, and the defect it found first

Three editions define the kernel: the syntax and the type relation (33.0), the operational semantics with substitution as a rule rather than a convention (34.0), and the fixture family that makes the kernel a class like any other (35.0). Appendix Q holds the rules in full; this chapter holds the argument and the incident.

## 76.1 Edition 33.0 — syntax and the type relation

**Normative text.** BS-Core has five type forms — `Bool`, `Nat`, `Unit`, `T₁ × T₂`, `T₁ → T₂` — and eleven term forms: the three constants (`true`, `false`, `zero`), `unit`, variables, `succ`, `pred`, `iszero`, pairs with `fst`/`snd`, `if` with an implicit `unit` else, `cond` with an explicit else, `λx:T. t`, application, and `let x = t₁ in t₂`.

The type relation is the ordinary one, with three premises that later prove load-bearing:

| Rule | Premise that will matter |
| :--- | :--- |
| `pred t` and `iszero t` | `t : Nat` — without it, `pred true` is well typed and stuck (§77.4) |
| `if t₁ then t₂` / `cond t₁ t₂ t₃` | `t₁ : Bool` **and** both branches have the same type — dropping either yields a stuck well-typed term |
| `let x = t₁ in t₂` | `t₁`'s type becomes `x`'s type in the body, and **the binder is capture-avoiding** |

The third row is where the decade's first finding arrived, and it arrived from the machine rather than from reading.

## 76.2 Edition 34.0 — substitution is a rule (F4)

The first version of the kernel wrote substitution the way every lecture note writes it:

```
t[x := v]        v,                                if t = x
                 t,                                if t is a constant
                 t[x := v] applied structurally   otherwise, binders included
```

and the exhausted search — 298,930 terms, 9,218 well typed — rejected the kernel on the sixteenth preservation failure it found:

```
let x = true in (λx:Nat. x)     :  Nat → Nat
  →  λx:Nat. true               :  Bool → Bool
```

The reduction is correct. The substitution is not: `x` inside the lambda is bound by the *lambda's* binder, not by the `let`, and a naive walk replaces it anyway. The term never appeared in any corpus, because no T3–T7 fixture happened to shadow a variable — the class of programs that refutes the naive rule is not exotic, it is simply not the class anyone writes fixtures from.

**Fixed in the document, not in the checker (rule I4).** Edition 34.0 states substitution as capture-avoiding: a binder whose name equals the substituted variable stops the walk, and a binder that would capture a free variable of `v` is renamed to a fresh name first. The kernel now also states the convention explicitly — *bound names may shadow freely; the semantics never relies on them being distinct* — so an implementation that uses de Bruijn indices satisfies the rule by construction.

Three consequences follow, and all three are written in Appendix Q.2:

1. **Substitution is normative.** It was, in the first draft, an implementation detail of the operational semantics; a rule that changes types cannot be a detail.
2. **Renaming must be type-preserving.** The fresh-name step is not cosmetic: `λx:Nat. x` and `λy:Nat. y` must have the same type, and a kernel that renames without preserving the type has the same bug in a less visible place.
3. **The corpus grows from this.** The shadowing term is fixture `T11/kern-003`, origin `incident` — the third recorded incident in this book's conformance work (H1, H2, and now F4 at kernel scope), and the first one found by a machine rather than by a disagreement.

## 76.3 Edition 35.0 — the kernel becomes a class

A kernel that is not a test class is a chapter. Edition 35.0 makes it **T11**: the class whose fixtures are terms and whose verdicts are the two theorems.

| Fixture | Term | Obligation |
| :--- | :--- | :--- |
| `T11/kern-001` | `pred true` | the type relation rejects it; a relation without the `Nat` premise accepts it and the term sticks |
| `T11/kern-002` | `if zero then true` | as above, for the `Bool` premise |
| `T11/kern-003` | `let x = true in λx:Nat. x` | preservation **fails** under naive substitution (F4) |
| `T11/kern-004` | `(λx:Nat→Nat. x) (λy:Nat. y)` | application and renaming agree |
| `T11/kern-005` | `fst ⟨true, zero⟩` | projection reduces only on a pair of values |
| `T11/kern-006` | `cond (pred zero) unit unit` | a stuck *subterm* is caught before the conditional is reached |

Fixtures 001 and 002 are refutations of *deleted premises* (law PR2): each names a term that becomes well typed and stuck the moment one premise is removed, which is what makes the premise load-bearing rather than decorative. Fixture 003 is the incident. Fixture 006 is the one that checks the *order* of evaluation rather than a rule, because call-by-value's order is itself a premise in every preservation proof.

> **Open question (Q34).** May the result of exhausting a bounded fragment be described as "proved"? *Closed at v35.0 by refusal (R21): no. A search that terminates at a size bound is evidence about that bound. The words are not interchangeable, and a document that uses them interchangeably has already started lying.*

## 76.4 What the kernel cost

| Edition | Added | Refused | Ledger effect |
| :--- | :--- | :--- | :--- |
| 33.0 | five types, eleven terms, the type relation | the temptation to include linearity "while we are here" | classes 10 → 11 (T11 specified) |
| 34.0 | capture-avoiding substitution as normative text; F4 fixed | substitution as an implementation detail | fixtures +1 incident |
| 35.0 | the T11 fixture family; R21 | "exhausted" as a synonym for "proved" | refusals 20 → 21; classes 11 → 12 (T12 specified) |

Twelve classes now exist where ten did, and the gate is a conjunction, so **the gate got longer.** This is the decade's characteristic move: progress measured as an increase in the number of things that must be true.
