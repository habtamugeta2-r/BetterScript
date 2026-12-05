# Chapter 78. Editions thirty-nine to forty-one: the seam

A kernel that does not connect to the language is a hobby. The connection is elaboration — source terms translated into kernel terms — and it is the largest unverified thing in this book, larger than any of the twenty-two editions of surface. Editions 39–41 do not verify it. They do the only honest thing available: they say exactly what would have to be true, and they make the obligation checkable in principle.

## 78.1 Edition 39.0 — the elaboration obligation

**Normative text.** For every surface construct, either an elaboration rule into BS-Core is given, or the construct is declared **outside the kernel's reach** and named on the list in Q.4. There is no third status.

The obligation has three parts, and all three are needed for a kernel result to say anything about a surface program:

| Part | Statement | Status at v42.0 |
| :--- | :--- | :--- |
| **Type agreement** | if `Γ ⊢ s : T` in the surface, then `Γ̂ ⊢ ⟦s⟧ : T̂` in the kernel | stated per construct; unproved |
| **Reduction commutation** | if `s → s′`, then `⟦s⟧ →* ⟦s′⟧` | stated per construct; unproved |
| **Observational agreement** | a kernel value corresponds to a surface value, and no surface step is lost | stated for the fragment; **not** stated for effects (§78.3) |

The third part is where the honest difficulty lies, and the decade's contribution is to say so before a reader discovers it. For pure terms, elaboration commutes with reduction in the obvious way. For anything with an *effect*, the surface can step in ways the kernel cannot express, because the kernel has no effects at all: `⟦s⟧` is a pure term and the effect is in the deltas that the kernel does not model. Reduction commutation therefore holds *modulo an effect log*, and the log is exactly the thing that was excluded from the fragment in §75.2.

## 78.2 Edition 40.0 — T12, elaboration, specified and unexecuted

Since the obligation is per-construct and mechanical in shape, it is also testable in shape. Edition 40.0 specifies **T12**: for each construct with an elaboration rule, a pair of fixtures — the surface term, its kernel translation, and an expected kernel type — plus a *negative* fixture for each construct declared outside the kernel's reach, which must be refused by the elaboration rather than silently translated.

T12 is specified at v40.0 and **executed nowhere**, because executing it needs an elaborator, and an elaborator is an implementation of the surface language — the thing §64.6 forbids this book from having. This is the first time the escape hatch of §64.6 has a visible cost: the class exists, the fixtures are described, and no run can exist.

> **Open question (Q36).** Does the elaboration obligation need its own class, or is it a property of whatever implements the language? *Closed at v40.0: it needs its own class — T12 — precisely because a compiler that passes T1–T11 could still translate a program into a kernel term with the wrong type, and no class in the gate would notice.*
>
> **Open question (Q37).** Who may check T12, given that checking it requires an implementation and this document may not have one? **Open.** The decade's proposal is that T12 is the one class a *third party's* compiler may execute on the document's behalf, with the fixtures published and the results published; nobody has yet proposed who adjudicates a disagreement about a translation.

## 78.3 Edition 41.0 — what the seam does to the ledger

The temptation at this point is to promote S1. The kernel does establish, for a fragment, the two theorems that type soundness is usually taken to mean, and T11 does execute. Edition 41.0 refuses the promotion in the terms of law PR5, and the refusal is worth reading as a worked example of how the ladder is meant to be climbed.

| Claim | Kernel evidence | Why S1 is not promoted |
| :--- | :--- | :--- |
| progress, preservation for BS-Core | proved on paper; exhausted on 9,218 well-typed terms | S1 is about *BetterScript*, and BS-Core is eleven term forms |
| elaboration type agreement | stated per construct | unproved, and unchecked by any class (T12 unexecuted) |
| the excluded list | Q.4, named | the excluded list contains the features S1 exists for |

So S1 moves from **E1 to E3 at kernel scope**, and the profile prints the scope inside the verdict: `S1 (kernel) E3; S1 (source) E1`. A guarantee that is half-checked must be printed as half-checked, because a reader who sees `S1 E3` and stops reading has been misled by a table.

The general rule this produced, written into Q.5: **a rung may be claimed for a scope, never for a guarantee.** Scopes are `kernel`, `source`, `artefact`. The profile's matrix gains a third dimension, and the two additional dimensions — class and scope — are why the arithmetic of §73.1 still computes zero covered: C1–C4 are evaluated per scope, and no scope has all four conditions met.

## 78.4 What three editions of seam-work bought

| Edition | Added | Refused | Ledger |
| :--- | :--- | :--- | :--- |
| 39.0 | the elaboration obligation, in three parts, per construct | "connects to the kernel by intent" | Q35 closed: linearity refused from the kernel's scope (R22) |
| 40.0 | T12, specified and unexecuted; Q36, Q37 | executing T12 without an elaborator | classes 12; executed 8 |
| 41.0 | the scope dimension on the ladder; the half-checked print rule | promoting S1 on kernel evidence (PRP5) | S1 at E3 **kernel scope only** |

> **Refusal (R22).** The kernel does not include linearity, and this is a refusal rather than a deferral. A linear kernel is a different calculus — contexts split, the substitution lemma changes, and the fragment stops being small enough to audit in an afternoon. Adding linearity to BS-Core would have purchased a theorem about a fragment nobody writes and cost the only property the kernel has: that its proofs can be read in full.

The concession that follows is uncomfortable and is stated in the same breath: **the feature BetterScript is most famous for is the feature with no kernel evidence at all.** Ownership soundness sits at E3 on fixtures (T3), and at E0 in the kernel — and a reader who wants a proof of ownership soundness is told, here, that this book does not contain one and does not know how to write one that fits in a decade.
