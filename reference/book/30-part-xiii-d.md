# Chapter 68. Edition twenty: the conformance suite stops being an outline

Chapter 53 §53.6 listed ten layers of conformance testing in a table, called them "the spec" in §53.5, and left it there. Every part since has leaned on that sentence — S11 "is checkable", S13 "is checked by cross-implementation agreement", §64.6 warns that the matrix is an argument. Edition 20 is where the leaning stops.

It adds no syntax, no annotation, no guarantee. It adds **obligations with pass criteria**, which is the only kind of thing a moratorium leaves available and the only kind of thing that makes a ledger mean anything.

## 68.1 A test class is a definition of failure

The reason specifications drift is not laziness; it is that prose has no adversary. A paragraph says "validators are bounded"; an implementation that is bounded in the happy case and unbounded on a nested structure satisfies the paragraph to its author's eye and violates it in fact.

A **test class** removes that freedom by stating, in advance and in public, three things: the *claim* it covers, the *criterion* that decides pass, and the *witness* a failure produces. The third is the one that is usually omitted, and it is the one that matters. A failing test without a witness produces an argument; a failing test with a witness produces a fix. So the rule for all ten classes is:

> **A test that cannot produce a witness on failure is not a test.** It is a smoke alarm with no address.

## 68.2 The ten classes

Pass criteria are stated against an implementation, not against a program: a program may fail a test because it is wrong, and that is the point — the suite is applied to the *compiler and runtime*, whose job is to reject or refuse correctly.

| Class | Covers | Pass criterion | Witness on failure |
| :--- | :--- | :--- | :--- |
| **T1** Lexical & layout | A.1–A.9, A.11 productions; the leading-token table | Every grammar in the corpus parses to the same tree in an independent parser; every ambiguity resolves as A.8 states; the leading-token table is injective (`L-104` never fires on the shipped grammar) | source span, expected production, observed leading pair |
| **T2** Types | S1, S2, S11, S13 (boundary half); sizes, refinements, atomic decode | Sound programs type-check; every unsound program in the negative corpus is rejected *with the right code*; every prefix of every payload in the corpus is either refused or complete with a correct offset | input bytes or source span, expected code, observed behaviour, offset |
| **T3** Ownership | S3 | No program in the positive corpus is rejected; every aliasing, use-after-move and linearity case in the negative corpus is rejected; linearity holds on **every** exit path, including handlers | path trace and the binding that was violated |
| **T4** Effects | S4, S14 | Declared rows are supersets of transitive use; every capability in use traces to a signed root within depth and freshness; a denied handler has no reachable operation | the effect row, the transitive witness, the untraced descriptor |
| **T5** Flow | S5′, the trust axis | No `Secret` reaches a sink above its label without a declassification record; every disclosure record names tier, principal and reason; promotion across the trust axis requires a registered sanitizer | source-to-sink path, the label pair, the missing record |
| **T6** Reactivity | S9′ | Tier-invariance: an observer never sees a mixture of pre- and post-commit state; recomputation happens iff a dependency's committed value changed, for exact-equality types; epoch pinning holds across a tier split | the two committed values and the observer invocation that saw both |
| **T7** Distribution | S6′, S10, S13 (identity half) | Convergence under adversarial delivery for the standard CRDTs; sessions outside the fragment are refused by strict products; two independent canonicalisations agree byte-for-byte, and cross-`canon_version` comparison is refused | the delivery order, the divergent states, or the two canonical forms |
| **T8** View & style | Chapter 32/34 rules | Accessibility checks fire on the negative corpus; keyed reconciliation is stable; style resolution order is deterministic | the element path and the violated rule |
| **T9** Product | S7′, S8′′, S15, S16 | Partition correctness; secret taint; manifest verification; anti-rollback; every `Stale` refusal attributed to class and value; every package carries an evidence ledger and every composition's class is the join or a declared re-verification | the manifest, the ledger, the unattributed refusal |
| **T10** Metatheory | S1–S4 jointly | The interpreter and the optimizing compiler agree on every program in the suite, positive and negative | the program, the two outputs, the first divergent step |

T10 is the deepest class and the least negotiable. It is the only practical defence against optimizer-introduced unsoundness, and it is why §53.6 said the reference interpreter must be built first. Edition 21 makes that interpreter a specified artifact rather than an implicit hope.

## 68.3 The witness requirement, applied

Three examples of what the requirement changes, because a rule that only appears in a table is a rule nobody uses:

- **T2's prefix corpus** is the exploit-shaped half of Q21. For a payload of *n* bytes, it feeds all *n* prefixes and asserts that each one either yields the complete value (only the full one can) or a refusal with the exact offset. Before edition 20 the requirement was prose — "decode is atomic" — and the only way to test it was to think of a truncation. Now the test is mechanical, and a decoder that over-reads by one byte fails with a witness: `prefix 4095 of 4096 → accepted`.
- **T3's exit paths** are where linearity actually breaks: `return` inside a handler, a `?` propagating through a `result` arm, an early exit from a loop. The class requires the path trace, so a failure is not "linearity is broken" but "`Guard` leaked on the path `match → Err → ?` at line 214".
- **T9's attribution** is the one that keeps edition 10 honest. A `Stale` refusal that does not name class, value, age and bound is a failure with a witness consisting of the refusal's own text — which is the cheapest possible witness and therefore the one most likely to be collected in practice.

## 68.4 The negative corpus, and the ladder reused

The suite needs a population of *wrong* programs, and the book already built one. Chapter 3.16's correctness ladder lists eighteen defect classes with the mechanism that eliminates each and the stage at which elimination happens. Edition 20 adopts that ladder as the **negative corpus**: each class becomes at least one test case in the class that should catch it.

| # | Defect class (§3.16) | Caught by | Stage | Test class |
| :--- | :--- | :--- | :--- | :--- |
| N1 | unreadable syntax | parser | parse | T1 |
| N2 | type or dimensional mismatch | type checker | compile | T2 |
| N3 | provable range violation | solver | compile | T2 |
| N4 | external range violation | generated validator | every boundary | T2 |
| N5 | aliasing / use after move | borrow checker | compile | T3 |
| N6 | asset duplication | linearity | compile | T3 |
| N7 | ambient authority | effect rows | compile | T4 |
| N8 | secret → public sink | flow checker | compile | T5 |
| N9 | undisclosed disclosure | audit records | call site, run time | T5 |
| N10 | protocol deadlock | session projection | compile | T7 |
| N11 | wrong placement / tier | partition analysis | compile | T9 |
| N12 | tampered artifact | activation verifier | activation | T9 |
| N13 | torn observer read | commit discipline | commit | T6 |
| N14 | replica divergence | CRDT types | merge | T7 |
| N15 | schema drift (declared peer) | fingerprint negotiation | compile | T7 |
| N16 | schema drift (undeclared) | boundary rejection | boundary | T2 |
| N17 | malformed model output | decoding by construction | boundary | T2 |
| N18 | weak-tier invariant | tier analysis | compile | T9 |

Nobody had to invent a corpus. The ladder was written in Chapter 3 as an argument about *what a language can eliminate*; it turns out to be a test plan, because a list of defect classes organised by the mechanism that stops them is exactly a list of tests organised by the class that runs them. That is the second time this book has discovered that its prose was a specification (the first was §3.16's own origin in the corpus review), and it is worth noticing as a property of the method: **argue in the shape you would test.**

## 68.5 Profiles: what a claim's status means now

With ten classes defined, an implementation states which it passes. A **conformance profile** is that statement, and it changes what the ledger's rows mean:

| Profile | Passing classes | What its ledger says |
| :--- | :--- | :--- |
| `v12` | T1–T9 attempted, T10 optional | the first-decade claims, *untested in the metatheory* |
| `v20` | T1–T10, all cases | every claim in S1–S16 has a test that covers it |
| `v20-partial` | a declared subset | the claims covered by the classes it passes, and **no others** |

The third row is the important one, and it is a refusal in effect: there is no profile that passes T1–T9 and claims T10's guarantees, because T10 is what makes S1–S4 claims about a *compiler* rather than about an interpreter. A partial profile must publish its uncovered guarantees next to its conformance statement — `P-120` if the manifest claims a guarantee whose covering class is not in the profile.

**The ledger gains a column, not a row.** Every guarantee now carries the class that decides it: S1–S4 → T2/T3/T4 with T10; S5′ → T5; S6′ → T7; S7′ → T9; S8′′ → T9; S9′ → T6; S10 → T7; S11 → T2; S12 → T9; S13 → T7; S14 → T4; S15 → T9; S16 → T9. §69.5 shows the finished table.

## 68.6 What the suite costs

Nothing in compile time, artifact size or runtime, which is why it is a `test obligation` release under G1d rather than a feature: it costs **someone else's work**. The estimates that belong on the record:

| Item | Scale | Note |
| :--- | :--- | :--- |
| Positive corpus | ~1 200 programs | assembled from the book's listings plus the case study |
| Negative corpus | 18 classes, ~3 cases each | the ladder, §3.16 |
| Prefix corpus | ~40 payloads × ~1 000 prefixes | mechanical, cheap to generate |
| Cross-implementation canonical agreement | every type in Appendix J.3's index | the only test that cannot pass by one compiler agreeing with itself |
| Differential corpus (T10) | the positive corpus plus the negative one | each program run twice, compared step by step |

The last row is the one to hold the design to. A suite that can be passed by a single implementation reading its own output is a suite that tests nothing, and T7's canonical agreement and T10's differential comparison are the two places where the suite insists on a second opinion. Edition 21 specifies what that second opinion is.
