# Chapter 59. The third edition: what changes, what it costs, what it opens

## 59.1 The bundle

The twelve proposals do not ship separately. A language whose users must track five independent migration waves is a language whose users stop upgrading, and the point of closing questions is to make the answer stable. They therefore ship as **Edition 3**, with one migration tool, one window, and one ledger.

| # | Proposal | Closes | Class | Enforced by |
| :--- | :--- | :--- | :--- | :--- |
| P1 | Tier-pinned epochs | Q1 | A | epoch vectors, `@fresh` checks, tier-invariance tests |
| P2 | Contract fingerprints | Q2 | M | canonical surface hash, negotiation, compat shell |
| P3 | Difference-logic relations | Q3 | A | Bellman–Ford over the constraint graph, witnesses |
| P4 | Integrity axis | Q4 | M | product lattice, promotion via registered sanitizers |
| P5 | Capability descriptors | Q5 | A | signed descriptors, verifier, manifest `requires` |
| P6 | Key event logs | Q6 | M | pre-rotation commitments, `Pinned<Principal>`, checkpoints |
| P7 | Sealed specialization | Q7 | — | **deferred**: condition stated in §56.2 |
| P8 | Monotone aggregates | Q8 | A (M for `@nonmonotone` budgets) | semilattice check, DRed support index, budget |
| P9 | Typed catalogues | Q9 | M | catalogue declarations, CLDR completeness, explicit collation |
| P10 | `@verify` + trust ledger | Q10 | A | strict scopes, manifest exemptions, per-function ledger |
| P11 | Protocol fragments | Q11 | A | fragment check, per-session verdict, strict-product refusal |
| P12 | Enforced validator cost | Q12 | A (M when mandatory) | cost algebra, static bound, fuel counter |

Ten of twelve accepted: five additive, five migration. One deferred with its condition written. One half-accepted, half-refused (Q8). Three refusals recorded alongside (R1–R3, Appendix M).

That is a *smaller* change to the source language than it looks. Only two proposals touch syntax that existing code contains — P4, which changes what a boundary `str` means, and P9, which removes `str` ordering. Everything else adds declarations and annotations that existing programs do not have. A language that improves by adding is easy; the two migration items are the ones that need the tooling, and they are the two that remove the most bugs.

## 59.2 The migration tool

`bs migrate --to edition 3` applies a set of rewrites that is **total**: for every affected program it either produces a compiling program or a diagnostic naming the decision the programmer must make. The rewrites:

| Proposal | What the tool does | What it cannot decide |
| :--- | :--- | :--- |
| P2 | writes `contract_fingerprint`, `downgrade_floor`; drops load-time hashing | which floor to choose — a release policy |
| P4 | inserts `validate`/`sanitize` at boundaries where a validation already ran; annotates the promotion | whether a value should be `Trusted`; that needs evidence |
| P6 | derives genesis events from per-key DIDs; rewrites audit records to `Pinned<Principal>` | which records were meant to be "whoever holds it now" |
| P9 | extracts literal strings into catalogue declarations; inserts `Collation.codepoint` at `str` orderings | the message text, the plural boundaries, the intended sort order |
| P12 | inserts `cost:` budgets computed from the static bound | whether the budget is a product requirement |

The pattern in the right-hand column is the one worth noticing: the tool does everything mechanical and nothing judgemental, and every judgement it cannot make becomes a diagnostic rather than a default. A migration tool that guesses is a migration tool that silently rewrites semantics — the failure mode of every large-scale codemod.

Two flags exist and both are honest about their cost:

- `--edition 2` keeps the old semantics for one further release. The artifact is marked `unverified` in its ledger (§59.3), and the mark is visible to any consumer that checks.
- `--lenient-integrity` and `--allow-unsigned-capability` disable P4 and P5 respectively. Both produce `unverified` artifacts. A team that needs to ship today can ship today; it cannot ship *and* claim the guarantee.

## 59.3 The guarantee ledger, revised

Chapter 53.1 states ten guarantees. An edition that changes the type system, the runtime, and the artifact format must revise the ledger, and the revision has two directions: **strengthened** and **narrowed**. Both are honest; only silence is not.

| # | Guarantee | Edition 3 status |
| :--- | :--- | :--- |
| S1 | Type soundness | unchanged |
| S2 | Boundary soundness | unchanged; P12 adds a bound on the *cost* of the check that establishes it |
| S3 | Ownership soundness | unchanged |
| S4 | Effect soundness | unchanged; P5 extends the capability set, not the rule |
| S5 | Information-flow soundness | **strengthened → S5′**: confidentiality *and* integrity; declassification is directional; validation promotes integrity through registered sanitizers only |
| S6 | Protocol safety | **narrowed → S6′**: claimed for sessions inside a declared fragment, to `checked_depth`; `unchecked` sessions make no claim and strict products refuse them |
| S7 | Placement soundness | **strengthened → S7′**: `@tier` and hoisting decisions are checked; a secret may not be computed outside its declared trust domain |
| S8 | Artifact integrity | **strengthened → S8′**: activation requires sequence ≥ `downgrade_floor` and a compatible contract fingerprint, not merely a monotone sequence |
| S9 | Reactive consistency | **strengthened → S9′**: holds across tiers via epoch pinning; tested by tier invariance |
| S10 | Merge convergence | unchanged |
| **S11** | **Cost soundness** | *new*: a validator either completes within its declared budget or returns `BudgetExceeded`; no validator performs unbounded work at a trust boundary |
| **S12** | **Verification attribution** | *new*: every exported function's evidence class (`proven`/`validated`/`assumed`) is recorded in the signed artifact and aggregated in the manifest |

The narrowing is the one to defend, because narrowing is what organisations resist. S6 was previously stated without a fragment qualifier, which meant an implementation could satisfy it only by being more conservative than the specification, or by claiming something it had not checked. Being explicit converts a claim that was *sometimes false* into a claim that is *always true and sometimes inapplicable* — and the manifest tells you which sessions are in which category, per build.

The two new guarantees are new in kind: S11 bounds work, S12 bounds evidence. Both exist because a guarantee about a *system* that does not bound work or attribute evidence is a guarantee about a program that has never been attacked.

## 59.4 New questions opened

Every closure opens something, and a document that hides this is doing exactly what §53.3 warns against. Six follow directly from this part:

13. **Descriptor signing authority.** Who may sign capability descriptors, and can a vendor key be delegated and revoked? (§55.1)
14. **Declassification at tier boundaries.** Is an audited declassification the right abstraction for "the edge saw the secret instead of you"? (§57.1)
15. **Canonical form stability.** The contract fingerprint depends on a normative canonicalisation that must be specified and versioned with the language. (§57.2)
16. **Sized budgets.** A budget that bounds work proportional to input size needs the size in the type; is a `Size` index worth it, and at which boundary? (§56.4, §57.3)
17. **Offline identity staleness.** A replica pinned to a checkpoint cannot verify later rotations; what staleness is acceptable for identity, and who decides? (§55.2)
18. **Pinned identities in data contracts.** If `Pinned<Principal>` is a value, schema evolution must handle log truncation and checkpoint movement. (§55.2, Chapter 37)

Six new items against twelve closed ones is roughly the exchange rate a serious language should expect. All six are closed in Part XII — Q13 by v8.0, Q14 by v9.0, Q15 by v6.0, Q16 by v5.0, Q17 by v10.0, Q18 by v7.0 — and the closure of those opens Q19–Q24 (§64.5), which is the same exchange rate one decade later. The register does not shrink to zero; it stays *maintained*, with each item carrying a route to closure — which is the property §53.3 actually asked for.

## 59.5 What did not change

The fourteen invariants are untouched. Not one of the twelve proposals weakens an invariant; three clarify what an invariant means in a case it did not previously cover (P1 for 14, P3 for 2, P11 for 8), which is a different act from weakening. The distinction matters, because the invariant review is the only thing standing between a language with a thesis and a language with a feature list.

Four things are refused, and refusals are results:

- **R1 — ambient capability grants.** No syntax, no default, no escape. If a platform needs a new authority, it needs a signed descriptor that names its source. (§55.1)
- **R2 — locale-implicit sorting.** No default ordering on `str`, no ambient locale. (§58.6)
- **R3 — arithmetic beyond difference logic.** No variable products, no three-variable sums without a literal, no disjunctive relations in refinements. (§56.1)
- **R4 — generalization of the protocol claim.** No statement about deadlock freedom outside the declared fragment, however strong the underlying theory. (§57.4)

## 59.6 What "improving the language" actually means

The proposals in this part add, in total, four constructs and six annotations. They remove two defaults. They narrow one published guarantee and strengthen six. They state four refusals and open six new questions.

That is what improvement looks like at this stage of a language's life, and it is not what the word usually suggests. Nothing here makes BetterScript more enjoyable to type. What it does is make more of the language's claims *checkable*: authority has a written source, identity has a written history, trust has written evidence, cost has a bound, freshness has a type, translations have a shape, and the places where the compiler cannot deliver say so in the artifact rather than in a footnote.

A language improves, in the end, the way a specification improves: by turning its open questions into normative text, its overclaims into narrow true ones, and its tempting additions into written refusals. The alternative — growing the surface faster than the checks — is how languages that were once worth taking seriously become languages that are merely popular.
