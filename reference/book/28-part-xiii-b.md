# Chapter 66. Editions fourteen to sixteen: three questions closed by saying no

The first three substantive releases of the second decade all close an open question with a refusal, which is the cheapest thing a language can do and the hardest thing to do honestly. Each one was tempting to answer with a mechanism, and each mechanism turned out to be a way of hiding the same problem one layer deeper.

## 66.1 Edition 14 — Q19: semantic canonicalisation, refused

**The question.** S13 says two descriptions have equal fingerprints if and only if their canonical forms are byte-identical. That is checkable, and it has a cost the ledger states: two descriptions that differ in a way no compiled program can observe — a redundant refinement the solver already implies, two spellings of one row, a default that is written twice — get different fingerprints and are declared incompatible. A false incompatible blocks a deploy. So: should canonicalisation be *semantic*, comparing descriptions up to behavioural equivalence?

**Why the obvious answer is wrong.** Deciding that two refinement predicates are equivalent is deciding satisfiability of their difference — which is inside the fragment (that part is fine, P3 made it decidable) — but deciding equivalence of two *types* means deciding equivalence of their generated validators, their wire encodings and their label sets, and the third of those is a lattice join, not a formula. Outside the fragment, it is the solver's own undecidable core arriving in the build system. A canonicalisation that runs a solver is a canonicalisation whose output depends on a timeout, and a fingerprint that depends on a timeout is not an identity.

**Decision.** Semantic canonicalisation is refused (**R12**). The false-incompatible problem is instead **measured and budgeted**, per release, against a declared corpus.

```text
incompat_budget: 0.5%        # policy key: share of declared-compatible pairs
                             # whose fingerprints disagree across one release
contract_corpus: own + std/contracts/corpus
```

**Normative text.** Appendix C.3 adds the two policy keys. Three rules:

1. **The rate is measured, never estimated.** On every release, for every pair of contracts the product declares compatible (the `compat` window, §37.7), the toolchain compares fingerprints of the previous and current canonical forms. Disagreement is a false incompatible and is counted. Estimated rates are not accepted: an unmeasured budget is a wish.
2. **Exceeding the budget fails the release** (`C-504`), and the failure names the pairs. The remedy is not a tolerance setting; it is either a change to the source (make the two descriptions identical) or a **canonical-form amendment** — a numbered change to K1–K6 with its own migration, reviewed like any other.
3. **A corpus too small to be a sample is itself a failure** (`C-506`). Below twenty distinct pairs, the measured rate is not evidence, and the tool says so rather than printing `0.0%`.

**Mechanism.** Previous canonical forms are retained per release (they are the input to the comparison); the corpus is the product's own contract history plus a shared corpus in the standard library; the comparison runs as a gate in CI, not as a warning.

**Cost note.** Storage: the retained canonical forms are 4–9% of an artifact per release kept, which for a ten-release window is comparable to the artifacts themselves. CI time: the pairwise comparison is small (contracts per product number in the tens, not thousands). Diagnostics: `C-504`, `C-506`.

**Residual, stated where the claim is made.** A rate is not a bound. A product with three contracts gets no information from a 0.5% budget — three pairs cannot produce a rate between 0 and 33%. Small products therefore inherit the guarantee S13 as *unqualified* and the budget as *inapplicable*, and the qualification is recorded in the manifest rather than in a footnote. This is the first of the decade's two qualifications (§69.5).

**Why the refusal and not the feature.** Because every plausible implementation of semantic canonicalisation ends in one of three places: a solver in the build (non-deterministic identity), a normal form that is "close enough" (which is R6, already refused), or a hand-maintained equivalence table (which is a second source of truth, refused as D17 refused `@version`). The false-incompatible rate is the honest price of an identity that anyone can check, and pricing it is better than pretending it is zero.

## 66.2 Edition 15 — Q20: proof retention belongs to the writer

**The question.** Edition 7 made `Pinned<Principal>` mandatory in stored contracts and gave each pin a checkpoint proof and a declared floor. Q20 asked the operational half: who retains those proofs, for how long, and who is liable when an offline replica's proof is older than the floor?

**Why this is not a language question, and why the language still has to answer it.** Retention is an obligation between parties, and a language cannot enforce a contract. But it can do two things it had not done: **record** who was obliged and for how long, and **refuse** to pretend the obligation was met.

**Decision.** The retention obligation belongs to the party that **wrote** the pinned value — never to a verifier. A verifier that cannot obtain a proof refuses (S15 already demands it) and the refusal is *attributed to the absent obligation*, not to the reader's staleness policy. Products declare a retention window; the writer's build embeds a commitment in the package.

```text
retain:
    identity: 10y            # policy key: the writer's retention commitment
    revocation: 2y
```

**Normative text.** Appendix C.3 adds `retain:`. Three rules and one refusal:

1. **A commitment is part of the package.** `retention_commitment { class, until }` is signed into the package that writes the value; a pin written by a package with no commitment is refused at write time (`X-824`).
2. **A verifier never inherits the burden.** No configuration makes a verifier responsible for proofs it did not write, and no cache makes an absent proof present. **R13**.
3. **A retention window shorter than a floor is a broken promise, caught at build time** (`X-823`): if a type carries `@checkpoint_floor(7)` and the product declares `retain.identity: 2y`, the build fails. This is the same shape as `X-821` one release earlier, moved from the store to the operator.
4. **The liability rule is stated, not enforced.** The language can say who was obliged and until when, and can emit that sentence in the `Stale` refusal — *"this grant's checkpoint proof was required to be retained until 2031-01-01 by the issuing principal's package; it is absent"* — and it cannot make anyone retain anything. The residual is that the sentence is the entire enforcement.

**Mechanism.** The `retain:` policy, the commitment in the signed package, the floor-versus-window check, and the attribution string in `Stale`. Diagnostics: `X-823`, `X-824`, and the refusal `R13`.

**Cost note.** Storage is the operator's, and it is the largest per-value cost in the whole book: ten years of checkpoint proofs, for every pinned principal in every archived record. That number belongs in a capacity plan, not in a feature list, and stating it is the reason this release is a policy rather than a mechanism. Compile time: nil. Artifact size: 60 bytes per commitment.

**Residual.** Two failures remain available and unaddressed: an operator who retains proofs and loses the *key* that signs them, and an archive whose retention outlives the organisation that promised it. Both are ordinary institutional mortality; neither is a language property, and this book's habit is to name them rather than to imply a fix.

## 66.3 Edition 16 — Q21: a bounded decode is atomic, and "partial" is not a type

**The question.** Edition 5 bounded every boundary type by a declared size and refused to read a size from the payload. That left a question the release explicitly did not answer: what happens when the declared maximum and the observed stream disagree **in the middle** — a frame header that promises 10 000 entries when 200 arrive, a chunked body that ends early. A half-materialised value is a value whose refinement was never checked, and the tempting answer — return it with a flag — is the origin of a whole family of defects.

**Decision.** **The decode is the transaction.** A boundary decoder is all-or-nothing: it either produces the complete value or it refuses, returns no value, and reports the offset at which it stopped. Streaming exists only at the *frame* level, where each frame is itself atomic.

```bs
# atomic by construction: no partial value can reach program code
fn read_block(frame: Frame<Bytes<65536>>) -> Result<Block, DecodeError>:

# streaming is per frame, and each frame is all-or-nothing
fn blocks(stream: Stream<Frame<Block>>) -> Stream<Result<Block, DecodeError>>:
```

**Normative text.** Three rules, no new syntax:

1. **Validate, then materialise.** Generated decoders run in two phases: the first consumes the declared bounds and validates them against the actual bytes; the second builds the value. A failure in phase one leaves no constructed value, and the type system guarantees it (`Result<T, _>` is the only boundary return form, as Chapter 14 already required).
2. **The remainder is returned, not consumed silently.** A refused decode reports `{ offset, expected, observed }` so a framing layer can resynchronise or close. A decoder that consumes past the failure point is non-conforming.
3. **No lenient mode.** **R14**: no configuration, annotation or flag makes a decoder return a partial value, and "partial" does not appear as a type constructor anywhere in Appendix A. A streaming form that exposed partially-filled values would be a streaming form that exposes values of refined types that were never validated — S2 forbids it, and the refusal is simply S2's consequence written down.

**Mechanism.** The two-phase decoder shape is generated, so conformance is structural; the failure is tested by the **prefix corpus** — every prefix of every valid payload in the suite must produce either the full value (only at full length) or a refusal with a correct offset. That test is T2's new case (§68.3), and it is the cheapest high-value test in the book: it catches truncation, over-read, and optimistic-parsing bugs in one sweep.

**Cost note.** Runtime memory: validate-then-materialise holds a buffer of the *declared maximum*, not the actual size, which is why edition 5's maxima have to be honest rather than generous — a 1 MiB default on a 4 KiB field costs 256× the memory of a correct declaration. This is the first place where two releases of different decades bind each other, and it is worth recording as evidence that batching the first decade did not make its parts independent. Diagnostics: `C-505` (a decoder able to yield a partial value — reachable only from an external implementation, so it is a conformance code rather than a compiler one).

**Residual.** Atomicity buys safety with a memory floor, and a product that genuinely streams 400 MiB cannot pay it frame-by-frame unless the frame size is small. That is a real limitation, stated: the frame must be sized by the product's largest *unit of meaning*, not by its largest payload.

## 66.4 What three refusals cost

Nothing, in the currency the first decade spent. No program changes shape; no artifact grows except by commitments; two policy keys appear and two diagnostics that were already implied become named. The three questions leave the open list, and the ledger's only movement is the qualification on S13.

That is the pattern for this whole decade, and it is worth naming before the reader meets it four more times: **a refusal costs the language nothing and costs its users a capability they thought they were owed.** Every one of the three refusals in this chapter will be unpopular with someone: the team that wants a fuzzy fingerprint to unblock a deploy, the operator who wants the reader to be responsible for proofs, the implementer who wants to stream a partial object into a form and fill it in later. Each of them is answered by the same sentence, in three different keys — the mechanism that would satisfy you makes a claim that cannot be checked, checked.
