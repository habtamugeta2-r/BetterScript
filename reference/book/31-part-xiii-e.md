# Chapter 69. Editions twenty-one and twenty-two: the second opinion, and the gate exercised

Two releases remain, and they are the only two in the book that are about *how anyone would ever know whether any of this is true*. The first specifies the second opinion the suite demands. The second applies the gate to the decade's own best idea and refuses it.

## 69.1 Edition 21 — the oracle, specified, with its authority limited

T10 compares a reference interpreter with an optimizing compiler. That raises a question the previous edition left implicit: **which of the two is right?** If the interpreter is the oracle, then the interpreter defines the language, which is how a specification quietly becomes an implementation's changelog.

**Decision.** The reference interpreter is specified as an **oracle of observable outcomes only**, and it is subordinate to the specification in a way that is written down:

```text
oracle decides:      values produced, refusals raised, error codes, offsets,
                     convergence outcomes, evidence classes
oracle does not:     performance, diagnostic wording, artifact bytes,
                     canonical-form rendering (that is K1–K6's job)
specification wins:  whenever the oracle and the appendices disagree
```

**The clean-room clause.** For R11's exit condition, "two independent implementations" is now defined rather than gestured at. An implementation counts as independent when it satisfies four conditions:

| # | Condition | Why it is in the definition |
| :--- | :--- | :--- |
| I1 | shares no code with the oracle or with another implementation | otherwise a shared bug passes both |
| I2 | written from the appendices A–O, not from this book's prose | the appendices are the normative text; the prose is the argument |
| I3 | agrees with the oracle on every T1–T10 outcome | agreement is the test, not the goal |
| I4 | on disagreement, the **specification** is amended — never the two implementations to match each other | the bug is in the document until the document says otherwise |

I2 is the condition that makes the whole exercise worth anything: an implementation written from the book's prose is an implementation of the book, not of the specification, and the two have already been shown to differ (Chapter 61's canonical rules exist because the prose had six implicit degrees of freedom). I4 is the condition that keeps the regress from becoming a negotiation.

**What this release does not do.** It does not produce an implementation. It defines what would count as one, which is the most a document can do — and, as §69.6 notes, it is also why the moratorium's exit condition remains **unmet**: the condition is now checkable, and it still fails.

## 69.2 Edition 22 — the gate exercised on the decade's own proposal

A gate that has never been tested is a gate whose clauses are aspirations. So the last release does the thing a mature process does: it submits its own best idea and publishes the verdict.

**The proposal (P13, tabled).** Add a `witness` annotation and clause so a function can *demand evidence at the call site*:

```bs
# NOT ADOPTED — tabled under G1a
@witness(proof: Refinement)
fn settle(amount: Quantity(USD)) -> Result<Settlement, LedgerError>:
```

The argument for it was strong, and it came from the decade's own work: the conformance suite's central rule is that a failing test must produce a witness, and it is a short step from "tests produce witnesses" to "programs demand them". A `@witness` clause would let a caller state *why* it believes a refinement holds, and the compiler could check the stated reason instead of re-deriving it.

**The verdict: refused (R17).** For three reasons, in the order the gate asks for them.

1. **It is an annotation and a construct**, so G1a refuses it outright — and no reading of G1b rescues it, because a `@witness` clause changes what a *program* means (it changes which programs compile) rather than what a *deployment* declares.
2. **It would add a guarantee** (an S17: "evidence is stated at every call site that requires it"), and G1e forbids adding one. The claim it would make is real; the ledger does not get to grow to accommodate a good idea.
3. **The need it addresses is already met, one layer lower.** The reason witnesses matter is that failures must be diagnosable. That is a property of the *test suite* (T1–T10's witness requirement, §68.1) and of the *diagnostic* (every code in Appendix F names a code, a span and a value). Moving the witness into the language would duplicate a property the toolchain already has, which is the D2 failure — "every duplicated description drifts" — arriving in a new place.

R17 is the decade's most useful output, because it is the release where the process was tested by its own best idea and held. A moratorium that survives only weak proposals has not been tested at all.

## 69.3 What the second decade actually changed

| Category | v12.0 | v22.0 | Movement |
| :--- | :--- | :--- | :--- |
| constructs | 9 added across a decade | 9 | **none** |
| annotations | 10 | 10 | **none** |
| guarantees | 16 | 16 | **none — two qualified** |
| diagnostic families | 0 new | 0 new | none |
| diagnostic codes | 25 | 41 | +16, all inside P/T/C/X/K |
| refusals | 11 (R1–R11) | 17 (R1–R17) | **+6** |
| policy keys | 4 | 11 | +7, each marked `policy:` |
| open questions | 24 (6 open) | 27 (3 open) | 6 closed, 3 opened |
| normative test classes | 0 | 10 | **+10** |
| conformance profiles | none | `v12`, `v20`, `v20-partial` | +3 |

The rows that matter are the first three and the last one. A decade in which the surface does not move and the tests go from zero to ten is a decade in which the ratio §60.4 called the whole argument — checkability growing faster than surface — went from about 1.8:1 to *infinite*:1 in the only direction that is honest, because the surface grew by zero.

## 69.4 The refusals of the second decade

| # | Refused | Why | Release |
| :--- | :--- | :--- | :--- |
| R12 | semantic canonicalisation (equivalence-up-to-behaviour) | a fingerprint that depends on a solver's timeout is not an identity | v14.0 |
| R13 | retention of checkpoint proofs by a verifier | a verifier cannot be made responsible for proofs it did not write | v15.0 |
| R14 | any lenient or partial decode | a partially-materialised value of a refined type was never validated (S2) | v16.0 |
| R15 | freshness inferred from observed traffic | polling is not evidence that a revocation list was read | v17.0 |
| R16 | `degrade` for the identity staleness class | the option permitted serving data past its evidence bound (S15) | v18.0 |
| R17 | a `@witness` annotation and clause (P13) | it is an annotation, it adds a guarantee, and the property already exists in the suite | v22.0 |

R16 is the only one that *removes* something users had, and it is the one worth defending: an option that lets an operator keep serving data whose signer has not been verifiable since Tuesday is not flexibility, it is the means by which S15 was quietly false for anyone who chose it.

## 69.5 The ledger, with a column that decides it

The final state of S1–S16 at v22.0. **Status** is `unchanged`, `qualified` (the claim holds within a stated restriction), or `narrowed`. **Decided by** is the test class that would fail if the claim were false — the column that turns the ledger from a list of promises into a list of testable ones.

| # | Guarantee | Status at v22.0 | Decided by |
| :--- | :--- | :--- | :--- |
| S1 | type soundness | unchanged | T2 (with T10) |
| S2 | boundary soundness | unchanged, now including atomic decode (R14) | T2 |
| S3 | ownership soundness | unchanged | T3 |
| S4 | effect soundness | unchanged | T4 |
| S5′ | information-flow soundness (confidentiality + integrity) | unchanged | T5 |
| S6′ | protocol safety within the declared fragment | unchanged | T7 |
| S7′ | placement soundness | unchanged | T9 |
| S8′′ | package integrity (sequence, floor, fingerprint, ledger) | unchanged | T9 |
| S9′ | reactive consistency across tiers | unchanged | T6 |
| S10 | merge convergence | unchanged | T7 |
| S11 | cost soundness | unchanged | T2 |
| S12 | verification attribution | unchanged | T9 |
| S13 | canonical identity | **qualified**: holds absolutely; the false-incompatible *rate* is budgeted, and the budget is inapplicable below twenty contract pairs | T7 |
| S14 | delegation reach | unchanged, and now has a computable worst case (`revocation bound + offline_max`) | T4 |
| S15 | staleness bound | unchanged, and now stronger: the identity class cannot degrade (R16) | T9 |
| S16 | evidence completeness | **qualified**: compositions join downward except across a re-verified boundary, where the boundary's own class applies | T9 |

Sixteen claims, two qualifications, two strengthenings, zero additions. The qualifications are the price of the second decade being honest rather than productive: S13 always had a false-incompatible rate and the ledger simply did not say so; S16 always joined conservatively and the ledger presented the join as the only possibility.

## 69.6 What is open, and what closing bought

| # | Question | Status |
| :--- | :--- | :--- |
| Q19 | semantic canonicalisation, or a tolerable rate? | **closed** — refused (R12), rate budgeted and measured |
| Q20 | who retains checkpoint proofs, and who is liable? | **closed** — the writer, recorded in the package; liability stated, not enforced |
| Q21 | a partially consumed stream | **closed** — the decode is atomic; prefixes are tested |
| Q22 | revocation reach in a partition | **closed** — bounded by expiry, computed at activation |
| Q23 | expired pin: refuse or degrade, and who decides? | **closed** — refuse/`read_only` only; the author decides, the subject is owed the reason |
| Q24 | (a) re-verification of compositions; (b) the moratorium's exit | **closed** — (a) boundary re-verification with a canonical cache key; (b) exit condition defined (I1–I4) and **still unmet** |
| Q25 | who maintains the contract-evolution corpus that v14.0's budget depends on? | **open** — a shared corpus is a supply-chain dependency, and the book has no opinion yet on whether one may be required |
| Q26 | what makes two implementations independent, and who certifies it? | **open** — I2's clean-room clause is unenforceable by inspection; certification is an institution problem |
| Q27 | the oracle's regress: who may amend the specification when oracle and implementation disagree? | **open** — I4 says the document is at fault; it does not say who is entitled to change the document |

Six closed, three opened, and the exchange rate is stated rather than hidden: the second decade closed six questions and produced three, because every honest closure here was the discovery that the question had a governance half.

## 69.7 Why this is the last *surface* edition in this book

Edition 12 declared a moratorium. Editions 13–22 obeyed it, and the only thing that kept the decade from being empty was the discovery that a language document has a second job: not adding, but making its claims decidable. That job is now done as far as a document can do it — six questions closed, ten test classes with witnesses, an oracle specified, an exit condition defined that does not hold, and one proposal refused on the way.

*Part XIV adds editions twenty-three to thirty-two and does not contradict this section: none of them adds a production, a type, a statement, an annotation or a diagnostic. What they add is the machinery by which the report below could be computed by someone other than its author — and at the end of that decade the count this section is about is still zero.*

The work that remains is not more editions. It is a conformance report: two implementations, the corpus, the runs, the witnesses, published. That is a different document with a different author, and the most useful thing this book can do at its end is to have made itself the specification that report would be written against — which is what Appendices A–O now are.

A reader who wants to know whether BetterScript is good should not read further. They should read N.5 and O.3, and then go looking for the report. If it does not exist in ten years, the answer to "is it good?" is the same as for every other language nobody implemented: the question was never about the design.
