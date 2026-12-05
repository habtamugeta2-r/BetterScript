# Appendix P. The evidence register, editions 23–32

What Appendix O does for the gate and Appendix N does for the decade of surface, this appendix does for the decade of evidence: the release records, the three normative formats, the disclosure form, the profile arithmetic, and the ledger at v32.0 — all of it in one place, so that a reader who wants to know what the third decade actually produced does not have to reconstruct it from five chapters.

## P.1 Release records, editions 23–32

| Edition | What changed | What it cost | What it refused | Gate status after |
| :--- | :--- | :--- | :--- | :--- |
| **v23.0** | the fixture becomes a normative record with seven fields; `origin` distinguishes document, disagreement and incident | a corpus that must be written by someone other than the checker's author | classes described as testable without fixtures | 3 → 4 classes executable |
| **v24.0** | the witness format is made mechanical; the D-record; the three-step adjudication protocol | adjudication written as a procedure rather than a judgement | "clarify" as a resolution (§71.3) | 4 |
| **v25.0** | §68.4's eighteen defect classes become eighteen fixture families; 118 fixtures | 20 pages of the least readable text in the book | source-level coverage annotations (**R18**) | 7 classes executable, 7 executed |
| **v26.0** | I2-a … I2-f: independence defined operationally, with a declared window | the second author may not read the corpus until done | the phrase "independent implementation" without a window | 7, 0 at E4 |
| **v27.0** | the nine-field disclosure form; Q26 closed by refusal | a claim that is recorded and not established | self-certified independence (**R19**) | 7 |
| **v28.0** | the three-way D-record; decidability-or-demotion | three fixture families retired as implied rules | clauses kept because rewriting them would be embarrassing | 7, corpus 119 |
| **v29.0** | the coverage algebra: C1–C4, and three states that exhaust the space | a profile can be demoted by someone else's grievance | "probably fine" as a fourth state | 0 covered, 7 E3 |
| **v30.0** | the profile becomes a hash over document, corpus, implementations and disclosures; historical labelling | every old profile is demoted to a data point | profiles without a tuple | as v29.0 |
| **v31.0** | the matrix at 16 × 10; Q30 and Q31 closed; thresholds refused before proposal | the number that does not move | coverage percentages, scores, badges | 0 covered |
| **v32.0** | the audit; the `evidence` manifest field tabled and refused (**R20**) | a decade with nothing a user can write | an artefact that is its own witness | **0 covered, 0 E4** |

## P.2 The five laws, normatively

**E1.** A test class MUST have normative fixtures — input, expected verdict, deciding clause, witness — before it may be reported as executed. A class without fixtures MUST be reported as `specified-unexecuted` wherever its name appears.

**E2.** A check MUST state the model it is a model of, and the things it does not model. A report MUST NOT describe a model's agreement with the text as evidence about an implementation.

**E3.** A defect in the checking apparatus MUST be recorded, named and retained as a fixture of origin `incident`. It MUST NOT be corrected silently.

**E4.** A guarantee MAY be reported as covered only when C1–C4 of §73.1 all hold for the profile's tuple. Partial coverage MUST be reported with the failing condition named.

**E5.** A check that cannot fail — one for which no plausible implementation produces the failing verdict — MUST be removed from the class rather than retained. Each executed class therefore carries at least one deliberately wrong model that the check is required to catch.

## P.3 The fixture, the witness, and the D-record

**Fixture.** `id` (stable, never reused), `class` (T1–T10), `input` (minimal), `expect` (`accept` / `reject` / `values`), `rule` (the clause tested), `witness` (what a failing implementation produces), `origin` (`document` / `disagreement` / `incident`).

**Witness.** The minimal input, the expected verdict, the observed verdict, and the shortest prefix or smallest reduction at which they diverge — for example `two_entries`, prefix 4, one partial entry returned for a four-byte prefix.

**D-record.** A witness with two observed verdicts, plus `attribution` (`document` / `check_a` / `check_b` / `undetermined`), `disposition` (`amended` with the clause / `fixture` / `withdrawn`), and `challenger`. A D-record with `attribution: undetermined` blocks C3 for its guarantee until adjudicated, whoever filed it.

**The 28 fixture families at v25.0**, by class: T1 three · T2 four · T3 five · T4 three · T5 three · T6 two · T7 three · T8 two · T9 two · T10 one. Four further fixtures were admitted from disagreements at v28.0 and three retired as implied rules, leaving **119**.

## P.4 The disclosure form

Nine fields, published with every profile that claims a class at E4: window start · window end · what the author had read before the window (by title) · whether the corpus was consulted, and when · every contamination event with a date · classes affected · whether E4 was forfeited and re-entered · who recorded the disclosure · an attestation in the author's own words.

A form that is incomplete is not a weaker claim; it is not a claim. **R19** forbids anyone — author, vendor or document — from certifying the independence of an implementation, because certification is an institutional act and a specification has no authority over people.

## P.5 The coverage matrix

The full 16 × 10 matrix is §73.4 and is reproduced in every profile. What matters here is its shape at the close of the decade:

| Rung | Guarantees | Which |
| :--- | ---: | :--- |
| E4 independently checked | **0** | none |
| E3 checked against fixtures | 7 | S2, S3, S4, S5', S9', S13, S14 |
| E2 witness-specified | 6 | S6', S10, S11, S12, S15, S16 |
| E1 specified only | 3 | S1, S7', S8'' |
| **Covered** (C1–C4) | **0** | none |

S1 sits at E1 despite T2 being executed, because S1 is decided by T2 *and* T10 and T10 has never been run. That single cell is the clearest illustration of why the algebra is a conjunction: a guarantee is only as checked as its least checked decider.

## P.6 Profile arithmetic and validity

A profile is a tuple — document version, corpus hash, implementations with versions and authors, disclosure forms — plus four counts: classes executed of ten, guarantees at each rung of sixteen, refusals outstanding, open questions. It carries **no ratio**, by §73.3. A profile printed against another tuple is labelled **historical**.

The profile recorded in `conformance/CONFORMANCE.md` for this document is `v32-fixtures`: seven classes executed, **0 covered, 7 partial, 9 uncovered**, 119 fixtures, one author. It is historical the moment the corpus hash changes, and it says so.

## P.7 The ledger at v32.0

| | v22.0 | v32.0 |
| :--- | ---: | ---: |
| Editions specified | 22 | **32** |
| Parts | 13 | **14** |
| Invariants | 15 | 15 |
| Guarantees | 16 | 16 (0 at E4, 7 at E3) |
| Refusals | 17 | **20** — R18 coverage annotations, R19 self-certified independence, R20 the evidence field |
| Open questions | 27, 3 open | **33, 4 open** — Q25, Q27, Q32, Q33 |
| Diagnostics | 41 | 41 |
| Normative formats for evidence | 0 | **3** |
| Fixtures | 0 | **119** |
| Classes executed | 3 | **7** |
| Implementation | none | **none** |

## P.8 The exit condition, as arithmetic

The moratorium lifts when, for one tuple: all ten classes are executed (C1), every boundary has fixtures on both sides (C2), no undetermined D-record is open against the fixtures of any guarantee (C3), and two implementations appear whose authors' disclosure forms are complete (C4). Nothing in that sentence is a matter of opinion, which was the whole purpose of the decade — and every clause of it is currently false except C1 for seven of ten classes.

## P.9 What this appendix refuses to claim

It does not claim that BetterScript is verified. It does not claim that seven executed classes are seven tenths of anything, because a conjunction has no gradient. It does not claim that the models of T3–T6 are implementations, and it prints the thing they are models of next to every verdict. And it does not claim that the third decade was progress in the only sense a user cares about — a language they can write — because it was not: it was progress in the sense a claim cares about, which is that the claim got weaker and the arithmetic got honest.

## P.10 Where the ledger went next

Part XV added two classes and no guarantee. At v42.0 the counts in P.7 change in exactly four places: test classes 10 → **12** (T11 executed, T12 specified), fixtures 119 → **125**, refusals 20 → **22** (R21, R22), and open questions 33 → **38, 6 open**. Everything else holds: 16 guarantees, 15 invariants, 41 diagnostics, 0 covered — and S1 now carries a *scope*, `E3` at kernel and `E1` at source, which is the only rung in this book that has ever been printed with a qualifier inside the verdict. Q.5 has the arithmetic; §79.2 has the profile.
