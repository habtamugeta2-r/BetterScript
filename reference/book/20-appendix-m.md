# Appendix M. Proposal register and review checklist

This appendix is the machine-readable half of Part XI: the twelve proposals as a register, the migration matrix, the conformance tests each one adds, the refusals, and the checklist a reviewer applies to the next proposal that arrives.

## M.1 The register

| ID | Proposal | Closes | Class | Syntax added | Mechanism | Cost note |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| P1 | Tier-pinned epochs | Q1 | A | `@tier(…)`, `@fresh(within:)`, `at client` / `at edge` / `at origin` | epoch vectors; tier-invariance test | one vector per transaction; negligible compile time |
| P2 | Contract fingerprints | Q2 | M | manifest fields `contract_fingerprint`, `downgrade_floor` | canonical surface hash; greatest-common-candidate negotiation; compat shell | +1 KB manifest; seconds at build |
| P3 | Difference-logic relations | Q3 | A | relational atoms in `where` | Bellman–Ford over constraint graph; cycle witnesses | O(k²) per refined type; under 1 % of type-check |
| P4 | Integrity axis | Q4 | M | `str<Untrusted>`, `attest`, directional `declassify` | product lattice; promotion via registered sanitizers | label sets double in the checker; migration is the cost |
| P5 | Capability descriptors | Q5 | A | `@capability` (descriptor modules only) | signed descriptors; verifier `X-441`; manifest `requires` | ~200 bytes per capability |
| P6 | Key event logs | Q6 | M | `Pinned<Principal>`, `did_at(seq)`, `KeyEvent` | pre-rotation commitments; checkpoints; `max_events` | O(k) verification; ~300 bytes per rotation |
| P7 | Sealed specialization | Q7 | **deferred** | — | condition stated, not met | — |
| P8 | Monotone aggregates | Q8 | A / M | `aggregate` with `monotone` or `@nonmonotone`, `support_index` | semilattice check; DRed support index; budget | 2× memory on aggregated relations |
| P9 | Typed catalogues | Q9 | M | `catalogue`, `plural`, `@locales`, `fmt.*`, `Collation` | CLDR completeness; typed placeholders; isolates | ~1 MB CLDR subset in the toolchain |
| P10 | `@verify` + trust ledger | Q10 | A | `@verify(strict)`, `@verify(exempt)` | strict-scope check; manifest exemptions; per-function ledger | proportional to obligations in strict scopes |
| P11 | Protocol fragments | Q11 | A | manifest `protocols.fragment`, `checked_depth` | fragment check; per-session verdict; `S-604` in strict products | exponential in depth k=12, milliseconds per session |
| P12 | Enforced validator cost | Q12 | A / M | `cost:` on validators | cost algebra; static bound; fuel counter | ~2 % where a counter is emitted |

## M.2 Migration matrix

| Proposal | Affected programs | Tool action | Residual decisions for a human |
| :--- | :--- | :--- | :--- |
| P1 | none (annotations inferred) | — | which tier a component *should* use |
| P2 | all deployments | writes manifest fields; drops load-time hashing | the downgrade floor: a release policy |
| P3 | none | — | none |
| P4 | programs passing boundary data to `Validated` sinks | inserts the validator that already ran; annotates promotion | whether evidence supports `Trusted` |
| P5 | none | — | which vendor entitlement a descriptor should name |
| P6 | programs storing DIDs in audit records | genesis events; records → `Pinned<Principal>` | which records meant "whoever holds it now" |
| P8 | none | — | `monotone` vs `@nonmonotone`; support-index trade-off |
| P9 | programs ordering `str`; products with hard-coded strings | extracts literals; inserts `Collation.codepoint` | message text, plural boundaries, intended order |
| P10 | none | — | which scopes deserve `@verify(strict)` |
| P11 | sessions outside the fragment | emits verdicts; lists `unchecked` | raise `checked_depth`, or refactor the protocol |
| P12 | none until mandatory | inserts computed budgets | whether the budget is a product requirement |

Every row's third column is mechanical and total. Every row's fourth column is a diagnostic, never a default. That split is the whole discipline of the migration tool.

## M.3 Conformance additions

Each proposal adds tests to the suite of §53.6. The negative tests matter more than the positive ones, because a feature's safety is the set of programs it rejects.

| Area | Positive | Negative |
| :--- | :--- | :--- |
| Layout/types | relational `where` accepted with a proof | unsatisfiable relation rejected with a minimal cycle witness; variable product rejected (`T-471`) |
| Effects/authority | attenuated child of a descriptor | application-declared capability; descriptor with no `grant_source`; `ProxyOf` chain that widens |
| Flow | validation promotes `Untrusted → Validated` | join of `Validated` and `Untrusted` at a `Validated` sink; wrong-direction `declassify` |
| Identity | rotation chain verifies from a checkpoint | forged rotation without the pre-committed key; chain exceeding `max_events` |
| Reactivity | identical traces under three tier splits | `@fresh` requirement stronger than the tier's propagation bound (`X-318`) |
| Distribution | negotiation selects an `additive` candidate | server forced to serve a mismatched artifact; sequence below `downgrade_floor` |
| Relations | DRed maintains a `min` aggregate under deletes | recursive non-monotone incremental aggregate rejected; budget exceeded returns `Err` |
| Protocols | conforming session accepted at depth 12 | session outside the fragment in a `strict` product (`S-604`) |
| i18n | catalogue complete for `pl` (one/few/many/other) | missing category (`G-210`); placeholder type mismatch; `str` ordering without `Collation`; unisolated `Untrusted` interpolation |
| Cost | static bound within budget emits no counter | validator with an effect; unbounded loop returns `BudgetExceeded`, not a panic |
| Metatheory | interpreter and compiler agree, with and without specialization | — |

## M.4 Refusals

| ID | Refused | Reason | Reopens if |
| :--- | :--- | :--- | :--- |
| R1 | Ambient capability grant | authority must be possessed, not declared; a declaration without a source is a permission table by another name | never (structural) |
| R2 | Locale-implicit sorting | silent, locale-shaped correctness bugs; ambient state breaks determinism | never (structural) |
| R3 | Arithmetic beyond difference logic | a type checker whose acceptance depends on solver timeouts is not specifiable | a decision procedure with a polynomial bound and a total fragment is published |
| R4 | Generalization of the protocol claim | claims must be made where they are checked; unbounded compatibility checking is not affordable per build | the fragment is extended *with* a cost note and a test |
| R5 | Specialization without trace equivalence | "it passed the tests" is the standard this language rejects | the condition in §56.2 is met |

Structural refusals (R1, R2) are not open to evidence; they are consequences of invariants 4 and 11. The others are open to mechanism.

## M.5 The review checklist

For the next proposal — whether it comes from this book, an implementer, or a user — the questions to answer before the argument starts:

1. **Which question does it close?** If none is on the register, it must first be added to the register, with its own route to closure.
2. **What is the decision, stated as a sentence about what is now true?**
3. **Which invariant does it touch, and does it weaken one?** If it weakens one, the proposal must contain the replacement text — not an exception.
4. **Which class is it — A, M, E, or R?** Decided by the differential test, not by the author.
5. **What enforces it?** A front-end check, a verifier rule, a runtime, or a manifest field. "The implementation should be careful" is not an answer.
6. **What does it cost** in compile time, artifact size, diagnostic complexity, and runtime — in numbers, on the corpus?
7. **What does it not fix, and against which adversary?** Answered in the proposal's own words, and copied into the guarantee ledger if the claim changes.
8. **What does it reject?** The set of programs that now fail to compile is the feature's cost and often its value.
9. **What does it open?** New questions go on the register in the same commit.
10. **Is the honest version smaller?** The best proposals in this part were reduced before they were accepted: the relational fragment lost products and disjunction; the protocol claim lost its generality; the specialization feature was deferred rather than narrowed twice.

The tenth question is the one that distinguishes a language that lasts from a language that accumulates. Every proposal in Part XI is smaller than the version its author would have preferred, and each one is more likely to still be true in ten years because of it.

## M.6 The register after edition 12

This appendix registers the twelve proposals that became edition 3. Editions 4–12 are registered in **Appendix N.1**, and the checklist in M.5 is applied to the whole decade in **N.4** — including the three proposals that were deferred here (`CORPUS-REVIEW.md`): the lexical-orthogonality law, adopted as v4.0; the stage × locus × trust matrix, adopted as part of v11.0; and renaming the shipped unit a proof-carrying package, adopted with it.

The register therefore has two halves and one rule between them: a proposal is either in a register with a normative location and a conformance test, or it is not a proposal. Nothing is carried in a conversation.

## M.7 The register after edition 22

Editions 13–22 are registered in **Appendix O.2**, with their gate records and test obligations. The register now has three parts and one rule: a proposal is either in a register with a normative location and a conformance test, or it is not a proposal. P13 (`@witness`) is in it as a refusal, which is the first time the register has recorded a tabled proposal the process itself rejected.

**After the third decade.** Editions 23–32 add no proposal to this register, because they add no surface: their subject is the evidence procedure, and their records are in Appendix P rather than here. The register therefore closes at v22.0 with one addition of bookkeeping — three refusals, R18–R20, that are refusals *of the evidence decade itself*: coverage annotations in source, self-certified independence, and a manifest field carrying the gate profile. They belong to the same family as R12–R17, and for the same reason: this language declines to let an artefact say things about itself.

## M.8 The review round: proposals P13–P16

Registered by Part XVI and Appendix R. All four are **net-negative on surface** — each names what it deletes — which is what allows them to be scheduled under a moratorium that forbids growth. None is applied: they change the language, and the gate's exit condition is unmet.

### P13 — location-sensitive borrow checking

**Decision.** Replace Ch. 18's flow-insensitive borrow regions, and with them the borrow-widening exception, by a location-sensitive analysis: a borrow is live at a program point when some later use of it is reachable from that point.

**Normative text.** `live(ℓ, p)` holds when a use of `ℓ` is reachable from `p` without an intervening write to the borrowed place. A borrow whose live set is empty at `p` no longer conflicts at `p`. The exception clause of Ch. 18.3 ("a borrow may be widened to the enclosing block when the checker cannot decide liveness") is **withdrawn**, and no construct is added in its place.

**Enforcement.** A graded checker: the flow-insensitive analysis runs first and, on failure only, the location-sensitive one is attempted. Measured precedent: worst-case 2–3× compile time when the second analysis is unconditional (Rust's Polonius programme), which is why the grade is part of the proposal and not an optimisation.

**Migration.** Widening was *permissive*; removing it can only reject programs that previously passed by exception. Every such program is listed by the checker with its witness, and the migration note is that a rejection under P13 is a **correction**, not a regression: the old rule accepted it because the analysis could not decide, not because it was safe.

**Cost.** Two analyses, one of them expensive; and a decade of diagnostics written against the widening rule.

**Residual.** Location-sensitivity is still a *conservative* analysis: `live` is computed over the CFG, so two branches that cannot both execute still conflict. The residual is not removed, only shrunk, and S3's statement does not change.

**Reopening condition.** None needed — it is a proposal, not a refusal. It ships when: T3 acquires location-sensitive fixtures and the graded checker's cost is measured on the corpus rather than assumed.

### P14 — one freshness relation instead of three mechanisms

**Decision.** The v10.0 staleness policy, the v17.0 identity rule and the v19.0 descriptor expiry are three statements of one relation. They become one `freshness` relation with three points: `freshness(now, issued, bound)`, where `bound` is supplied by the policy, the identity, or the descriptor respectively.

**Normative text.** `on_stale` keeps its two values (`refuse`, `read_only`) and loses its identity variant (`degrade`, already withdrawn at R16); `expire` and `identity_window` are replaced by a single `within` key taking a duration, and the three call sites are distinguished by what supplies `bound`, not by three names.

**Enforcement.** One diagnostic family instead of three: `X-318` covers all three sites, and the message names which supplier produced the bound.

**Migration.** Every `on_stale`, `expire` and `identity_window` key in a descriptor rewrites to `within`, mechanically. Descriptors that set two of the three with different values are **refused** rather than merged, because the previous behaviour depended on evaluation order.

**Cost.** Two parameter keys deleted; three diagnostics collapsed into one, which is a loss of granularity for tooling that keyed on the distinction.

**Residual.** The three sites are genuinely different in *who decides* the bound. Nominal unification hides an institutional difference under a syntactic one, and §P.9 makes the book keep saying so.

**Reopening condition.** None: deletion proposals do not need one. It ships when the migration tool counts zero unmergeable descriptors across the corpus.

### P15 — evidence passing instead of effect annotation and reified handlers

**Decision.** Effects become row-polymorphic and inferred; handlers become evidence values passed down the call chain. The explicit `@effects` requirement is deleted, and the reified handler construct with it.

**Normative text.** A function's type carries an effect row. The row is *inferred*; an annotation is permitted and checked, never required. A handler is a record of evidence; `handle e with h` elaborates to passing `h` at the row position of `e`.

**Enforcement.** Effect inference must be structural: a row variable may appear only in tail position, or inference degrades to guessing. The rule is stated as a restriction on inference, not on the source.

**Migration.** Programs that annotate `@effects` keep working (annotations become checks); programs that reify handlers are rewritten by the compiler, and the rewrite is the observable difference in the diagnostic output.

**Cost.** Deletes one attribute and one construct; adds an inference restriction and makes handler **lifetime** the hard rule — the deep-handler problem Koka solves by evidence translation and that this book would inherit in full.

**Residual.** Sampling and shallow handlers are not covered. Inference can fail on rows that escape their scope, and the failure mode is a diagnostic that says "this row cannot be decided here", which is a worse message than an explicit annotation.

**Reopening condition.** None. It ships when T4's laws are re-run with rows, and the algebra's composition law holds in inference as well as in the annotation.

### P16 — provenance as a digest chain, not as ledger fields

**Decision.** The four bespoke evidence-ledger fields of v11.0 (`builder`, `inputs`, `attestation`, `transparency`) become one signed statement in the shape of an in-toto attestation with a SLSA v1 provenance predicate: builder identity, source revision, build parameters, and the output digest.

**Normative text.** A proof-carrying package carries `provenance` = a DSSE-wrapped, digest-addressed statement. The package digest is the statement's subject; the builder is named by identity, not by name and version string. Nothing in the source language changes — the statement lives in the artefact, so **this proposal adds no syntax at all**, which is what makes it the cheapest of the four.

**Enforcement.** Verification is a chain: package digest → statement digest → builder identity → transparency-log inclusion. A consumer that cannot follow the chain to a log entry treats the package as unattested, and `read_only` applies, as with any other failed freshness check (P14).

**Migration.** Four fields deleted, one added; every existing attestation is re-signed by the build platform, not by the author, because a statement signed by an author is exactly what R19 and R20 forbid.

**Cost.** The seller's build platform enters the trust story. A language that can say "this package was built by this platform from this revision" is making a claim about an institution, and the book's answer (§P.9, R19) is that it says so rather than pretending otherwise.

**Residual.** SLSA's own levels are about the *platform*, not the program: Build L3 says nothing about whether the code is correct, and a reader who conflates the two has been misled by a badge — which is why R20 stands and the package carries a hash, not a profile.

**Reopening condition.** None. It ships when a second party verifies a chain the book's own build did not produce — the first thing in this project that would satisfy C4 in any scope.
