# Part XV — Editions thirty-three to forty-two: the decade of the kernel

*Specification work; no implementation. The decade of evidence ended by refusing to claim that BetterScript is verified, and printed the number that proved it: seven of ten classes executed, zero guarantees covered. This part is the only honest response available to a document — it stops testing the rules and starts proving a fragment of them.*

Part XIV's instruments were models and corpora: they check what a rule *does* on cases someone thought of. That is the right instrument for a language whose implementation does not exist, and it has a ceiling that no additional fixture can lift. A model of ownership that agrees with the chapter is evidence about the chapter; ten thousand random programs are evidence about ten thousand programs.

There is one instrument that is not a sample, and it is available to a specification even with no implementation: **write down a fragment small enough to reason about completely, state the theorems that matter for it, and then exhaust it.** Exhaustion is not proof, but it is a different kind of evidence from a corpus, because the search is bounded by a *size* rather than by imagination. The decade of the kernel is that instrument, applied to the smallest fragment that still deserves the name BetterScript.

# Chapter 75. Why proof, after a decade of evidence

## 75.1 The gap the evidence decade could not close

| Question | Corpus answer (Part XIV) | What a kernel answers |
| :--- | :--- | :--- |
| Does a well-typed program get stuck? | not on the 9,218 terms tried | not on any term up to size six (§77.3) |
| If a rule's premise is deleted, what breaks? | a fixture fails, if one exists | a *named term* refutes the theorem (§77.4) |
| Is the type relation still sound when the semantics is naive? | invisible to a corpus | preservation fails on `let x = true in λx:Nat. x` (F4) |
| What does the proof assume? | the profile names the model | the theorem names its fragment, in the theorem |

The third row is not hypothetical. Writing the kernel and exhausting it found a defect that seven classes and a hundred and nineteen fixtures had not touched, because no fixture in the corpus happened to shadow a binder: **substitution.** A naive `t[x := v]` makes preservation false, and the refutation is three lines long.

## 75.2 Why a fragment, and which

A kernel is only useful if it is *smaller than the language in a principled way*. The choice of what to leave out is therefore the design, and it is stated before the rules so that it cannot be retrofitted.

BS-Core keeps: functions, pairs, booleans, naturals, unit, `let`, conditionals, and call-by-value evaluation with a store-free semantics. Eleven term forms, five type forms, and a context.

BS-Core excludes, for stated reasons:

| Excluded | Why it is not in the kernel |
| :--- | :--- |
| linearity and typestate | changes the theorem: the statement becomes about contexts that split, and the fragment stops being small |
| effects and capabilities | the interesting theorem is a *refinement* (effects grow monotonically along a reduction), which needs a second judgement |
| information-flow labels | the theorem is noninterference, which is a *relational* statement over two runs, not a preservation property |
| units and refinements | the theorem is undecidable without a solver; the solver is a separate claim with its own evidence |
| records, variants, protocols, components | surface: they elaborate into the kernel, and elaboration is the unverified seam (§78) |
| recursion and mutation | termination is not preserved by reduction; the kernel would need coinduction or a step index |

The exclusion list is the honest part of the decade, and it is printed in every kernel verdict. A reader who wants to know whether BetterScript is sound will not find the answer here; a reader who wants to know what *can* be established, and exactly how far it reaches, will.

## 75.3 The five laws of a proof decade

Part XII compounded under laws of change, Part XIV under laws of measurement; Part XV compounds under laws of *proof*, and the first is the one that keeps the other four honest.

**PR1 — The fragment is named in the theorem.** No result in this part is stated without the fragment it holds in. "Preservation for BS-Core" is a result; "preservation" is a slogan.

**PR2 — Every premise earns its place by a refutation.** For each premise in a rule that a theorem depends on, the part must produce the term that breaks the theorem when the premise is deleted. A premise that no term can refute is not load-bearing, and the part says so rather than pretending.

**PR3 — Exhaustion is not proof, and is never called proof.** The bound, the grammar and the enumeration order are printed with every verdict (R21).

**PR4 — The seam is instrumented.** The gap between the kernel and the language is *elaboration*, and the only thing that can be said about an unverified seam is what must be preserved across it (§78.1). Every surface construct therefore carries an elaboration obligation or is declared outside the kernel's reach.

**PR5 — A kernel may only reduce what it covers.** No guarantee moves up the ladder because a *fragment* of it was proved. S1 at kernel scope is not S1, and §79.4 refuses the upgrade in writing.

## 75.4 What the decade does not do

It does not mechanise. There is no proof assistant in this book's toolchain and no machine-checked proof, only a machine-executed enumeration plus paper proofs whose steps are short enough to audit by reading. The distinction matters enough to be a refusal (§79.3): the phrase "machine-checked" will not appear in this book in connection with anything the book itself produced.

It also does not claim the kernel is BetterScript. The kernel is a fragment chosen because its theorems are provable in an afternoon; the language is a decade of surface whose elaboration into that fragment is exactly as unverified at v42.0 as it was at v22.0. What has changed is that the *target* is now written down, and a target that is written down can be tested by someone else.
