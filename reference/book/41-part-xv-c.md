# Chapter 77. Editions thirty-six to thirty-eight: progress and preservation

Two theorems, stated for BS-Core and for nothing else. The proofs are short because the fragment is small; they are written out because a proof whose steps cannot be read is a claim, not a proof.

## 77.1 The statements

**Theorem 77.1 (progress).** If `⊢ t : T` for a closed term `t`, then either `t` is a value or there exists `t′` with `t → t′`.

**Theorem 77.2 (preservation).** If `⊢ t : T` and `t → t′`, then `⊢ t′ : T`.

Both are stated at edition 36.0, and both carry a scope annotation in the theorem itself, not in a footnote: *for BS-Core, at the size bound the class executes*. Theorem 77.2 is only true under capture-avoiding substitution (§76.2); the first draft of the kernel satisfied neither statement's hypothesis-cleanliness, and the search found it before the proofs were written, which is the correct order of events and the reason edition 34.0 precedes edition 36.0.

## 77.2 The proofs, in the form that was audited

**Progress** by induction on the derivation of `⊢ t : T`.

*Case constants, `unit`, `λ`.* These are values.

*Case `succ t₁`.* By induction `t₁` is a value or steps. If it steps, the congruence rule applies. If it is a value, `succ v` is a value by the definition — note that this requires `v` to be a value of type `Nat`, i.e. `zero` or `succ v′`, which follows from the canonical-forms lemma.

*Case `pred t₁`, `iszero t₁`.* By induction and congruence; at a value, the canonical-forms lemma delivers `zero` or `succ v′`, and the rule fires. **This case is where the `t₁ : Nat` premise is used**, and without it the case is unprovable: `pred true` is well typed and has no step (§77.4).

*Case `fst t₁` / `snd t₁`.* Congruence, then canonical forms on the pair. Without the pair premise, `fst true` sticks.

*Case `⟨t₁,t₂⟩`.* Both components step or are values; if both are values, the pair is one.

*Case `t₁ t₂`.* Congruence on `t₁`, then on `t₂`; at two values, canonical forms gives `t₁ = λx:T. t′`, and β fires. **Substitution must be capture-avoiding**, or the result's type is not the one the application rule promised — the failure mode of F4.

*Case `if t₁ then t₂` / `cond t₁ t₂ t₃`.* Congruence on `t₁`; at a value, canonical forms gives `true` or `false` because `t₁ : Bool` was required. **Delete that premise and the case is unprovable**: `if zero then true` is stuck (§77.4).

*Case `let x = t₁ in t₂`.* Congruence until `t₁` is a value, then substitution. Same obligation as β.

**Preservation** by induction on the step relation, with the standard substitution lemma:

*Lemma 77.3 (substitution).* If `Γ, x:T ⊢ t : U` and `⊢ v : T`, then `Γ ⊢ t[x := v] : U`, provided substitution is capture-avoiding and renaming preserves types (Q.2).

*Lemma 77.4 (canonical forms).* A closed value of type `Bool` is `true` or `false`; of `Nat` is `zero` or `succ v`; of `T₁ × T₂` is a pair of values; of `T₁ → T₂` is a lambda.

Each step case is then immediate: congruence cases follow by induction and the rule's congruence, and the β and `let` cases are Lemma 77.3. The whole of the difficulty is in the two lemmas, which is why the kernel states them as rules rather than as folklore.

## 77.3 What the machine adds to the paper

The proofs above are three pages of prose that a reader must trust. The class executes the *statements* over every closed term up to size six, and the two very different kinds of evidence are kept apart on purpose.

| | Paper proof | T11 exhaustion |
| :--- | :--- | :--- |
| covers | all terms in the fragment | 298,930 enumerated terms, 9,218 of them well typed, size ≤ 6 |
| can be wrong by | a missed case, a lemma that is false | a term the enumeration cannot build |
| found F4? | would have, if the substitution lemma were checked against a binder | **yes**, on the sixteenth preservation failure, in 0.5 seconds |
| cost | an afternoon of care | half a second, every rebuild |
| what it licenses | a claim about the fragment | a claim about the bound |

The last row is the discipline of law PR3. T11 does not prove Theorem 77.2; it *fails to refute* it on a large, machine-generated, printed-at-build-time sample. On the day the sample was first run it did refute it — which is the only evidence needed that the sample is worth running.

## 77.4 Three theorems that fail if you delete one premise

Law PR2 requires every premise to earn its place with a refutation. Three do, and each refutation is a fixture:

| Premise deleted | Theorem that fails | Refuting term | Fixture |
| :--- | :--- | :--- | :--- |
| `pred`/`iszero` take a `Nat` | progress | `pred true` — well typed, no step | `T11/kern-001` |
| `if`'s condition is a `Bool` | progress | `if zero then true` — well typed, stuck | `T11/kern-002` |
| substitution is capture-avoiding | preservation | `let x = true in λx:Nat. x : Nat→Nat` steps to `Bool→Bool` | `T11/kern-003` |

Two further premises earned their place by a different route, and the chapter records them as *not* load-bearing in the kernel: `cond`'s branch-type agreement is redundant given `unit`'s single value, and the pair premises on `fst`/`snd` are implied by the canonical-forms lemma once pairs are the only product form. Both are kept, and both are marked in Q.2 as **defensive**: they cost nothing here, and they will matter when the kernel grows a second product form. Marking a premise as defensive rather than discovering it is defensive a decade later is the whole value of writing the refutations down.

## 77.5 Edition 38.0 — what the two theorems do not say

Preservation and progress are *safety*: nothing gets stuck, and types survive reduction. They say nothing about:

- **termination.** `BS-Core` has no recursion, so every closed well-typed term normalises — but only because the fragment excludes recursion by fiat (§75.2), not because a theorem says so. A kernel with `fix` would need a different result and a different proof.
- **the source language.** The theorems are about eleven term forms. BetterScript has units, refinements, ownership, effects, labels, protocols and components, none of which appear in either statement.
- **the semantics of the surface.** A well-typed surface program that elaborates to a stuck kernel term is not refuted by Theorem 77.1; it is refuted by nothing in this part, because elaboration is unchecked (§78).

Stating this list is edition 38.0's entire content. It is short, and it is the most important page in the part, because the failure mode of every kernel project is a reader who remembers "sound" and forgets "fragment".
