# Chapter 71. Editions twenty-three to twenty-five: the fixtures become law

Three editions, one idea: the corpus stops being tooling and becomes text. Everything the first conformance run did was, strictly speaking, unauthorised — the kit executed analyses that the document described but did not define, and when a check disagreed with the book there was no clause saying which one was wrong (F1 and F2 were resolved by judgement, not by rule). Editions 23–25 remove the judgement.

## 71.1 Edition 23.0 — the fixture format

**Normative text.** A *fixture* is a member of the specification corpus. It is a record with seven fields, written in the document's own notation, and it is normative in the same sense as a production:

| Field | Content | Why it is required |
| :--- | :--- | :--- |
| `id` | stable, never reused: `T3/own-004` | a witness must be citable a decade later |
| `class` | the deciding class, T1–T10 | a fixture that decides nothing is prose |
| `input` | the smallest input that exercises the rule | minimality is what makes adjudication possible (§71.3) |
| `expect` | `accept` / `reject` / `values` | both boundary sides must be populated |
| `rule` | the clause the fixture is testing | a fixture without a clause is a bug report |
| `witness` | what a *failing* implementation produces | the format of a counter-example, per O.4 |
| `origin` | `document`, `disagreement`, or `incident` | where the fixture came from is part of its standing |

The `origin` field is the decade's small innovation, and it is what makes the corpus grow from conflict rather than from imagination. A fixture that came from a recorded disagreement between two implementations has more standing than one written by the author of a check, because it exists only because something went wrong. Fixtures of origin `incident` are the harness's own bugs, frozen as regression tests — H1's four false failures and H2's unthreaded control label are fixtures now, and they will fail again if the mistake is made again.

**Cost.** A fixture is longer than the prose it replaces, and there are a hundred and eighteen of them at v25.0. The appendix that holds them (P.3) is the least readable twenty pages in this book, and it is the only part of the book that a machine can execute.

**What it forbids.** A class with no fixtures may no longer be described as "specified" without also being described as unexecuted. Appendix O.5's profile discipline (P-120) was already written that way for the profile; v23.0 extends it to the class table, so the count of executed classes is printed next to the count of specified ones in every profile.

## 71.2 Edition 24.0 — the witness, and the disagreement record

A witness format existed in outline (O.4). Edition 24.0 makes it precise enough to be produced mechanically, and then adds the thing the second decade lacked: a record of what happens when two implementations disagree.

**Normative text.** A witness is a minimal input, the expected verdict, the observed verdict, and the shortest prefix or smallest reduction at which the failure appears — `two_entries` prefix 4, in the first run's example. A *disagreement record* (D-record) is a witness with two observed verdicts instead of one:

| Field | Meaning |
| :--- | :--- |
| `witness` | as above, minimal and reproducible |
| `verdict_a`, `verdict_b` | the two implementations' outcomes |
| `attribution` | `document` / `check_a` / `check_b` / `undetermined` |
| `disposition` | `amended` (with the clause) / `fixture` (admitted as-is) / `withdrawn` |
| `challenger` | who recorded it, and which implementation they were working from |

The important field is `disposition: fixture`. **A disagreement is admitted to the corpus whether or not it is resolved**, because the corpus's job is to remember what the document could not decide. This inverts the usual practice, where a flaky or contested test is deleted; here it is promoted, and both verdicts are recorded. A class whose corpus contains unresolved D-records cannot reach E4, which is the only penalty, and it is a penalty paid in public.

## 71.3 The adjudication protocol

Adjudication was, in the first run, a judgement call by the only author available. v24.0 makes it three steps and one rule.

1. **Reproduce.** A disagreement that cannot be reproduced from its witness is not a disagreement; it is a flake, and it is recorded as an incident (E3), not a D-record.
2. **Minimise.** The witness is reduced until removing any element makes the failure disappear. Minimality is what makes step 3 possible, and it is also what makes the record citable.
3. **Attribute.** Exactly one attribution is permitted, from the four in the table above — and `undetermined` is a legitimate outcome that must be given a deadline, not a resting place.

The rule that governs attribution is I4, already on the books: **the document is presumed at fault** unless the check is demonstrably wrong. The first run is the precedent. T1's leading-token law failed against six productions; the productions were right and the law was false. T7's two implementations disagreed on twelve of twelve fixtures; both were faithful to a document that had never said how a canonical form is spelled. In neither case was an implementation at fault, because there were no implementations — there was a document that had not finished.

> **Note on symmetry.** The protocol is written so that it can accuse the author of the corpus. A fixture whose `rule` field cites a clause that does not say what the fixture tests is itself a defect, and v24.0 requires it to be withdrawn rather than quietly retargeted. Two of the first run's eight "unresolved" T1 alternatives were retired this way.

## 71.4 Edition 25.0 — the negative corpus, and what it costs to be executable

Edition 25.0 does the work §68.4 only outlined: the eighteen defect classes of §3.16 become eighteen fixture families, one per class, each with an accepting fixture and a rejecting one. The corpus at v25.0 is **118 fixtures across ten classes**, the majority of them negative — the eighteen defect classes of §3.16 supply most of the rejecting side.

| Class | Fixtures | Families | Status at v25.0 |
| :--- | ---: | ---: | :--- |
| T1 leading tokens | 14 | 3 | executed |
| T2 prefix/boundary | 37 | 4 | executed |
| T3 ownership | 13 | 5 | executed |
| T4 effects/delegation | 11 | 3 | executed |
| T5 information flow | 9 | 3 | executed |
| T6 reactivity | 8 | 2 | executed |
| T7 canonical/protocol | 12 | 3 | executed |
| T8 evidence/artefact | 6 | 2 | specified, unexecuted |
| T9 placement/integrity | 6 | 2 | specified, unexecuted |
| T10 type soundness | 2 | 1 | specified, unexecuted |
| **Total** | **118** | **28** | **7 of 10 executed** |

The pattern in that table is the honest shape of the decade: the classes that could be executed cheaply were executed first, and they are the ones whose rules are small enough to model — ownership as a state machine, effects as an algebra, labels as a lattice, reactivity as an ordering. T8, T9 and T10 need artefacts: a signed package, a partition, a type derivation. They are not harder to *think about*; they are harder to *build a fixture for*, and the decade ends with them specified and unexecuted rather than executed badly.

> **Refusal (R18).** A source file may not declare which fixtures it satisfies. Coverage annotations in the artefact under test are refused: the moment a program can assert its own conformance, the assertion becomes the thing that is tested, and E4 becomes worthless.
>
> **Open question (Q29).** Who maintains a normative fixture corpus, and what happens when the person who wrote a fixture is also the person whose implementation it accuses? *Closed at v27.0: the corpus is versioned with the document, its hashes are printed in every profile (§73.2), and the author-conflict case is handed to the disclosure protocol of §72.2 — which is to say, to the second author.*
