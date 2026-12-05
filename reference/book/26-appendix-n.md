# Appendix N. Release register, editions 4–12

The machine-readable half of Part XII: the nine releases as a register, the stage × locus × trust matrix in full, the reconciliation output, the refusal register, and the profile an implementation must satisfy to call itself v12.0.

## N.1 The register

Each release states what it adds, where the normative text lives, the conformance tests it contributes, and its migration class. Class is Chapter 54's: **A** additive, **M** migration, **N** none.

| Release | Adds | Normative text | Conformance tests added | Class |
| :--- | :--- | :--- | :--- | :--- |
| **v4.0** | law L1 (leading-token injectivity); canonical form prints discriminating tokens | A.11, B.1 | grammar-injectivity; formatter wrap-placement | A |
| **v5.0** | `Size` index on boundary types; `cost:` expressions over sizes; `@budget(size)`; `limits:` manifest block | A.11, C.2, F.7 | size fixpoint; unbounded-boundary rejection (`T-617`); bounded decode against a hostile corpus | A + M |
| **v6.0** | `canon_version`; canonical-form rules K1–K6; `bs fingerprint --explain` | A.11, C.2, F.7 | cross-implementation canonical agreement; no cross-version comparison (`C-501`) | M |
| **v7.0** | `Pinned<Principal>`; `@checkpoint_floor`; retention rules | A.11, C.2, F.7 | pin canonicalisation (K5); floor-versus-history-limit check (`X-821`); truncation → incompatible read | M |
| **v8.0** | `@authority`; descriptor chains; quorum roots; revocation points; expiry | A.11, C.2, D.2, F.7 | chain verification; depth bound; expired descriptor; quorum transition | A + M |
| **v9.0** | `declassify at tier(t)`; `Saw(at:)`; `@edge_disclosure` manifest policy | A.11, C.2, F.7 | no policy → refusal (`C-510`); laundering refusal (`C-511`); edge-sink absence | A |
| **v10.0** | `staleness:` and `on_stale:` blocks; `pinned_until`; `Stale` errors | A.11, C.2, F.7 | zero-default refusal; attribution of `Stale`; `degrade` cycle check (`X-830`) | A + M |
| **v11.0** | evidence ledger; `package` as the shipped unit; stage × locus × trust matrix; composition join | A.11, C.2, F.7, N.2 | ledger completeness (`P-118`); join correctness (`X-841`); class-inflation refusal (`X-840`) | A + M |
| **v12.0** | nothing; the reconciliation, `bs audit --to edition 12`, `C-503` | N.3, N.4 | attribution refusal on unattributable stores (`C-503`) | N |

Constructs added: **nine** (`Pinned<T>`, `Size` index, `cost:` expressions, `declassify at tier`, `staleness:`, `on_stale:`, evidence ledger, `package` vocabulary, `Saw(at:)` record form). Annotations added: **ten** — six attributes (`@budget`, `@checkpoint_floor`, `@authority`, `@edge_disclosure`, `@pinned_until`, `@evidence`) and four declaration keys (`limits:`, `canon_version:`, `staleness:`, `on_stale:`), listed in Appendix C.2. Diagnostics added: **twenty-five**, in existing families only (no new family in ten editions, which is a consequence of L1 working).

## N.2 The stage × locus × trust matrix

Five stages × four loci × three trust classes = sixty cells; nineteen inhabited. `P` = `proven`, `V` = `validated`, `A` = `assumed`, `—` = not obtainable at that locus and stage. Stage names are the v11.0 vocabulary; the L numerals are the ledger's.

| Stage | Locus | P | V | A | What is checked here |
| :--- | :--- | :-: | :-: | :-: | :--- |
| authoring | client | — | — | ● | nothing; authorship and review trail only |
| authoring | edge | — | — | ● | nothing |
| authoring | origin | — | — | ● | nothing (source is a claim) |
| authoring | replica | — | — | ● | nothing |
| compile | origin | ● | ● | ● | S1–S5′, S9′, S11, S12, S13 locally |
| compile | client | — | — | ● | not a compilation locus under the product model (Ch. 2, D12) |
| compile | edge | — | — | ● | same |
| compile | replica | — | — | ● | same |
| packaging | origin | ● | ● | ● | S8′′ inputs, S11, S13, S14, S15 budgets, S16 ledger |
| packaging | client | — | — | ● | packaging is central (invariant 13) |
| packaging | edge | — | — | ● | same |
| packaging | replica | — | — | ● | same |
| activation | client | ● | ● | — | S8′′, S13, S14 (chain), S16 (ledger) |
| activation | edge | ● | ● | — | as client, plus the edge's own policy satisfaction |
| activation | origin | ● | ● | — | service-side activation, contract negotiation |
| activation | replica | — | ● | ● | sequence and fingerprint; no capability chain (a replica holds no capabilities) |
| use | client | — | ● | ● | S2 at boundaries, S10 at merge, S15 at remote checks |
| use | edge | — | ● | ● | as client, plus S5′ disclosures at the edge (v9.0) |
| use | origin | — | ● | ● | as client, plus S7′ placement enforcement |
| use | replica | — | ● | ● | S10, S15 for identity evidence |

Three properties of the table are the whole point of it.

**No `P` at `use`.** A value at use has crossed a boundary; its refinement is `validated`, never `proven`, unless it was produced in the same compilation unit and never left it — which the matrix excludes by construction, because a value that never left is not "at use" in the distributed sense.

**No `A` at `activation`.** A package that cannot state its evidence class is not activated (`R10`, `P-118`). This is the cell where the rename from *artifact* to *package* does its work: the unit cannot be shipped without the thing that makes the claim checkable.

**One deliberately empty row set.** Compilation happens at the origin and nowhere else, which is invariant 13 (server-produced delivery) restated as a coordinate. A build that compiles at the client is not a v12.0 build, whatever it prints.

## N.3 Reconciliation output, edition 12

The audit re-derived every guarantee from its mechanism and paired it with the conformance layer that tests it. The third column is where an implementer's evidence comes from; the fourth is the caveat the audit either confirmed or added.

| # | Mechanism | Conformance layer (Ch. 53 §53.6) | Caveat after audit |
| :--- | :--- | :--- | :--- |
| S1 | type checker | Types | none |
| S2 | refinements + generated validators | Types, Product | cost of the check bounded by S11 |
| S3 | borrow checker, linearity | Ownership | none |
| S4 | effect rows + handlers | Effects | extended by S14 for vendor capabilities |
| S5′ | flow checker over the product lattice | Flow | side channels unchanged (Ch. 17 §17.5) |
| S6′ | projection + fragment check | Distribution | claim holds to `checked_depth` only |
| S7′ | partition + tier analysis | Product | none |
| S8′′ | activation verifier | Product | now covers the evidence ledger |
| S9′ | epoch pinning + tier invariance | Reactivity | none |
| S10 | CRDT types + adversarial delivery | Distribution | standard types only |
| S11 | cost algebra + fuel counter | Product, Performance | budgets are declared, not discovered |
| S12 | compile-time analysis, signed | Product | per function, aggregated per surface |
| S13 | canonical-form function + `canon_version` | Distribution (cross-implementation) | **false incompatibles remain** (Q19) |
| S14 | descriptor chains, quorum, revocation | Product | **partition hole**: revocation latency (Q22) |
| S15 | `staleness:` policy, `Stale`, manifest budget | Product | **added caveat**: holds where the evidence is reachable at the checking locus; an edge with no revocation endpoint must declare `revocation: 0` there |
| S16 | evidence ledger, activation check | Product | join is pessimistic and coarse (Q24a) |

Two refusals were also restated by the audit: **R3** now refuses arithmetic outside the difference-logic fragment rather than "arithmetic in refinements" generally, because edition 5 made sized budgets expressible inside the fragment; and **R6** now explicitly refuses cross-`canon_version` comparison *and* fuzzy digests, because the two are the same proposition stated politely.

## N.4 The review checklist, as applied

Appendix M.5's checklist, answered for the decade as a whole rather than per proposal. This is the form a reviewer should demand of any future leap.

| Checklist item | The decade's answer |
| :--- | :--- |
| Decision stated? | nine, one per release, in §60.3's ledger |
| Normative text? | A.11, C.2, D.2, F.7, N.1–N.3 |
| Mechanism named? | N.3, second column, per guarantee |
| Compatibility class? | N.1, last column, plus the ladder in §64.2 |
| Cost note? | §64.1, with the "budgets not measurements" caveat in §64.6 |
| Residual, against a named adversary? | §61.2 (hostile input), §61.3 (Q19), §62.1 (Q20), §62.2 (partition), §62.3 (side channels), §63.1 (Q23), §63.2 (Q24a) |
| Invariant log? | §64.3: none weakened, five clarified, one added (15) |
| Refusal register? | R5–R11, §63.4 |
| Open questions with routes? | Q19–Q24, §64.5 |
| What it does not fix? | §64.6, four items, first one being "there is no implementation" |

## N.5 The v12.0 conformance profile

"We support edition 12" is a claim, and like every other claim in this book it needs a form in which it can be false. An implementation claims v12.0 only if all eleven hold:

1. The grammar passes the leading-token injectivity check (**v4.0**).
2. Every boundary type is finitely sized, and no decoder reads a size from the payload (**v5.0**, R5).
3. Two independent implementations agree on the canonical form of every type in Appendix J's index, and cross-`canon_version` comparison is refused (**v6.0**, S13, R6).
4. Pinned principals store `(did, checkpoint, proof)`, and a truncation above a declared floor produces an incompatible read (**v7.0**).
5. Capability descriptors verify to a pinned root within the declared depth, with expiry and a checked revocation point (**v8.0**, S14, R7).
6. Tier declassifications emit `Saw(at:)` records at the tier performing them, and a declassification without a manifest policy is refused (**v9.0**, R8).
7. A product with no `staleness:` block refuses on any aged evidence; a product with one attributes every `Stale` refusal (**v10.0**, S15, R9).
8. Packages carry an evidence ledger, activation refuses a package without one, and a composition's class is the join (**v11.0**, S16, R10).
9. The reconciliation audit runs and prints the ledger without editing it (**v12.0**).
10. The migration tool is total from edition 2, with the `C-503` attribution refusal as its single documented exception (§63.3).
11. No construct, annotation, guarantee or diagnostic family exists that is not in Appendix N.1 (**R11**).

Part XIII extends this profile to fourteen points in **O.5**, and adds the obligation to publish a test profile. An implementation that satisfies 1–11 but has run none of T1–T10 should describe itself as `v20-partial` and list the guarantees it therefore does not claim.

An implementation that satisfies 1–8 and skips 9 has built editions 4 through 11 and should say so. An implementation that satisfies 9 and 10 but not 5 has built a language that *claims* S14 and does not enforce it, which is the failure this whole appendix exists to make visible — and the one failure mode Chapter 1 named as the reason the book was written.
