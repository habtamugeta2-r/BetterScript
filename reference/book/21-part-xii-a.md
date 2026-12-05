# Part XII — Editions four through twelve: the decade leap

*In document version 12.0 this part is specification, not proposal.* Everything before it — Parts I–X — documents BetterScript as editions 1 and 2 define it. Part XI closes the twelve open questions those editions left standing and is accepted for edition 3. This part is nine further releases: the fourth through the twelfth, written as one continuous argument because that is the only honest way to write them.

A note on what a version number is doing here, because the temptation to treat it as decoration is strong. The document was at **2.0**. It is now at **12.0**, which means ten editions have been decided: one that already existed as a proposal (edition 3, Part XI) and nine that are specified here for the first time. The number is not a marketing figure and not a schedule. It is a count of **decisions that changed what an implementation must do**, and every one of the ten has a row in the release ledger in §60.3, a construct list, a guarantee it adds or narrows, a migration it requires, a cost it imposes, and — for the ones that produced a *no* — a refusal with its reason.

**Where the normative text lives.** As with Part XI, the argument is here and the specification is in the appendices:

| What | Where |
| :--- | :--- |
| the ten releases as a register | Appendix N.1 |
| the delta from edition 3, release by release | Appendix G.5 |
| productions added in editions 4–12 | Appendix A.11 |
| annotations added in editions 4–12 | Appendix C.2 |
| diagnostics added in editions 4–12 | Appendix F.7 |
| the construct map for editions 4–12 | Appendix J.3 and J.6 |
| the guarantee ledger, final state S1–S16 | §63.4 |
| the refusal register, final state R1–R11 | §64.4 |

**What this part is not.** It is not evidence that a compiler exists. BetterScript remains a design: there is no implementation of editions 3 through 12, and the cost tables in Chapter 64 are **budgets the toolchain must meet**, labelled as targets, never as measurements. A specification that quotes timings it has not measured has already begun the failure this book spends fifty chapters describing.

---

# Chapter 60. Ten editions as one change: the compounding rule

## 60.1 Why a decade, and why all at once

There are two ways to improve a language. The first is to ship a change every few months, each small enough to review in isolation, and let the accumulated interactions be discovered by users. The second is to decide a decade of changes at once — on paper, before any of it is implemented — and then implement the result. Neither is obviously correct. The first produces languages that are popular and incoherent; the second produces specifications that are coherent and, sometimes, unimplemented.

This book has already argued (Chapter 54, §54.3) that a language at the *specification* stage should batch: the compatibility classes, the migration tool and the guarantee ledger are all cheaper to design once than twelve times. Batching twelve decisions into edition 3 was the first application of that argument. Batching nine more into editions 4–12 is the same argument at a larger scale, and it brings a property that small releases cannot have: **the interactions are decided rather than inherited.**

That property is the whole reason for the leap, and it is worth stating precisely. A feature added alone is checked against the language as it is. A feature added *tenth* is checked against nine features that were designed knowing it might arrive. The second is where a language acquires either a kernel or a pile. The nine releases in this part were, in the writing, revised repeatedly against each other — the `Size` index in edition 5 exists because sized budgets in edition 10 need it; the canonical form in edition 6 exists because contract fingerprints from Part XI are unstable without it; the delegation limits in edition 8 exist because the tier matrix in edition 11 cannot classify a claim whose root is unknown. None of those dependencies was visible at the start, and all of them would have arrived as a breaking change if the releases had shipped one at a time.

## 60.2 The five compounding laws

Compounding is not automatic. It happens only if each release obeys rules that keep the earlier ones valid. Five laws govern this part, and they are stated as laws rather than guidelines because a guideline that survives nine releases by being ignored is not a rule.

| Law | Statement | What it prevents |
| :--- | :--- | :--- |
| **L1 — Invariants are append-only** | Invariants 1–14 are never weakened. A release may *clarify* what an invariant means in a case it did not previously cover; it may not except itself from one. New invariants may be added, numbered 15+. | the slow erosion that turns fourteen commitments into fourteen aspirations |
| **L2 — Closure or refusal** | Every release either closes an open question with normative text, or refuses it with a written reason. "Deferred" is permitted only with a stated condition that would reopen it. | the open-question list quietly disappearing (Chapter 53, §53.3) |
| **L3 — One ladder, not ten** | All ten editions share one migration tool and one compatibility ladder. A team migrates from 2 to 12 in one operation, and the tool is total: every affected program either compiles or produces a diagnostic naming a decision. | migration fatigue, which is the actual reason languages die |
| **L4 — The ledger grows more slowly than the surface** | Each release may add at most two guarantees and must add at least one refusal or narrowing. A release that only adds surface is not a release; it is accumulation. | feature growth with no corresponding growth in checkability |
| **L5 — The last release adds nothing** | The final release in a leap is a reconciliation: no new surface, no new guarantee, the ledger re-derived from the whole. | a leap that ends wherever attention ran out |

L4 is the law that makes "exponential" a meaningful word here, and §60.4 returns to it. L5 is the law that makes this part finishable. It is also, in the years this book was written, the rarest thing in language design: a version number whose content is *no new features*.

## 60.3 The release ledger

Ten releases. Each row is a decision with the same six fields Chapter 54 requires of a proposal, compressed into one line per field; Chapter 64 collects the cost notes and §64.3 records the invariant log.

| # | Theme | Class | Adds | Removes or narrows | Guarantees | Closes / opens |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **v3.0** | Close the twelve | A + M | 4 constructs, 6 annotations | 2 defaults (boundary `str`, `str` ordering) | S5′, S6′, S7′, S8′, S9′, +S11, +S12 | closes Q1–Q6, Q9–Q12; opens Q13–Q18 |
| **v4.0** | The surface becomes a law | A | law L1 (lexical orthogonality), enforced by a leading-token table | attribute-order freedom in one corner: see §61.1 | — | closes corpus proposal 1; opens none |
| **v5.0** | Size enters the type | A + M | `Size` index at boundaries; `cost: O(n)`; `@budget(size)` | implicit-size decoders (R5) | — | closes Q16; opens Q21 |
| **v6.0** | Canonicalisation is normative | M | `canon_version`; canonical-form specification; `bs fingerprint --explain` | "fingerprints are stable" as an assumption (R6) | **+S13 canonical identity** | closes Q15; opens Q19 |
| **v7.0** | Identity has a history | M | `Pinned<Principal>` in contracts; `@checkpoint_floor`; truncation rules | trust-on-first-use for stored principals | — | closes Q18; opens Q20 |
| **v8.0** | Authority can be delegated | A + M | `DescriptorAuthority`; bounded delegation chains; revocation points; quorum; expiry | self-declared authority (R7) | **+S14 delegation reach** | closes Q13; opens Q22 |
| **v9.0** | The edge is told the truth | A | `declassify at tier`; `Saw(at:)` records; directional declassification | silent sandbox-side declassification (R8) | strengthens S5′ | closes Q14 |
| **v10.0** | Offline is a policy | A + M | `staleness:` per product; `pinned_until`; manifest staleness budget | "assume fresh" defaults (R9) | **+S15 staleness bound** | closes Q17; opens Q23 |
| **v11.0** | Evidence is the artifact | A + M | the stage × locus × trust matrix; `package` as the shipped unit; `evidence:` ledger | artifacts that ship with no evidence class (R10) | **+S16 evidence completeness** | part-closes Q22; opens Q24 |
| **v12.0** | Reconciliation | N | nothing | further surface within this book (R11) | ledger re-derived; no additions | authorises no new question; sets the exit condition |

The classes are Chapter 54's: **A** additive (existing source compiles unchanged), **M** migration (source or stored data changes, with a tool), **N** none. Note the shape of the column: two migration releases at the start (v3.0, and the stored-data consequence of v3.0's boundary change), then a run of additive releases, then three migrations in the middle where the hard decisions are, then additive again, then nothing. That shape is not a plan anybody would choose in advance. It is what the decisions turned out to be, which is the difference between a design and a wish.

## 60.4 What "exponential" means here, and the word's limit

The instruction behind this part was to advance the language by ten editions rather than one. The interesting question is what could possibly *compound* at that rate, because the surface cannot: nine editions adding four constructs each would be thirty-six constructs, and Chapter 54's first paragraph explains why a language with thirty-six new constructs is not thirty-six times better.

What compounds is **checkability**. A release that turns an assumption into a check does not add a thing the programmer writes; it adds a thing the compiler can refuse. Those compose multiplicatively, because each new check runs against every program that already exists, including the programs of the releases after it. The count that matters at v12.0 is not the number of constructs — it is five more than at v3.0 — but the number of ways a program can now be *caught being wrong* before it is run:

| Ledger | v2.0 (editions 1–2) | v3.0 (Part XI) | v12.0 (this part) |
| :--- | :--- | :--- | :--- |
| Guarantees stated | 10 | 12 | **16** |
| Guarantees narrowed honestly | 0 | 1 (S6′ → fragment) | 2 (S6′, S8′′ at the package) |
| Refusals on record | 0 | 4 (R1–R4) | **11** (R1–R11) |
| Open questions maintained | 12 | 18 | **24** (Q19–Q24 open; Q1–Q18 closed) |
| Constructs added by the ledger | — | 4 | 9 |
| Annotations added by the ledger | — | 6 | 13 |

Sixteen guarantees, eleven refusals, twenty-four maintained questions and nine constructs. The ratio is the argument: the checks grew faster than the surface, which is what L4 requires and what a decade of ordinary language work almost never produces — the usual decade produces forty constructs and the same ten guarantees, three of which have quietly become false.

The word in the instruction was *exponential*, and honesty requires a limit on it. Nothing here doubles. The growth is **superlinear in evidence and linear in surface**, and that is the strongest claim the record supports. A book that promised exponential *capability* would be doing the thing §53.2 forbids: claiming more than the mechanism delivers.

## 60.5 Why the last release adds nothing

Every leap needs an end, and the natural end is not the fortieth feature — it is the point where the previous thirty-nine can be checked against each other. Edition 12 is therefore **`N` class: no new surface, no new guarantee**. Its content is a reconciliation: the sixteen guarantees re-derived from the mechanisms that enforce them, the eleven refusals re-tested against the features they refuse, the cost budget re-stated as one table, the migration ladder re-walked from edition 2 in a single pass, and the open-question list re-numbered so that a reader can see what closure bought and what it cost.

R11 — the refusal that is edition 12's only normative act — says that *within this book* the surface does not grow further. It is not a claim that the language is finished. It is the claim that a document which keeps adding cannot also keep auditing, and that the audit is what a twelfth edition is for. The exit condition, in the spirit of L2, is written down as the second half of Q24 (§64.5): what evidence would justify reopening the surface, and who is entitled to accept it.

That is an unusual thing to put at the top of a version. It is the only ending this book can defend.
