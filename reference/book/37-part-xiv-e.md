# Chapter 74. Edition thirty-two: the audit

Every decade in this book ends with an edition that adds nothing and audits everything — v12.0 (§63.4), v22.0 (Part XIII). The third decade's audit has an unusual result to report: **it produced no language change whatsoever**, which was the design, and its own ledger got worse.

## 74.1 What the decade added

| Artefact | Count at v22.0 | Count at v32.0 | Kind |
| :--- | ---: | ---: | :--- |
| Productions, types, statements, annotations | — | **0 added** | the moratorium held |
| Diagnostics | 41 | **41** | no new family, no new code |
| Invariants | 15 | **15** | none weakened, none added |
| Guarantees | 16 | **16** | same claims, now with rungs |
| Refusals | 17 | **20** | R18, R19, R20 |
| Open questions | 27 | **33** | 6 asked, 2 closed, **4 open** |
| Normative formats | 0 | **3** | fixture, witness, disclosure form |
| Fixtures in the corpus | 0 | **119** | of which 4 came from disagreements |
| Classes executed | 3 | **7** | T1–T7 |
| Guarantees at E4 | 0 | **0** | no second author |

The last row is the decade. Ten editions, three normative formats, a hundred and nineteen fixtures, and the clause that decides everything — two independent implementations in agreement — is exactly where it was.

## 74.2 What it cost

Three costs, stated plainly.

**Nothing a user can write.** A decade of a language specification in which no program changes is, from the outside, a decade of inactivity. The decade's defence is that the alternative was a moratorium violation, and that the moratorium exists because surface without evidence is the failure mode this whole book is about. That defence is correct and it is not comforting.

**Four open questions instead of three.** The decade asked six questions and closed two. The evidence decade's exchange rate — six asked, two closed, four open — is worse than the second decade's (six asked, six closed) and worse than the third edition's (twelve asked, ten closed). Specifying evidence turned out to expose institutional questions the language cannot answer: who pays, who certifies, what to do with an unexecutable class, what to do when a vendor contributes a fixture that accuses a customer. A book that hid this would look more finished and would be less useful.

**A corpus that can demote its own author.** Condition C3 (a guarantee drops to partial when an unresolved disagreement is filed against its fixtures) means anyone with a minimal reproducer and a grievance can move a number. That is a cost and it is also the only mechanism in the book that makes the profile answerable to someone other than the person who computed it.

## 74.3 The idea tabled at v32.0

Part XIII ended by tabling `@witness` and refusing it. The third decade has an equivalent, and it is refused for the same reason: it would let the artefact speak about itself.

> **Tabled and refused (R20).** An `evidence` manifest field, in which a package declares the gate profile it was built under — which classes it passes, which rungs its guarantees reached, which corpus hash it was checked against. It is the natural thing to want: a deployment that could refuse a package whose profile is stale, without asking anyone.

It fails on the second decade's own rule. A profile is a claim about a tuple, computed from outside the thing measured; a package that carries its profile is carrying an assertion, and the first institution to trust that assertion has re-created the problem the field was meant to solve. The refusal is not technical — the field would work — it is structural: **the artefact may not be its own witness.** What survives is weaker and correct: a package may carry the *hash* of the profile it was checked against, and a deployment may refuse a hash it has never seen. The hash is not a claim; it is an address. A consumer who wants the claim looks it up.

This is the third time in three decades that the design's best idea was an annotation that would have made the artefact self-describing: `@verify` (accepted, but with a trust ledger kept outside it), `@witness` (tabled), `evidence` (tabled). The pattern is now itself a finding, and it belongs in the ledger of §74.5 rather than in the design.

## 74.4 The profile at v32.0, in full

```
document 32.0 · corpus sha256:0e6c…f31a · 119 fixtures · 7/10 classes executed
guarantees: E4 0 · E3 7 · E2 6 · E1 3 · covered 0
refusals 20 · open questions 33 (4 open) · invariants 15 · diagnostics 41
implementation: none — §64.6 survives this rebuild as it survived the last two
```

That block is the decade's deliverable. It is also, deliberately, a *bad* result: a language with three published editions, twenty-two specified editions and seven executed test classes has still not been verified by anyone but its author, and the arithmetic now says so in a form that cannot be read as encouragement.

## 74.5 Why this is the last edition in this book

§69.7 said the second decade was the last, and then explained that the work remaining was a conformance report rather than more editions. This part is not a counter-example; it is the demonstration. Thirty-two editions have produced a document whose own arithmetic says it is unverified, and the three things that would change that number are all outside a specification: **a second author** (Q33: who pays), **an implementation of T8–T10** (artefacts: a signed package, a partition, a type derivation), and **an institution willing to certify independence** (Q26, closed by refusal).

*Part XV continues from exactly this sentence: with surface still forbidden and the report still unwritten, the next decade does the one thing left that a document can do alone — it proves a fragment (§75).*

There is nothing left for this book to add. What remains is the report the gate was always waiting for, with a different author and a different kind of evidence, and the honest end of a specification is where it hands over.
