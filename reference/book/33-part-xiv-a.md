# Part XIV — Editions twenty-three to thirty-two: the decade of evidence

*Specification work; no implementation. Part XIII ended by tabling its own best idea and refusing it, which is what a moratorium does to a design that wants to keep designing. This part does something rarer: a decade in which the language does not change at all.*

The second decade produced a gate and ten test classes, and then — in Appendix O.7 — the first conformance run, which reported three classes executed, two specification defects, two harness defects, and a profile of **zero guarantees covered, two partial, fourteen uncovered**. That report is the most useful thing in this book, and it is also an indictment: a language that specifies ten ways to be tested and executes three of them has not been tested, it has been *described as testable*.

The arithmetic is unforgiving. The moratorium of §64.4 forbids further surface until the gate passes, and the gate is a conjunction: two independent implementations, ten classes, no disagreements. There is one implementation of nothing, one author, and one corpus. A decade that adds features cannot start, because the moratorium will not lift; a decade that does nothing is an admission that the language is finished and unverified. The third decade resolves this the only way it can: **it changes what is normative.** Not the language — the *evidence about the language*.

# Chapter 70. The arithmetic of the gate

## 70.1 What an evidence decade may and may not do

The decade is bounded before it begins, because an unbounded evidence decade is just documentation with better marketing.

| May | May not |
| :--- | :--- |
| Define normative formats for fixtures and witnesses | Add a production, type, statement form, annotation or diagnostic family |
| Make the existing corpus part of the specification | Reinterpret a guarantee so it becomes easier to satisfy |
| Specify who may count as a second author, and how | Declare the gate passed on one author's work |
| Fix the arithmetic by which a profile is computed | Introduce a coverage target, score, or percentage that a vendor can optimise |
| Record disagreement as a first-class result | Treat a passing run as evidence of soundness |

Two boundaries are worth stating as rules rather than as taste. The first is **no self-certification**: any clause that lets the artefact under test declare its own status is refused on sight, which is why the decade's own best idea (a manifest field carrying the gate profile, §74.3) ends up tabled and refused. The second is **no denominator-free claim**: every status this decade defines is a fraction of something named, because "verified" without a denominator is a word, not a claim.

## 70.2 The five laws of an evidence decade

Editions four through twelve compounded under five laws of change (§60.3). The evidence decade compounds under five laws of *measurement*, and they are written to be violated visibly.

**EV1 — Fixtures before implementations.** A test class is normative only when its fixtures are written down in the document, with inputs, expected verdicts and witness obligations. A class that exists only as prose is a *specified but unexecuted* class, and the profile must print it as such (P-120).

**EV2 — The model is named.** Every check states what it is a model of, and what it is not. A model of the rules the document states is evidence about the document. It is not evidence about a compiler, and a report that blurs the two is worse than no report, because it looks like coverage.

**EV3 — An incident is part of the apparatus.** A harness defect is recorded, named and kept, exactly as a specification defect is. The first conformance run produced two of each (F1, F2 in the document; H1, H2 in the harness), and in both harness cases the first report blamed the thing under test. A suite that does not carry its own incidents is not evidence of anything.

**EV4 — Coverage is a number with a denominator.** A guarantee is covered when the classes that decide it have fixtures, witnesses on both sides of every boundary, and two independent authors in agreement. Anything less is partial, and partial is spelled out in words rather than rounded up.

**EV5 — No class may pass by weakening itself.** A check that cannot fail is removed rather than kept. This is why every executed class in the kit carries a deliberately wrong model — an optimistic decoder, a depth-by-addition delegation, a push scheduler, a checker that ignores the control context, a checker that permits use-after-free — and requires the check to catch it with a witness.

| Law | Forbids | Costs |
| :--- | :--- | :--- |
| E1 | classes that are prose only | the writing of fixtures by someone who is not writing the implementation |
| E2 | "validated" as a description of a model | every report becomes longer and less quotable |
| E3 | quietly patching the harness | the apparatus carries its own embarrassing history in public |
| E4 | coverage percentages, badges, scores | a decade in which the headline number stays at zero |
| E5 | tests kept for reassurance | each class needs a second, wrong implementation, written on purpose |

## 70.3 The evidence ladder

Before the decade can report anything, it needs a scale that distinguishes *specified* from *checked* from *independently checked*. Five rungs, and a guarantee may sit on exactly one.

| Rung | Name | What it means | Who can claim it |
| :--- | :--- | :--- | :--- |
| **E0** | unspecified | the guarantee is named and nothing more | nobody |
| **E1** | specified | normative text states what the guarantee is, and what it is not | the document |
| **E2** | witness-specified | a witness format exists: the guarantee says what a counter-example looks like and what a pass looks like | the document |
| **E3** | checked against fixtures | fixtures exist for every deciding class, both boundary sides are exercised, one author's checks pass | one author, and the profile must say so |
| **E4** | independently checked | the above, with a second author working from the document alone under a disclosed clean-room window | the gate |

The ladder is the decade's central invention and its central disappointment. It makes progress legible — at v22.0 the ledger sat at E1/E2, at v31.0 seven guarantees reach E3 — and it makes the gate impossible to declare early, because E4 requires something no amount of writing can produce: another person.

> ***Open question (Q28).*** Does the ladder belong in the language document at all, or in a conformance annex that the document merely cites? A language that defines its own measure of verification invites the measure to become the specification's purpose. *Deferred in v23.0, closed in v30.0 by making the ladder normative but the profiles external: the document defines the rungs; only a run may claim one.*

## 70.4 What the decade refuses to claim

The decade's first act is a refusal, because the alternative is a decade spent implying something false.

> **Refusal (stated at v23.0, and unchanged through v32.0).** This decade does not claim that BetterScript is verified, sound, or conformant. It claims that the *evidence procedure* is now specified precisely enough to be executed by someone other than its author, and that executing it produces a number. At the close of the decade that number is: **7 of 10 classes executed, 7 of 16 guarantees at E3, 0 at E4, 0 covered.**

The rest of this part is the machinery that produces that sentence, and the argument for why a sentence like it is worth a decade.
