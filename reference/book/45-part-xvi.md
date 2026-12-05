# Part XVI — The outside view: a review round, not a release

*A review round. It produces proposals, refusals and one new executable class; it ships no edition, adds no production, and changes no clause of the language. Document version stays 42.0.*

Forty-two editions of BetterScript were designed from the inside: a problem, a rule, an argument, a cost, a residual. That method has a systematic blind spot, and the moratorium is what makes it visible. A language that cannot grow cannot be tested against the ideas the rest of the field is using, so this part does the opposite of what the previous fifteen did: it starts from **outside** — from programming-language research, from compiler engineering, from systems and security practice — and asks of each idea not *"is it good?"* but *"what would it delete?"*

The question is deliberately hostile, and it is the only one a closed design should ask. Every good idea in the literature arrives with a cost that its own community already knows; importing it means importing the cost. What a language under a moratorium needs is ideas whose cost is smaller than the surface they remove.

# Chapter 80. The outside view: sixteen imports, and what they delete

## 80.1 The method: three filters, one rule

Sixteen ideas were reviewed. Each was put through the same three filters, in this order, because the order is the argument.

**Filter 1 — the compounding filter.** Does the idea remove at least as much surface as it adds? This is §60.3's compounding rule turned on the outside world: a change earns its place by deleting something. An idea that adds a construct and removes nothing may still be right, but it cannot be *imported* by a language that has promised not to grow.

**Filter 2 — the evidence filter.** Can the idea be evidenced at a rung of the ladder (§70.3)? A refinement that no class can execute and no theorem can cover is a claim the book would have to state without support, which is the one thing this book has spent four decades learning not to do.

**Filter 3 — the invariant filter.** Does it conflict with invariants 1–15, the sixteen guarantees, or a standing refusal? Several excellent ideas fail here, and their failure is informative: it means the conflict is already load-bearing elsewhere.

**The one-in-one-out rule** governs whatever passes. A proposal may ship only if it names what it deletes, in the currency of Appendix C: attributes, keys, productions, or clauses. "Simplifies the model" is not a currency. A deleted attribute is.

| Verdict | Count | Meaning |
| :--- | ---: | :--- |
| **Proposal** (net-negative surface) | 4 | may be scheduled; three delete keys or constructs, one deletes an exception |
| **Refused** (conflicts with a standing claim) | 5 | R23–R27, each with the clause it would break |
| **Deferred with a closing condition** | 7 | worth doing, cannot be evidenced yet, condition written down |
| **Imported already** | 1 | session types: BetterScript has them; the *literature* version adds nothing |

Four of sixteen is a low yield and the honest number. A review that adopts most of what it reads has not read carefully — it has read admiringly.

## 80.2 What the review found about this book

Three findings, and the third is the useful one.

**Finding 1 — the expensive mistakes were all additions.** Reading the forty-two editions against the outside view, the pattern is unmistakable: the parts that have aged worst are the ones that added a construct to solve a local problem (`@witness`, the `evidence` manifest field, the three separate staleness mechanisms). The parts that have aged best are the ones that deleted something or made an existing claim checkable (K7, A.8.1, the fixture formats). §80.4's one-in-one-out rule is a generalisation of an observation the book could have made at edition twelve.

**Finding 2 — most external ideas are *implementation* ideas wearing language clothes.** Perceus, evidence passing, CompCert's translation validation, Iris: each is a way to build or verify a compiler, not a way to specify a language. Their place in a specification is as *obligations on implementations*, and this book has exactly one place for those — the test classes — which means most of what looks like a language improvement is actually a new class, and classes are the one currency the book can always afford.

**Finding 3 — the attribute table had rotted, and nothing could see it.** That is not a comment on the outside view; it is what the outside view produced. Building the census that §80.4 requires found **20 of 48 attributes with no traceable chapter**: entries whose effect column cited nothing at all, plus one row that packed two attributes into a single cell. Traceability (Appendix J) claimed section-by-section coverage, and the claim was false for two fifths of the language's own vocabulary. **F5**, found by a machine, in the first minute of a check nobody had thought to write.

## 80.3 The four proposals

They are written in full in **Appendix M.8** — normative text, enforcement, migration, cost, residual — because that is the form this book uses for things it has not shipped. In one table:

| # | From | What it deletes | What it gives | Cost |
| :--- | :--- | :--- | :--- | :--- |
| **P13** | Rust's Polonius programme (location-sensitive borrow checking) | the borrow-widening exception in Ch. 18 | precision: borrows end where they are last used, not at the end of the block | a graded checker, because worst-case analysis was measured at 2–3× |
| **P14** | the normalisation principle (one mechanism, not three) | two of three staleness mechanisms; two parameter keys | one `freshness` relation with three points, instead of a policy, an identity rule and an expiry rule | a migration that rewrites every `on_stale` key |
| **P15** | Koka's evidence passing and row-polymorphic effects | the explicit effect annotation requirement and the reified handler construct | effect inference that is structural, and handlers that are values | handler lifetime rules become the hard part |
| **P16** | SLSA v1 / in-toto / Sigstore practice | four bespoke evidence-ledger fields | provenance as a digest chain that a third party can verify without this book | the seller's build platform becomes part of the trust story |

Every one of the four is net-negative on surface, which is why they are proposals rather than refusals — and none is applied, because applying any of them changes the language, and the moratorium's exit condition is a conjunction that remains unmet (C4: no second author, twelve classes, eight executed).

## 80.4 The rule this round leaves behind

> **The one-in-one-out rule (R.6).** No proposal may add surface without naming what it deletes, in the currency of Appendix C. A clause that adds an attribute, a parameter key or a production MUST name the attribute, key or production it removes, or be refused on sight.

And the census that enforces it, because a rule without an instrument is a preference. **T13** parses Appendix C out of the assembled book, checks that every attribute cites a chapter that exists, and fails if the count of attributes or parameter keys exceeds the declared budget in `conformance/surface_budget.json`. It decides no guarantee — it is the first class whose subject is the *document* rather than the language — and it is the cheapest class in the book: one second, no models, no corpus. It already paid for itself in Finding 3.

## 80.5 What this part does not claim

It does not claim the four proposals are right; it claims they are *scheduled*, with costs and residuals, which is all a proposal can be. It does not claim the five refusals are permanent — every refusal in this book carries its reopening condition. And it does not claim that reading the field has made the language better: the language is exactly where it was at v42.0, the gate is exactly where it was, and the only thing that changed is that the book can now see its own vocabulary growing.
