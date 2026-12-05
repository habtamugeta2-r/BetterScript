# Chapter 79. Edition forty-two: the audit, and the refusal to call it proof

The third audit in this book, and the first with a result that is not a count.

## 79.1 What the decade added

| Artefact | v32.0 | v42.0 | Kind |
| :--- | ---: | ---: | :--- |
| Productions, types, statements, annotations | — | **0 added** | the moratorium held for a second decade |
| Diagnostics | 41 | **41** | no new family |
| Invariants | 15 | **15** | none weakened |
| Guarantees | 16 | **16** | one of them now has a scope |
| Refusals | 20 | **22** | R21 "exhausted"≠"proved"; R22 linearity out of the kernel |
| Open questions | 33, 4 open | **38, 6 open** | 5 asked, 3 closed, **2 opened** |
| Test classes | 10 | **12** | T11 executed; T12 specified, unexecuted |
| Classes executed | 7 | **8** | T11 in, T8, T9, T10 and T12 not |
| Fixtures | 119 | **125** | +6 kernel, one of them an incident |
| Kernel theorems | 0 | **2** | progress, preservation — for BS-Core |
| Guarantees at E4 | 0 | **0** | still one author |

The gate got longer: twelve classes where there were ten, and a third dimension on the ladder. A decade whose most conspicuous achievement is *more things that must be true* is a decade that understands what a gate is.

## 79.2 The numbers the decade is judged by

```
profile v42-kernel
document 42.0 · corpus sha256:… · 125 fixtures · 12 classes specified · 8 executed
kernel: 298,930 terms enumerated · 9,218 well typed · 0 stuck · 0 preservation failures
guarantees: E4 0 · E3 8 (S1 at kernel scope only) · E2 5 · E1 3 · covered 0
refusals 22 · open questions 38 (6 open) · invariants 15 · diagnostics 41
```

Read the second line as a *bound*, not a proof: every closed term up to size six either is a value, steps while keeping its type, or does not type-check. That is a stronger statement than any corpus in Part XIV, and it is weaker than Theorem 77.2, and the profile prints both facts because a reader is owed the difference.

## 79.3 The refusal that names the decade (R21)

> **Refusal (R21).** This book will not describe any of its own results as "machine-checked", "verified", "proved by computer", or "formally verified". The kernel's two theorems are proved on paper and refuted-by-search on a bound. A search is not a proof assistant, an enumeration is not a kernel of a proof checker, and the vocabulary that blurs them is the vocabulary by which verification claims become unfalsifiable.

The refusal is deliberately awkward, because the honest sentence — *"the fragment is proved on paper and exhaustively tested on 9,218 terms"* — is longer than the dishonest one and less quotable. Every decaying verification claim in software begins as the shorter sentence.

## 79.4 The idea tabled at v42.0

Each decade in this book has ended by tabling its best idea. Part XIII tabled `@witness`; Part XIV tabled the `evidence` manifest field. Part XV's is the sharpest, and the one a reader will most want:

> **Tabled and refused.** A kernel-scope guarantee that a surface feature is *elaborated into a proven fragment*, printed as a badge on the feature's reference page — "this construct elaborates into BS-Core; its type agreement is unproved but its target is sound". It would let the book say something true and useful about a hundred constructs at once: the thing you are writing compiles to a calculus that does not get stuck.

It fails on the seam, and the failure is instructive. The badge attaches to the *elaboration*, and elaboration is exactly the unverified part (§78.1). A badge that says "the target is sound" while the translation is unchecked tells a reader that their program is safe when the only established fact is that *some other program* is safe. It is the `evidence` field's mistake in a more flattering costume: the artefact, or its documentation, vouching for a chain whose weakest link is the one being skipped.

What survives is what always survives in this book: a *hash and an address*, not a claim. A feature page may link to Q.4's fragment table and to the kernel theorems, and the reader follows the chain and finds the seam marked. The chain is worth publishing precisely because it is broken in a visible place.

## 79.5 Why this is the last edition in this book, for the third time

§69.7 said it first, Part XIV said it again, and both were right in the way that a horizon is right: each decade discovers that the remaining work is of a different kind, and does the part of it a document can do.

After thirty-two editions the remaining work was a conformance report by another author. After forty-two it is **three things, none of which this book can produce**:

1. **An elaborator**, so T12 can execute and the seam can be measured rather than described.
2. **A second author**, so any scope can reach E4 — the condition that has been unmet since v20.0 and is now unmet for twelve classes instead of ten.
3. **A decision about Q38** — whether a kernel result is transferable to a surface language *at all*, or whether the honest position is that kernel proofs are about kernels and the surface is trusted on fixtures forever. **Open**, and the decade's parting gift is to name the question rather than answer it.

A book that ends with a longer gate, a smaller claim, and three named dependencies has done the only thing a specification can do at the end: it has made its own incompleteness legible, and handed over a target that someone with an implementation can aim at.
