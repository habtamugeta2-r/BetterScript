# Chapter 64. The twelfth edition: what it costs, what it refuses, what it opens

A leap of ten editions has to be paid for by somebody, and the somebody is the person who implements it, the person who migrates to it, and the person who reviews the next proposal against it. This chapter states the bill, walks the ladder, logs the invariants, and then says what a reader should *not* believe about any of it.

## 64.1 The cost budget for the decade

The numbers below are **budgets, not measurements**. There is no implementation of editions 4–12, so a timing figure would be a fabrication, and §64.6 says so again where it cannot be missed. What these numbers are is a commitment: each is a target the toolchain must meet for the release to count as shipped, expressed against the case study in Chapter 52 as the reference workload, with an error band wide enough to be honest.

| Release | Compile time | Package size | New diagnostics | Runtime | Operational |
| :--- | :--- | :--- | :--- | :--- | :--- |
| v4.0 orthogonality | 0% (table generated once) | 0% | 2 | none | none |
| v5.0 size index | +2–4% on boundary-heavy modules | +40 B per sized field | 3 | **saving** on hostile input (bounded allocation) | none |
| v6.0 canonicalisation | +1–2% (cached per type) | +4–9% metadata | 2 (3rd at v12.0) | none post-negotiation | none |
| v7.0 pinned principals | <1% | +9% on pinned tables | 3 | proof verify, cached by `(did, checkpoint)` | checkpoint proof retention |
| v8.0 delegation | <1% | +200–600 B per descriptor | 4 | one verify per descriptor at load | **key hierarchy, quorum, revocation endpoint** |
| v9.0 tier declassification | <1% | +40–80 B per policy | 3 | one audit write per disclosure | **audit sink at the edge** |
| v10.0 staleness | 0% | +30 B | 3 | bounded checks | support story for "refused: stale" |
| v11.0 package evidence | +1% (export-table walk) | +1–3% | 3 | none | CI gate now reports class |
| v12.0 reconciliation | 0% | 0% | 1 | none | the audit itself |
| **Total** | **+5–8%** | **+6–14%** | **25** | — | 3 new operational systems |

Two rows deserve comment because they are the decade's real price. **v8.0's operational column** is the largest single cost in the table: a key hierarchy, a quorum for root rotation and a revocation endpoint are three systems that did not exist in the edition-3 world, and a small product that uses no vendor capabilities pays none of it — which is why the release is opt-in at the product level (§62.4). **v5.0's runtime column** is the only *saving* in the table, and it is the strongest argument in the decade: bounding allocation before it happens is faster than discovering the bound by allocating.

The total, +5–8% compile time and +6–14% package size for four guarantees, seven refusals and twenty-five diagnostics, is the number to hold the design to. If an implementation lands at +30% compile time, the leap was mispriced and the honest response is to publish the discrepancy, not to widen the band.

## 64.2 The ladder, walked once from edition 2

L3 says one ladder. Here it is, in the order `bs migrate --to edition 12` applies it, with what each step decides and what it refuses to decide:

| Step | Mechanical work | Judgement it will not make |
| :--- | :--- | :--- |
| 3 | `contract_fingerprint`, `downgrade_floor`; boundary `validate`/`sanitize`; genesis key events; catalogues; cost budgets; `Collation.codepoint` | which floor; whether a value should be `Trusted`; message text and plural boundaries; intended sort order; whether a budget is a requirement |
| 4 | normalises two spellings; reports declarations whose discriminating token was on a continuation line | none — the step is total by construction |
| 5 | writes the product's `limits:` default into every boundary type; lists each site and its observed fixture maximum | the cap each payload legitimately needs |
| 6 | recomputes stored fingerprints; refuses stores whose fingerprints it cannot attribute (`C-503`) | whether a fingerprint change is a contract change or a canonicalisation correction |
| 7 | pins bare principals at the last provable checkpoint; flags retrospective pins | which pin a dispute actually needs |
| 8 | derives the descriptor root from the existing signing key; one-release expiry; lists descriptors with no derivable grant source | the grant source of a capability nobody wrote down |
| 9 | inserts `why:` labels for existing declassifications; leaves tier arguments absent (origin default) | whether a disclosure belongs at the edge |
| 10 | writes the zero staleness default with a comment; classifies each remote check | the bound, and the `on_stale` behaviour |
| 11 | rebuilds packages with the evidence ledger; renames artifact vocabulary in tool output | the evidence class of code the solver could not decide in time — that is `assumed`, and the author must see it |
| 12 | re-derives nothing; runs the reconciliation checks (`bs audit --to edition 12`) and prints the ledger | anything |

The tool is **total** in the sense L3 requires — every affected program compiles or produces a diagnostic naming a decision — with the one exception found during the v12.0 audit and recorded as such (§63.3, `C-503`): a store whose fingerprints come from a different canon version cannot be attributed, and migration refuses rather than guessing. Idempotence holds: a second run is a no-op on all ten steps, because the steps are expressed as "make true", not "insert".

## 64.3 The invariant log

Invariants 1–14 are untouched, in the strict sense L1 requires: no release excepts itself from one, and a program that satisfied an invariant at edition 2 satisfies it at edition 12. Five are *clarified*, which is a different act and is recorded as such:

| Invariant | Clarification | Release |
| :--- | :--- | :--- |
| 1 — Clarity | the leading-token law gives "one symbol, one meaning" a checkable form | v4.0 |
| 2 — One type system | the size index and canonical form are part of the *same* description the schema, validator and wire format derive from — no second description was introduced | v5.0, v6.0 |
| 5 — Safe boundaries | "checked" now includes the *cost* of the check (S11) and the *size* it operates on (S13 at the boundary) | v5.0 |
| 6 — Privacy by construction | disclosure names its locus; the lattice is the product of confidentiality and trust | v9.0 |
| 12 — Interoperable data contracts | identity is canonical and versioned, so "interoperable" is falsifiable rather than aspirational | v6.0 |

And **one invariant is added**, the only one in ten editions:

**Invariant 15 — Evidence over assertion.** Every claim a package makes is accompanied by its evidence class, at the granularity of the surface that makes it; no claim is upgraded except by re-verification; and no evidence class is inferred from the identity of the claimant.

Why this one and not the others? Because size, staleness and delegation are *mechanisms* — they are how the design achieves something it already claimed (bounded work, honest limits, explicit authority). The evidence ledger is a new *stance*: that a shipped thing must state what is known about it in a form a consumer can check. That is not derivable from invariants 1–14, and it is the stance the package rename exists to make unavoidable. Three further candidates were considered and refused as invariant material — canonicalisation (a mechanism for invariant 12), staleness (a mechanism for invariant 11, honest guarantees), and the moratorium (a document policy, not a language stance) — and refusing them is part of the log, because an invariant list that grows by four in a decade is a list that has stopped meaning anything.

## 64.4 The checklist, applied to the ten

Appendix M's review checklist was written for one proposal at a time. Applied to a decade, it is a useful instrument for finding which releases would have been rejected had they arrived alone:

| Release | The field that would have failed review | Why it passed here |
| :--- | :--- | :--- |
| v4.0 | *cost note* — "we lose a kind of shorthand" | the loss is stated as the point (L4's narrowing) |
| v5.0 | *compatibility class* — it changes what a decoder accepts | the manifest default makes it total, and `R5` names the alternative |
| v6.0 | *residual* — false incompatibles remain | S13 claims identity, not convenience; `R6` refuses the workaround |
| v7.0 | *cost note* — +9% on a table | the property bought (pins that survive rotation) is not obtainable otherwise |
| v8.0 | *operational cost* — three new systems | opt-in per product; the alternative is unsigned authority (`R7`) |
| v9.0 | *residual* — side channels unchanged | stated where the claim is made, not in a footnote (invariant 11) |
| v10.0 | *cost note* — a support burden | `on_stale` exists so the burden has a designed answer; Q23 names what is undecided |
| v11.0 | *scope* — a rename across the whole book | done once, at the release that gives the word meaning |
| v12.0 | *decision* — "nothing" is not a proposal | it is the audit L5 requires, and its output changed the ledger |
| the leap | *mechanism* — ten changes at once invite "implement the easy ones" | L3's single ladder and the appendix's register make partial implementation visible |

The last row is the honest one. The risk of a decade leap is not that the design is wrong; it is that implementers ship the pleasant releases (v4.0, v9.0) and skip the expensive ones (v8.0, v10.0, v11.0), producing a language that *claims* v12.0 while enforcing v6.0. That is why Appendix N.5 exists: a conformance profile per release, so that "we support edition 12" is a checkable statement rather than a slide.

## 64.5 The open questions, with routes

Six items, each with what would close it. This is the maintained list Chapter 53 §53.3 demanded, at its v12.0 state.

| # | Question | Why it is stuck | What would close it |
| :--- | :--- | :--- | :--- |
| Q19 | Is a semantic canonicalisation decidable, or is the false-incompatible rate acceptable? | requires deciding equivalence of refinement predicates, which is the solver's own undecidable core | a measured false-incompatible rate over a corpus of real contract evolutions, plus a decision that the rate is tolerable or that P11's fragment must shrink further |
| Q20 | Who retains checkpoint proofs, for how long, and who is liable when an offline replica's proof is below a floor? | it is an allocation of obligation between operators, not a language rule | a stated retention contract in the manifest, plus one deployment that has survived a log truncation |
| Q21 | What happens to a partially consumed stream when the declared size and the observed size disagree mid-frame? | atomicity of a failed bounded decode has no obvious answer | a normative rule for truncation-versus-refusal per stream type, tested against a hostile corpus |
| Q22 | How fast must a revocation reach an offline client, and does S14 survive a partition? | the honest answer is a policy (§63.1) and the question is the *latency* claim | an expiry-bounded worst case: `revocation` bound + max offline duration, stated per product and checked at activation |
| Q23 | For an expired pin on a read, is refusal or degradation correct, and who decides? | product author, operator and data subject have different answers | a governance rule (who may set `on_stale`) with a review trail, which is a document question the language can host but not answer |
| Q24 | (a) Can a composition be re-verified rather than joined? (b) What evidence reopens the surface after R11? | (a) needs an incremental verification story; (b) needs a conformance suite that does not yet exist | **both closed in Part XIII**: (a) boundary re-verification with a canonical cache key (§67.3); (b) the exit condition is *defined* (I1–I4, §69.1) and **still unmet**, which is why R11 held for ten further editions |

## 64.6 What to distrust in this part

Four things, stated plainly, because a book that spends fifty chapters demanding this discipline of others cannot exempt itself.

1. **There is no implementation.** Editions 4–12 are specification. Every mechanism in this part is a requirement on a compiler that does not exist, and a reader evaluating the design should weight "this is checkable" as "this could be checked", not "this has been".
2. **The cost table is a budget.** §64.1's percentages are targets with a stated error band, and the only honest use of them is as a promise to publish the discrepancy when a real implementation lands.
3. **The matrix is an argument.** Appendix N.2's sixty cells are derived from the ledger, not measured from artifacts. Some cells will move when an implementation discovers that a claim it makes locally cannot be checked at the locus where it is needed — that is what happened to S15 during the v12.0 audit, and it will happen again.
4. **The moratorium is unenforceable except by discipline.** R11 is a promise in a document. Nothing prevents the next edition from adding surface; what prevents it is the exit condition in §63.3, which requires evidence that does not exist yet. A reader who wants a stronger guarantee than that is asking for something no language document can give.

## 64.7 Closing

The instruction that produced this part was to advance the language by ten editions rather than one. The result is nine releases, nine constructs, ten annotations, four guarantees, seven refusals, one invariant, twenty-five diagnostics, a renamed shipped unit, three new operational systems, and a final edition that adds nothing.

Measured against what a decade of ordinary language work produces — forty features and the same ten guarantees, three of them quietly false — this is a strange decade: it made the language *harder to adopt* in three specific ways (sizes must be declared, freshness must be declared, evidence is stated per surface) and refused to make it easier in any. That is the trade the design has been making since Chapter 3, at a larger scale and with a longer bill.

The claim this part does make is narrow and checkable: at v12.0 there are sixteen things an implementation can be held to that could not be held to at v2.0, eleven things it is forbidden to do that were previously merely unwise, and twenty-four questions in public with routes attached to six of them. A language is not improved by the number of its versions. It is improved when the number of ways it can be caught being wrong grows faster than the number of ways it can be used — and this decade, whatever else is wrong with it, has that ratio on the record.
