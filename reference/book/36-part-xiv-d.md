# Chapter 73. Editions twenty-nine to thirty-one: coverage as arithmetic

A ladder with five rungs and a corpus with 119 fixtures still leaves the question the first conformance run answered badly: *is this guarantee covered?* The run answered it in prose, one guarantee at a time, and the answer was mostly no. Editions 29–31 replace the prose with a computation.

## 73.1 Edition 29.0 — the coverage algebra

**Normative text.** A guarantee *G* is **covered** by a profile *P* when all four conditions hold, and the profile must show which one failed when it does not:

| # | Condition | Failure mode it prevents |
| :--- | :--- | :--- |
| C1 | every class that decides *G* appears in *P* as executed | a guarantee riding on a class nobody ran |
| C2 | for each such class, the corpus contains at least one accepting and one rejecting fixture per boundary | a check that only ever says yes |
| C3 | no unresolved D-record with `attribution: undetermined` is open against those fixtures | a disagreement papered over by arithmetic |
| C4 | at least two authors' implementations appear in the profile for those classes | independence, the clause no arithmetic can produce |

*G* is **partial** when C1–C3 hold and C4 does not, and **uncovered** otherwise. The three states are exhaustive, which is the point: there is no fourth state called "probably fine".

The algebra has a consequence the decade's authors did not plan for. C3 means that a profile can be *demoted by a record it did not create* — someone else's unresolved disagreement, filed against the same clause, moves a guarantee from covered to partial until it is adjudicated. A guarantee is therefore never anyone's private property, and the corpus becomes a commons with a queue.

## 73.2 Edition 30.0 — the profile is a hash, not a claim

**Normative text.** A profile is valid only for the tuple it was computed from: document version, corpus hash, the set of implementations with their versions, and the disclosure forms of their authors. A profile printed against any other tuple is **historical**, and must be labelled so — the labelling being the difference between a data point and a marketing asset.

This is why the first run's report is titled with a profile name rather than a verdict. `v20-partial` is not a claim about BetterScript; it is a claim about *one tuple*, on one afternoon, by one author, and its own first line says so.

| Field | In the profile | What happens when it changes |
| :--- | :--- | :--- |
| document version | `22.0` | a run against a later document supersedes it; the old profile is historical |
| corpus hash | printed, `sha256:…` | a fixture added or withdrawn invalidates every claim resting on it |
| implementations | name, version, author, window | a second author changes C4 for every class they touch |
| class table | executed / specified-unexecuted | a demoted class drags its guarantees down with it |

The hash makes a small thing possible that prose cannot: **disagreement about a profile becomes disagreement about arithmetic.** Two parties who disagree about whether BetterScript is verified can compare tuples, and the argument moves from adjectives to the question of whether the corpus is right — which is a question with a procedure (§71.3).

> ***Open question (Q30).*** May a profile be computed incrementally — class by class, by different people, at different times? *Closed at v30.0, yes, on condition that the tuple is printed with every partial profile and that no incremental profile may claim C4 unless a single run contains both implementations.* The hash of the corpus, not the date of the run, is the unit of trust.

## 73.3 Edition 31.0 — thresholds, refused before they were proposed

The obvious next step is a coverage percentage: 70% of guarantees at E3 for a beta, 100% for a release. The decade refuses it before anyone proposes it, and the refusal is worth reading because it is the one place where the evidence decade argues against its own metric.

**The argument.** A conjunction has no gradient. The gate's exit condition is a conjunction of ten class results and one independence clause; a program that satisfies nine tenths of a conjunction satisfies *nothing* in the conjunction. Percentages exist to be optimised, and the only way to optimise coverage is to add fixtures for the clauses that are easy to decide — which are, by construction, the clauses that were already partly checked. The remaining work would then be exactly what the metric makes invisible.

There is a second, sharper reason. Every percentage invites a target, every target invites a *scope* argument, and the scope argument is where verification dies: "the beta target excludes T9 because placement needs a cloud account". The decade has watched this happen in other fields and writes the rule down.

**Normative text.** No coverage percentage, score or badge may be derived from a profile and published as a claim about a document version. A profile states three counts — classes executed, guarantees at each rung, refusals outstanding — and no ratio. The counts are the same information, arranged so that it cannot be optimised.

## 73.4 The matrix at v31.0

Sixteen guarantees against ten classes, with the rung each guarantee sits on. The last column is what the profile prints.

| Guarantee | Deciding classes | Rung at v31.0 | Why not higher |
| :--- | :--- | :--- | :--- |
| S1 type soundness | T2, T10 | **E1** | T10 specified and unexecuted |
| S2 boundary soundness | T2 | **E3** | one wire type; boundary surface not covered |
| S3 ownership soundness | T3 | **E3** | no lifetimes, no regions |
| S4 effect soundness | T4 | **E3** | a model of the rules, not a type checker |
| S5' information-flow | T5 | **E3** | four-point lattice, no principals |
| S6' protocol safety | T7 | **E2** | no protocol was projected by any run |
| S7' placement soundness | T9 | **E1** | T9 specified and unexecuted |
| S8'' package integrity | T9 | **E1** | as above; no signed artefact was built |
| S9' reactive consistency | T6 | **E3** | no async sources, no replay |
| S10 merge convergence | T7 | **E2** | no replica converged in any run |
| S11 cost soundness | T2 | **E2** | cost is measured on one wire type only |
| S12 verification attribution | T9 | **E2** | witness format exists; nothing attributed |
| S13 canonical identity | T7 | **E3** | one author: C4 fails |
| S14 delegation reach | T4 | **E3** | bounded model, no partition |
| S15 staleness bound | T9 | **E2** | specified, not exercised |
| S16 evidence completeness | T9 | **E2** | specified, not exercised |

Seven at E3, six at E2, three at E1, none at E4, **none covered**. The number that did not move all decade is the last one, and the decade's argument is that this is the number doing its job.

> ***Open question (Q31).*** May a vendor contribute fixtures? *Closed at v31.0 without a new refusal: contributions enter only as D-records with attribution and a minimal reproducer, so a contributed fixture arrives with a disagreement attached and cannot be authored into convenience.*
>
> ***Open question (Q32).*** What becomes of a class that can never be executed — the one whose pass criterion depends on timing, an external network, or hardware nobody will buy? *Open. The decade's proposal is a permanent `specified-unexecuted` mark with a written reason, printed in every profile forever; that is honest but it is not coverage, and nobody has proposed better.*
>
> ***Open question (Q33).*** Who pays for the second author, and what happens to a language whose gate is arithmetic that only a funded institution can finish? *Open, and out of scope for a specification — which is exactly why it is written down rather than resolved.*
