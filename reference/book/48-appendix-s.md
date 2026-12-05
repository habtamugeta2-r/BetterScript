# Appendix S. The exponential register, editions 43–52

This appendix is Part XVII's evidence. Each edition has the same six fields, no edition has more, and
every number in it is computed from the edition before rather than chosen. S.2 shows the computation;
`conformance/gate_math.py` re-derives both series from the table in S.1 and fails if they do not hold.

## S.1 The register

| Edition | The one fix | Learned from | Measure | Cost | Refusal | Residue |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **43.0** | six exact merges: T4+T5 → product lattice; T2+T7 → wire corpus; T3+T6 → sequence model; T1+T11 → judgement model; T8+T9 → unused pair; T10+T12 → adjudication pair | R23–R27 all refused models the book could not execute: six vocabularies for four judgement forms | classes **13 → 7**, cases 2,720 conserved | one verdict for two properties | **R28** that thirteen models reduce to two | T13 merged with nothing |
| **44.0** | three merges: static model, dynamic model, deferred register | T13 is not a model; it checks the vocabulary the models are written in | classes **7 → 4** | passes must name the projections they exercised | **R29** to file T13 with the untested promises | four classes, one of which is not a model |
| **45.0** | static and dynamic become two modes of one judgement; census becomes a third mode | a governance check reads the same surface the typing judgement is indexed by | classes **4 → 2** | modes can disagree, so the modes need an order | **R30** to name one class with an unwritten disagreement rule | two names for one class |
| **46.0** | the two halves are one class with five projections and three modes | *class* was the word doing the work: two names meant a rule between classes | classes **2 → 1**; halving complete | the gate is a single point of failure | **R31** to declare the gate complete | one class, sixteen unstated projections |
| **47.0** | S13 stated as a projection of `wire` | a single class can be read only where a guarantee is a projection of it | reach **1** | S13 must state its boundary or it is not mapped | **R33** to move S13 to E4 on the strength of the mapping | fifteen statements |
| **48.0** | S2 stated as a projection of `type` | S13's boundary statement showed how a qualified guarantee survives a merge | reach **2** | the boundary is a type at an edge, not the edge itself | **R34** to call boundary soundness a proof obligation | fourteen |
| **49.0** | S4 and S5 stated as the two components of the old product lattice | the product lattice was always two projections, and splitting them on purpose exposes the coupling | reach **4** | effects and labels can no longer be argued in one sentence | **R35** to merge S4 and S5 into one guarantee | twelve |
| **50.0** | S1, S3, S9, S11 stated; the first four that need two projections at once | four statements in one edition is where a projection stops being a sentence and starts being a rule | reach **8** | each of the four owes a boundary, and the boundaries overlap | **R36** to claim S1 soundness follows from S1's rung | eight |
| **51.0** | the remaining eight, in one edition, each the same argument under a different mode | eight separate claims were separate only because eight vocabularies existed to state them | reach **16** | if any of the eight cannot state a boundary, §83.1 is false | **R37** to call eight-at-once a second doubling | nothing mapped; everything unexecuted |
| **52.0** | the audit: the two series checked, the residues named, the register reconciled | ten editions of residue all point at one thing — an unexecuted gate | coverage **unchanged**; surface 48/42 | the decade changes no rung | **R32** coverage is 16 of 16 | the harness |

## S.2 The arithmetic, re-derived

**The halving.** Each edition merges every remaining pair, so the count after *k* editions is
⌈n/2⌉ applied *k* times to 13:

```
43.0   ⌈13/2⌉ = 7        (6 merges)
44.0   ⌈ 7/2⌉ = 4        (3 merges: 6 from 43 + 1 alone → one lone class remains)
45.0   ⌈ 4/2⌉ = 2        (2 merges)
46.0   ⌈ 2/2⌉ = 1        (1 merge)
```

The merge counts are not a series — 6, 3, 2, 1 — and deliberately so: an exponential *state* with a
constant *effort* is a tidy-up, and this decade does not claim otherwise. What is exponential is the
gap being closed: each edition halves what remains of the thirteen vocabularies.

**The doubling.** Reach after edition *k* of the second series:

```
47.0   2^0 = 1
48.0   2^1 = 2
49.0   2^2 = 4
50.0   2^3 = 8
51.0   2^4 = 16      = |{S1 … S16}|
```

The series terminates exactly at the number of guarantees, which is why edition 51 is the last
doubling and edition 52 is an audit rather than an eleventh step. A decade that ended at 8 or at 21
would have been a list.

**The invariant the arithmetic must preserve.** The product of the two series is the decade's actual
claim: thirteen vocabularies reduced to one, and that one read sixteen ways. Neither series alone is
worth the ten editions; together they are the difference between a suite and a language's model.

## S.3 The conserved cases

Case conservation is the test of an honest merge: if a merge loses a case, it deleted evidence and
halved a number. The counts are the ones the conformance report states, and they are the same at
52.0 as at 42.0.

| Class | Cases it enumerates | After the merges it lives in |
| :--- | ---: | :--- |
| T1 leading tokens | 27 | `census` mode |
| T2 prefix corpus | 113 (the prefix corpus, submitted for each of 7 payloads) | `wire` projection |
| T3 ownership | 613 (13 fixtures + 600 sequences) | `sequence` projection |
| T4 effects | 800 | `effect` projection |
| T5 information flow | 800 | `label` projection |
| T6 reactivity | 300 | `sequence` projection |
| T7 canonical agreement | 12 | `wire` projection |
| T13 surface census | 48 | `census` mode |
| **Total** | **2,713** | **one class, five projections, three modes** |

T11's kernel is excluded from the total on purpose: it is exhaustive over a bounded term space
(298,930 terms enumerated to size 6), not a case list, so adding it would inflate a count that is
about *enumerated* cases. The kernel's space is stated separately wherever it is used, as it always
has been.

## S.4 The report format

Two fields change, both forced by a merge, and both specified here rather than left to a tool:

1. **`projection:`** — every verdict, pass or fail, names the projections it exercised. A merge that
   halves the number of classes without this field would halve the number of things a failure tells
   you.
2. **`mode:` and the mode order** — `census` < `static` < `dynamic`. The order is not a scheduler's
   convenience: a vocabulary defect invalidates a typing verdict, and a typing verdict invalidates a
   step verdict. Where two modes disagree, the report names the earlier mode as the cause and the
   later as the symptom.

A verdict at 52.0 therefore reads:

```
gate  mode: static  projection: type, effect  verdict: fail
  cause: type    (boundary: `str` at the edge, unlabelled)
  symptom: effect (delegation depth 3 > declared 2)
```

That is one class doing what thirteen used to do badly. It is also, and this is the point, a format
that a harness could implement tomorrow.

## S.5 The sixteen projection statements

Every guarantee is a sentence about one projection. The third column is the *boundary* — the cases the
projection cannot reach, which is why a merged guarantee keeps its qualifier instead of losing it.

| Guarantee | The projection | What adjudication would require | The boundary |
| :--- | :--- | :--- | :--- |
| **S1** type soundness | `type` — preservation and progress over the term language | T11's two theorems executed on the surface fragment, not the kernel's | the kernel fragment is not the surface; §78's seam remains |
| **S2** boundary soundness | `type` at the edge | every boundary form decoded through the type projection with both sides' labels | the edge is a deployment fact, not a typing fact |
| **S3** ownership soundness | `sequence` | the 613 cases run under the step relation rather than the borrow model | lifetimes, regions, field precision (T3's stated limit) |
| **S4** effect soundness | `effect` | the 800 cases as one component of the product lattice | a model of the stated rules, not a checker |
| **S5** information flow | `label` | the 800 programs with the four-point lattice and the two-run comparison | four points, no principals, no declassification facts |
| **S6** protocol safety | `type`, fragment mode | sessions inside the declared fragment to `checked_depth` | `unchecked` sessions may misbehave |
| **S7** placement soundness | `census` on the security lattice | every placement attribute traced to a chapter *and* a tier rule | the census checks vocabulary, not deployment |
| **S8** artifact integrity | `wire` | sequence numbers and fingerprints inside the signed artifact | the signature itself is a platform property (R20 stands) |
| **S9** reactive consistency | `sequence` | 300 DAGs under epoch pinning | no async sources, no cross-transaction replay |
| **S10** merge convergence | `sequence` | the merge algebra as a join in the same lattice | convergence is not intent preservation (Q42 stays open) |
| **S11** validator budget | `census` + fuel counter | every validator's bound measured under adversarial input | the bound is an upper bound on work, not a proof of termination |
| **S12** evidence recording | `wire` | every export's class present in the signed manifest | `proven` is relative to the artifact, not to the world |
| **S13** canonical identity | `wire` | K1–K6 against the twenty boundary pairs, false-incompatible rate measured | nothing about cross-version comparison — S13 stays qualified |
| **S14** delegation reach | `sequence` over the authority lattice | chains traced to a signed root within depth and freshness | revocation reach in a partition (Q25 stays open) |
| **S15** staleness bound | `census` + clock | every class bound checked at activation | a clock is a deployment assumption |
| **S16** evidence completeness | `wire` + `type` | compositions joined downward across the boundary | a re-verified boundary joins upward, not downward |

Sixteen statements, five projections. Sixteen was the number of vocabularies that had to agree;
five is the number of things they can now be sentences about, and the reduction from one to the other
is editions 43–51.

## S.6 The two registers

## S.6.1 Refusals (R28–R37)

| # | The claim refused | Why |
| :--- | :--- | :--- |
| **R28** | thirteen models reduce to two, static and dynamic | the reduction is not proven, and an unproven reduction at the root poisons every edition after it |
| **R29** | file T13 with the untested promises | it is the only class whose failure invalidates the other classes' vocabulary |
| **R30** | name one class while the disagreement rule is unwritten | a class is what a report can name; an ambiguous name makes every future report ambiguous |
| **R31** | declare the gate complete because there is one class to run | one class is a vocabulary, not a verdict |
| **R32** | coverage is 16 of 16 | mapping is not measuring; no canonicaliser was executed |
| **R33** | move S13 to E4 on the strength of its projection | a projection says what the guarantee is about, not that it is true |
| **R34** | call boundary soundness a proof obligation | the edge is a deployment fact |
| **R35** | merge S4 and S5 into one guarantee | they are one lattice and two properties; merging guarantees is R11's business, and R11 says no |
| **R36** | claim S1 soundness follows from S1's rung | the kernel's fragment is not the surface (§78) |
| **R37** | call the eight-at-once edition a second doubling | it is one argument applied eight times; calling it a doubling would make the series unfalsifiable |

## S.6.2 Questions

Ten opened, six closed on arrival, four open. **Q37** — who may check T12 — is closed by
**dissolution**: T12 is no longer a class, and its cases are the `dynamic` mode's, so the question has
no subject.

| # | Question | Status |
| :--- | :--- | :--- |
| Q45 | is one class with five projections still a *conformance* suite, or has it become a specification? | **open** — the distinction matters for what a certificate may claim |
| Q46 | may a projection verdict be reused across guarantees, or is each adjudication separate? | **closed** — separate: S13's false-incompatible rate is not S8's sequence-number check |
| Q47 | does a merged class owe one coverage number or one per projection? | **closed** — one per projection, because that is what a guarantee is written in |
| Q48 | what is the rung of a guarantee whose projection is exercised but whose boundary is not? | **open** — the book's answer is "unchanged", and that answer needs a rule |
| Q49 | can the census mode be executed against a document that is not this book? | **closed** — yes, it is a lexical check; T13 already does it on `BOOK.md` alone |
| Q50 | is the mode order (census < static < dynamic) a fact about languages or about this book? | **open** — plausibly about languages, which would make it a chapter rather than a report rule |
| Q51 | does one class make the kit's nine modules obsolete, or only re-reportable? | **closed** — re-reportable: the cases are conserved, so the harness can wrap them |
| Q52 | may a decade that changes no rung be called a decade at all? | **closed** — yes: R11 forbids surface, not machinery, and this decade is entirely machinery |
| Q53 | what happens to a guarantee that turns out to project onto nothing? | **open** — it would become a refusal, and no such guarantee has yet been tested for it |
| Q54 | does the halving generalize to a future class added after edition 52? | **closed** — yes, by construction: a new class is a new projection or it is a second vocabulary, and the second option is the thing the decade removed |

**The register at 52.0:** 54 asked (Q1–Q54), **13 open** (Q25, Q27, Q32, Q33, Q38, Q41–Q45, Q48,
Q50, Q53), 41 closed — ten fewer open than the naive count, because the decade dissolved one and
answered six of its own on arrival. The reconciliation follows R.8's method: register by register,
naming what closed and what opened.

## S.7 What the instrumentation does, and does not, do

`conformance/gate_math.py` re-derives S.2 from S.1: it parses this appendix's register, recomputes
⌈n/2⌉ four times from thirteen and 2^k five times from one, and checks that the surface budget is
still 48 attributes and 42 parameter keys. Three failures are possible and all three are real:
arithmetic that does not close, a register whose stated measure contradicts the series, and a decade
that changed the surface it was forbidden to change.

What it does *not* do is execute the gate. The kit still runs its nine modules, still reports profile
`v42-census`, and still says **0 covered**; the subsumption is specified and unwitnessed, and S.5's
third and fourth columns are the work a harness would do. A document that ran `gate_math.py` and
believed it had conformance would be making exactly the error R32 refuses.

## S.8 What the decade refuses, in one place

1. **Surface.** No construct, annotation, guarantee or diagnostic is added; the census proves it.
2. **Invariants.** I1–I15 unchanged; nothing here weakens one.
3. **Rungs.** No guarantee moves. Eight at E3 remain eight, and S13 keeps its qualifier.
4. **Coverage.** Refused by name (R32), not by footnote.
5. **A tenth edition that is really an eleventh doubling.** Edition 52 audits; it does not extend.
6. **Silence about the kit.** The book states, in the ledger and not in small print, that its own
   conformance kit has not been rebuilt and that its profile is unchanged.
