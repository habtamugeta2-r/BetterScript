# Chapter 63. Editions ten to twelve: staleness, evidence, and the moratorium

The last three releases are where the decade pays out and where it stops. Edition 10 makes the freshness of evidence a declared product decision rather than an assumption. Edition 11 adopts the two proposals from the corpus review that had to wait for the artifact vocabulary, and gives the shipped unit a name that states its claim. Edition 12 adds nothing at all, and re-derives the whole ledger from the mechanisms that enforce it — which is the only way to find out whether the previous nine editions were telling the truth.

## 63.1 Edition 10 — staleness is a policy, not a hope

Editions 7 and 8 introduced checks that depend on *remote state*: is this principal still at that checkpoint, is this descriptor revoked, does the origin still speak my contract. Every such check has an age, and every runtime that ignores the age is asserting something it did not verify. Q17 asked what staleness is acceptable for identity and who decides. The question generalised immediately: it is the same question for revocation and for contracts, and answering it three different ways would be the "three implementations of one idea" failure this book keeps warning about.

**Decision.** Freshness is declared **once per product, per evidence class**, and every check that depends on remote state is attributed to a class. A check whose evidence is older than its class bound **fails closed** with a `Stale` error that names class and value; a product may declare a degraded behaviour instead, and that declaration is in the manifest where a reviewer can see it.

```bs
product Studio:
    staleness:
        identity:   7d          # checkpoint proofs for pinned principals
        revocation: 4h          # descriptor revocation lists
        contract:   0           # no cached negotiation; the origin decides

    on_stale:
        identity:   read_only   # show the data, refuse to write
        revocation: refuse      # a capability past its bound does not run
        contract:   refuse
```

**Normative text.** Appendix A.11 adds the `staleness:` and `on_stale:` blocks to the product declaration; Appendix C.2 adds `pinned_until` for individual values. Five rules:

1. **Every remote check belongs to a class.** Classes are `identity`, `revocation`, `contract`. A check that fits none is a compile error (`T-640`), because a check that cannot be classified cannot be bounded.
2. **The default is zero.** A product that does not declare a bound gets `0` for every class, which means *only fresh evidence is usable* — a slow but honest default. Non-zero bounds are opt-in and appear in the manifest.
3. **Failure is attributed and named.** `Stale { class, value, age, bound }`. A user-facing surface must be able to say "this grant was issued by a key we last verified four days ago, and this product accepts seven" — which is a sentence a support engineer can act on and a security reviewer can argue with.
4. **`pinned_until` bounds an individual value** independently of its class: a sealed archive record may carry `pinned_until: 2031-01-01`, after which the record is refused rather than silently served under a stale assumption.
5. **Degradation is declared, never inferred.** `on_stale` maps each class to `refuse`, `read_only`, or `degrade(feature)`, and the toolchain checks that a `degrade` target exists and does not itself depend on the stale class (a cycle check that has already caught one bug in the reference model, `X-830`).

**Guarantee S15 — Staleness bound.** *No runtime check relies on remote evidence older than its declared class bound; every refusal caused by age is attributable to a named class, a named value, and a declared bound that appears in the signed manifest.*

**Compatibility class: A + M.** New declarations, no changed semantics — a program with no `staleness:` block gets the zero bounds and refuses more than it used to. That is a behavioural change for programs that were silently accepting (for example) cached revocation lists, which is exactly the class of program the release exists for. `bs migrate --to edition 10` inserts the zero default plus a comment, and produces a diagnostic for every check site whose class it cannot infer; it does not invent a bound.

**Cost note.** Runtime: bounded, because a check is skipped only when the bound permits it. The real cost is *support*: a product will now tell a user "refused because stale", and the product must have a story for that. Artifact size: the policy is 30 bytes; the schema for `Stale` is shared. Diagnostics: `T-640`, `X-830`, `K-505` (declared bound is longer than the observed refresh interval — a warning that the bound cannot be met). Compile time: nil.

**Residual and Q23.** The residual is the one that decides whether this feature helps. A user who meets "refused because stale" three times learns to click through it, and a policy that trains users to ignore refusals has made the system *less* safe than the silent version. Edition 10 permits `read_only` and `degrade` precisely so that products have somewhere to go that is not "ignore the warning", and Q23 records what is still undecided: whether refusal or degradation is the correct default for an expired pin on a *read*, and who is entitled to choose — the product author, the operator who deployed it, or the data subject whose record it is. The book states the mechanism and declines to pretend the governance question is a language question.

## 63.2 Edition 11 — the matrix, and the package that carries its proofs

Two of the three proposals deferred in the corpus review arrive here, and they arrive together because each is unusable without the other. The **stage × locus × trust matrix** is a table of what is checked where; the **proof-carrying package** is the artifact that can be asked. A matrix with no artifact to consult is documentation; an artifact with no matrix is a manifest with opinions.

**The rename first, because it is a decision about words.** What editions 1–10 call the *artifact* becomes the **package**. The rename is not typography. `Artifact` says "this is a produced thing"; `package` says "this is a produced thing that carries what is known about it, and its claims are checkable at the point of use" — which is what S12's verification attribution already requires and what the manifest's `evidence:` ledger in this release formalises.

| Term | Before | From v11.0 |
| :--- | :--- | :--- |
| the shipped unit | artifact | **package** (a `package` is signed, versioned, and carries an evidence ledger) |
| its metadata | manifest | manifest (unchanged; the ledger lives *in* it) |
| an unverified build | marked `unverified` | **evidence class `assumed`**, stated per claim rather than per build |
| composition | not described | packages compose, and a composition's class is the join of its members' |

**The matrix.** Five stages, four loci, three trust classes: sixty cells, of which nineteen are inhabited. Appendix N.2 tabulates all sixty; the inhabited ones are what the toolchain must implement.

| Stage | Locus | Trust obtainable | What is checked | Evidence recorded | Claim permitted |
| :--- | :--- | :--- | :--- | :--- | :--- |
| authoring | any | assumed | nothing (source is a claim) | authorship, review trail | none |
| compile | origin | proven, validated | S1–S5, S9 locally | per-function evidence class (S12) | "this function's refinement was proved" |
| packaging | origin | proven | S8′, S11, S13, S14, S15 | evidence ledger; canonical forms; descriptor chains | "this package's claims are these classes" |
| activation | client, edge | proven | S8′′, S13, S16 | sequence, fingerprint, policy satisfaction | "this package is the one that was signed, and I can speak its contract" |
| use | client, edge, origin, replica | validated | S2 at boundaries, S10 at merge, S15 at every remote check | boundary verdicts, merge outcomes, `Stale` events | "the values I hold were checked where they entered" |

The interesting cells are the inhabited ones in the last three rows, and the *uninhabited* ones are the design: there is no cell in which a claim about a value's refinement is `proven` at `use`, because a value at use has been through a boundary; and there is no cell in which `assumed` evidence supports a *capability* claim, because S14 refuses it. The matrix is how the book's guarantee ledger stops being one page and becomes a table an auditor can walk.

**The evidence ledger and S16.** Every package states, per exported surface, the class of its evidence: `proven` (discharged by the solver), `validated` (checked at a boundary by generated code), `assumed` (neither). The ledger aggregates to percentages per package; a **composition takes the join of its members**, so a package built from a `proven` library and an `assumed` one is `assumed` for everything that flows through the second.

**Guarantee S16 — Evidence completeness.** *Every exported surface of a package carries an evidence class in the signed manifest; no claim in the manifest exceeds the weakest class among the surfaces it depends on; and no composition can raise its class without re-verification.*

**Refusal R10.** No package ships without evidence classes, and no class is raised by assertion. There is no `--trust-dependencies` flag, no "assume proven" annotation, and no path by which a downstream package can *improve* an upstream one's class. This is L4 applied at the artifact level: the release that adds the ability to compose also adds the refusal that keeps composition honest.

**Compatibility class: A + M.** Source is untouched. Artifacts must be rebuilt (a new manifest section), and the vocabulary changes everywhere: `bs` subcommands, diagnostics text and this book. That last one is a real cost and the reason the rename happens *once*, at the release where the ledger gives the word its meaning.

**Cost note.** Artifact size: the evidence ledger is 1–3% of a package, and the canonical forms from edition 6 are already there. Compile time: the aggregation is a walk over the export table. Gate cost: a CI check that composes packages must now compute the join, which turns "did the build pass" into "at what class did it pass". Diagnostics: `X-840` (manifest claims a class the ledger cannot support), `X-841` (composition class computed lower than declared), `P-118` (a package with no evidence ledger — refused at activation).

**Residual.** The join is *pessimistic and coarse*: one `assumed` initialiser poisons a large surface, and teams will respond by pushing `assumed` code behind a narrow boundary — which is the behaviour the ledger is trying to produce, but it will also produce pressure to relabel. Q24 records the two halves of what is undecided: whether a composition can ever be *re-verified* rather than merely joined, and — the same question in the large — what evidence would justify reopening the language's surface after R11.

## 63.3 Edition 12 — reconciliation, and the only normative act

Edition 12 adds no construct, no annotation and no guarantee. Its content is an audit: each of the sixteen guarantees is re-derived from the mechanism that enforces it, each of the eleven refusals is re-tested against the features it refuses, the migration ladder is walked in one pass from edition 2, and the cost table is restated as a single budget. Appendix N.3 is the reconciliation's output.

The audit found three things worth recording, because an audit that finds nothing was not an audit:

1. **S15 had a locus hole.** The staleness bound is declared per product and checked at the point of use, but the *edge* may have no audit sink (the constraint edition 9 named). The reconciliation does not add a feature to close it; it states the caveat in the guarantee's scope: S15 holds for checks whose evidence is reachable at the checking locus, and a product that cannot reach the revocation point at the edge must declare `revocation: 0` there. The ledger therefore goes from fifteen clean claims to fourteen clean claims and one claim with a stated condition — which is the correct direction for an audit.
2. **Two refusals were doing double duty.** R3 (arithmetic beyond difference logic) was silently also refusing a class of sized budgets that edition 5 made expressible. The reconciliation restated R3 in terms of the fragment, not arithmetic in general, and added the note to Appendix N.4.
3. **One migration was not total.** `bs migrate --to edition 6` can be run twice with different results if a stored fingerprint was written by a compiler of a *different* canon version — the tool re-derives from the current canonical form and the older record is unfalsifiable. The fix is a diagnostic (`C-503`), not a rewrite: the tool now refuses to migrate a store whose fingerprints it cannot attribute, and says which records stopped it. That is the one place in ten editions where "the tool is total" was false, and L3 is amended rather than quietly satisfied.

**Refusal R11 — the moratorium.** Within this book, the surface does not grow further. No construct, annotation, guarantee or diagnostic class is added after edition 12. The refusal is not a claim that the language is complete; it is the claim that a document that keeps adding cannot also keep auditing, and that the audit is what the twelfth edition is *for*.

**The exit condition.** In the spirit of L2, the moratorium is permitted only with a written condition that would reopen it, and Q24's second half states it: the surface may be reopened by evidence that (i) a conformance suite at v12.0 exists and passes for two independent implementations, (ii) the four open questions Q19, Q21, Q23 and Q24 have either closed or been refused with reasons, and (iii) a proposed addition names the guarantee it strengthens and the refusal it retires. Until all three hold, "we should add X" is answered by the register, not by argument. That is what it means for a language to have a *procedure* rather than a taste.

## 63.4 The ledger, final state

Sixteen guarantees. The primes mark the ones edition 3 narrowed or strengthened; the parenthetical stage is where the claim can be checked.

| # | Guarantee | Enforced by | Since |
| :--- | :--- | :--- | :--- |
| S1 | Type soundness | type checker | ed. 1 |
| S2 | Boundary soundness | refinements + generated validators | ed. 1 |
| S3 | Ownership soundness | borrow checker, linearity | ed. 1 |
| S4 | Effect soundness | effect rows + capability handlers | ed. 1 |
| S5′ | Information-flow soundness (confidentiality **and** integrity, directional declassification) | flow checker over the product lattice | ed. 3, extended ed. 9 |
| S6′ | Protocol safety **within a declared fragment**, to `checked_depth` | session-type projection + fragment check | ed. 3 |
| S7′ | Placement soundness (tier decisions checked; no secret computed outside its trust domain) | partition + tier analysis | ed. 3 |
| S8′′ | Artifact integrity → **package integrity**: sequence, floor, contract fingerprint, evidence ledger | activation verifier | ed. 3, extended ed. 11 |
| S9′ | Reactive consistency across tiers | epoch pinning + tier-invariance tests | ed. 3 |
| S10 | Merge convergence | CRDT types + conformance suite | ed. 1 |
| S11 | Cost soundness (validators bounded or `BudgetExceeded`) | cost algebra + fuel counter | ed. 3 |
| S12 | Verification attribution (per-function evidence class) | compile-time analysis, signed into the package | ed. 3 |
| S13 | **Canonical identity** (equal fingerprints iff byte-equal canonical forms; no cross-version comparison) | canonical-form function, `canon_version`, `bs fingerprint --explain` | ed. 6 |
| S14 | **Delegation reach** (every capability traces to a signed root within depth and freshness) | descriptor chains, quorum roots, revocation points | ed. 8 |
| S15 | **Staleness bound** (no check relies on evidence older than its class bound; refusals attributed) | `staleness:` policy, `Stale` errors, manifest budget | ed. 10 |
| S16 | **Evidence completeness** (every exported surface carries a class; compositions join downward) | evidence ledger, activation check, `bs evidence` | ed. 11 |

And the refusals, which are the other half of the ledger:

| # | Refused | Why | Since |
| :--- | :--- | :--- | :--- |
| R1 | ambient capability grants | authority must have a written source | ed. 3 |
| R2 | locale-implicit sorting | "sorted" without a collation is not a claim | ed. 3 |
| R3 | arithmetic beyond difference logic (restated at v12.0 in terms of the fragment) | solver cost is unbounded outside it | ed. 3 |
| R4 | generalisation of the protocol claim | a claim outside the fragment would be sometimes false | ed. 3 |
| R5 | sizes inferred from the payload | that is the decoder vulnerability, restated | ed. 5 |
| R6 | cross-canon fingerprint comparison or "fuzzy" equality | a false compatible is corruption | ed. 6 |
| R7 | self-declared authority, local roots, TOFU for roots | a root that can be invented is not a root | ed. 8 |
| R8 | silent sandbox-side declassification | a disclosure nobody recorded is a disclosure nobody reviewed | ed. 9 |
| R9 | "assume fresh" defaults | a zero-cost check is a check that does not happen | ed. 10 |
| R10 | packages without evidence classes; classes raised by assertion | composition must not launder trust | ed. 11 |
| R11 | further surface growth within this book | a document that adds cannot also audit | ed. 12 |

Sixteen and eleven. The surface grew by nine constructs and ten annotations (six attributes, four declaration keys) across nine editions; the ledger grew by four guarantees and seven refusals, and the ratio between those numbers is the entire argument for having written the decade as one part.
