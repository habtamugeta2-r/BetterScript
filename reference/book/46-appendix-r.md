# Appendix R. The comparative review: sixteen imports, and what they cost

The register for Part XVI. Every idea reviewed, the mechanism it actually brings, the verdict, and the clause it collides with — so that a reader who disagrees can disagree with a row rather than with an impression.

## R.1 How to read a verdict

**Proposal** means it passed the compounding, evidence and invariant filters; the full text is in M.8. **Refused** means it breaks a standing claim, and the clause is named. **Deferred** means it is worth doing and cannot be evidenced yet; the closing condition is written down and is the only thing that will move it. A deferred idea is not a rejected idea, and the difference is the condition.

## R.2 The sixteen

| # | Source | The mechanism, not the slogan | What it would fix here | Cost | Verdict |
| ---: | :--- | :--- | :--- | :--- | :--- |
| 1 | Rust's Polonius programme (Rust blog, Aug 2026): a *location-sensitive*, flow-sensitive borrow analysis, enabled on nightly after years of being blocked on compile time; worst case 2–3× | borrows end where last used, per program point, rather than at the end of the block | the borrow-widening exception in Ch. 18 — the clause that exists only because the analysis is flow-insensitive | compile time, and a *graded* checker to contain it | **Proposal P13** |
| 2 | Tree Borrows (Villani, Hostert, Dreyer, Jung, 2024): an aliasing model for *unsafe* code, replacing Stacked Borrows | a tree of permissions per allocation, so interior pointers stay valid under sibling mutation | nothing: BetterScript has no `unsafe` | an entire model for a mode the language does not have | **Refused R23** |
| 3 | Koka (Leijen, 2014; Reinking et al., *Perceus*, PLDI 2021): row-polymorphic effect types with **evidence passing**, handlers as values | effects are rows, handlers are evidence records passed down the call chain | the explicit `@effects` requirement and the reified handler construct (Ch. 19–20) | handler lifetime becomes the hard rule; inference must be structural or it is unusable | **Proposal P15** |
| 4 | Perceus (same paper): garbage-free reference counting with reuse, soundness and garbage-freedom proved in a linear resource calculus | RC without a collector, with in-place reuse of uniquely owned values | nothing in the *language*: it is an implementation strategy for a runtime this book does not have | adopting it would replace the ownership guarantee (S3) with a proof about a collector | **Deferred** — condition: a runtime profile that adopts RC must publish an S3-scope argument |
| 5 | Unison (content-addressed code): names are hashes of definitions; renames are free, and dependencies are immutable | identity by content, not by path and version | the `@version`-shaped problems the book refused at D17, at module granularity | conflicts with S13, which hashes *contracts*; whole-module hashing changes what a fingerprint means | **Deferred** — condition: K7's canonical form extended to module scope, or not at all |
| 6 | The WebAssembly Component Model (interface types, capability-based instantiation) | a binary interface language with explicit capability handles | the interop boundary's wire contracts (Ch. 51), which are specified in prose | a second interface language to maintain alongside the type system | **Deferred** — condition: T2 covers the wire types the component model would replace |
| 7 | CHERI (capability hardware): capabilities as unforgeable tagged pointers | hardware-enforced bounds and rights, in the machine | the runtime's capability enforcement (Ch. 45) could become a hardware claim | a runtime claim with no evidence and no artefact scope | **Deferred** — condition: an `artefact`-scope class that can be executed |
| 8 | Pony (reference capabilities: `iso`, `trn`, `ref`, `val`, `box`) | a *different* alias discipline, six capabilities instead of ownership plus borrows | nothing: it would replace Ch. 18's model | conflicts with the ownership invariant and with S3's statement | **Refused R24** |
| 9 | Iris (separation logic, MoSeL): resource algebras and invariants for verifying concurrent programs | a logic in which the ownership claim could be *proved* rather than modelled | the gap R22 named: ownership has no kernel evidence | a linear kernel plus a resource logic is a decade of its own, and the fragment stops being auditable in an afternoon | **Deferred** — condition: a linear kernel whose substitution lemma is checked first |
| 10 | LiquidHaskell / refinement-type practice: Horn-clause constraints and predicate abstraction | the *solver architecture* behind refinements | the validator cost bound (P11) is currently a promise, not an architecture | a solver is a separate claim with its own evidence; the book cannot state its cost | **Deferred** — condition: T9 executes, since S12 is about attribution of verification |
| 11 | Gradual typing (Siek & Taha, 2006): the unknown type and runtime casts | a boundary that is checked at runtime, per value | nothing the boundary wants: S2 is all-or-nothing by design | reintroduces runtime type errors at exactly the boundary the language exists to close, and voids S2's claim | **Refused R25** |
| 12 | Session types (Honda, Yoshida, Carbone; multiparty projection) | projection algorithms from a global protocol to local types | Ch. 38 has session types; the *multiparty projection* literature would strengthen projection beyond the declared fragment | S6' is at E2 because no run has projected a protocol; better algorithms do not move it | **Deferred** — condition: T7 projects one real protocol end to end |
| 13 | CRDT rich text (Peritext, Litt et al. 2022) and intent preservation | interleaving and intent-preservation properties that merge registers do not have | Ch. 36's merge registers make a *convergence* claim and no *intent* claim | intent preservation is a new guarantee, and new guarantees are surface | **Deferred** — condition: S10 reaches E3, which needs a replica to converge in a run |
| 14 | CompCert (translation validation): verify the compiler's output rather than the compiler | a checker that validates each translation step, so the trusted base is small | the elaboration seam (Ch. 78) — this is the *only* idea in the review that targets it directly | requires an elaborator, i.e. an implementation, which §64.6 forbids | **Deferred** — condition: T12 becomes executable by a third party |
| 15 | SLSA v1, in-toto statements, Sigstore transparency logs | provenance as a signed, digest-addressed statement with levels (Build L1–L3: provenance exists → signed by a hosted platform → hardened, isolated, isolated signing material) | the four bespoke evidence-ledger fields of v11.0, and the trust question the book cannot answer alone | the seller's build platform enters the trust story, which is a claim about an institution | **Proposal P16** |
| 16 | The "lightweight formal methods" practice line (TLA+ specifications of protocols; AWS's experience reports) | specify the protocol, model-check the specification, not the code | the *protocol* layer (Ch. 38, 43) has a specification and no model | model checking needs a finite abstraction the book has not defined | **Deferred** — condition: a finite-state projection of the session-type fragment |

**Already imported, no action:** session types themselves (row 12's subject, not its literature), typed identifiers, linear resources, information-flow labels, CRDT registers, Datalog with stratification. Finding the field already contains them was the review's main comfort.

## R.3 The four proposals, in one line each

- **P13** deletes an *exception*: borrow widening. It is the only proposal whose deletion is a clause rather than a name, and the only one whose cost has been measured by someone else (2–3× worst case) — hence graded activation.
- **P14** deletes *two mechanisms and two keys*: three staleness rules become one `freshness` relation with three points. It imports no idea from outside; it applies the normalisation principle the outside view keeps insisting on.
- **P15** deletes *a requirement and a construct*: explicit effect annotation and the reified handler, replaced by rows and evidence. It is the largest of the four in effect and the one whose migration is longest.
- **P16** deletes *four fields* and adds no syntax: the evidence ledger becomes an in-toto-shaped statement, verifiable by somebody who has never read this book.

## R.4 The five refusals

| Id | Refused | Because it breaks |
| :--- | :--- | :--- |
| **R23** | an aliasing model for unsafe code (Tree Borrows or Stacked Borrows) | there is no `unsafe` in BetterScript; a model for a mode that does not exist is surface with no subject |
| **R24** | reference capabilities as an alternative alias discipline (Pony) | the ownership invariant of Ch. 18 and S3; two alias disciplines in one language is zero alias disciplines |
| **R25** | gradual typing at the boundary | S2's claim, which is that the boundary is checked or refused — a runtime cast is a third outcome that the guarantee does not admit |
| **R26** | "copy what Rust does" as a *method* (adopting mechanisms because a mature language has them) | §60.3's compounding rule: a mechanism imported without its refusals imports a culture, not a rule |
| **R27** | automatic derivation of the elaboration obligation from the type relation | the seam (Ch. 78): deriving `⟦·⟧` from the typing rules is a research programme, and stating it as a rule would move T12 from *unexecuted* to *falsely satisfied* |

**R26 is the review's own guard rail**, and the one worth reading twice. The first version of this appendix had eleven proposals, most of them "Rust does X, so should we". Nine of them were deleted in the second pass, and the ones that survived are the ones whose deletion could be named in Appendix C's currency.

## R.5 Deferred items and the six questions they open

Deferral is cheap to write and expensive to mean, so each row in R.2 with a condition also carries a question where the condition is genuinely open:

| # | Question | Status |
| :--- | :--- | :--- |
| Q39 | may a fingerprint be defined over a whole module rather than a contract (Unison-style content addressing)? | **closed at review** — no, until K7's canonical form is defined at module scope; deferred with that condition |
| Q40 | is the component model's interface language a *wire contract* the book should adopt, or a competing type system? | **closed at review** — a wire contract, adoptable only when T2 covers its types |
| Q41 | can a hardware capability claim (CHERI) ever be evidenced by this book's classes? | **open** — it needs an `artefact`-scope class, and the artefact is a machine |
| Q42 | does intent preservation (Peritext) deserve to be a seventeenth guarantee, S17? | **open** — it is a real property that convergence does not imply, and adding it lengthens the gate again |
| Q43 | who validates an elaboration — the seller, the buyer, or a third party (CompCert's model)? | **open** — T12 exists and nobody may execute it |
| Q44 | does provenance belong in the *package* at all, or is SLSA right that it belongs to the build platform and the package only cites it? | **open** — the same question R20 answered for the gate profile, one layer down |

Four open, two closed. The review's exchange rate — sixteen ideas read, four proposals, five refusals, **four new open questions** — is the price of looking outward, and it is stated here rather than in a summary.

## R.6 The one-in-one-out rule, and the census that enforces it

**Normative text (document 42.0, effective for every future proposal).** A proposal that adds an attribute, a parameter key, or a production MUST name what it removes, in the same currency. A proposal that removes more than it adds is *net-negative* and may be scheduled without a gate record. A proposal that adds more than it removes may not be scheduled at all until the moratorium lifts (C1–C4).

**T13 — the surface census.** `conformance/t13_census.py` reads Appendix C out of the assembled `BOOK.md`, verifies that every attribute cites a chapter that exists, and fails if the number of attributes or of distinct parameter keys exceeds `conformance/surface_budget.json`. First run: **48 attributes, 42 keys, 20 defects** — nineteen attributes with no citation and one row packing two attributes into a cell. All twenty were fixed in the document (F5), the budget was declared at the corrected count, and the class now fails only if the vocabulary grows or a citation dangles.

The census decides no guarantee and is honest about it: it cannot see a construct added to a chapter without an attribute, it cannot judge whether a name is well chosen, and it does not apply any proposal's promised reduction. It is a tripwire, not a proof — which is exactly what a language under a self-imposed moratorium needs, because the failure it guards against is *inattention*, and inattention is the one defect no model can catch.

## R.7 What the review does not license

It does not license importing a mechanism because a mature language has it (R26). It does not license treating a deferred idea as approved: seven rows in R.2 are deferred, and none of them is closer to shipping than it was before the review. And it does not license the belief that reading is designing — the only deliverable the review produced that a machine can check is the census, and the only one that changes the language is a proposal set that has not been scheduled.

## R.8 The ledger of questions, reconciled

Part XVI asked four questions and closed two, which makes a natural moment to recount the whole
register. The recount is not a formality: the number of open questions is quoted in the front
matter, in five registers, in the repository's own summaries and in the conformance report, and it
has been quoted wrongly at least once — by this appendix, in its first draft, for reasons set out
in **R.8.1**.

The register cannot be read off a single table, because a question's status is recorded wherever
it was decided: a status column here, a "closed by refusal" sentence there, a per-decade ledger row
somewhere else. The only way to a number is to follow the chain.

| Register | Asked | Open | What changed |
| :--- | ---: | ---: | :--- |
| At v22.0 (Part XIII) | 27 | 3 — Q25, Q26, Q27 | the second decade's ledger |
| At v27.0 (Part XIV) | 27 | 2 — Q25, Q27 | **Q26** closed by refusal (**R19**): the document can say what independence is; nothing in it can certify one |
| At v32.0 (Appendix P.7) | 33 | 4 — Q25, Q27, Q32, Q33 | **Q29** closed; **Q32** and **Q33** opened by the evidence decade |
| At v42.0 (Part XV, Ch. 79.2) | 38 | 6 — Q25, Q27, Q32, Q33, **Q37**, **Q38** | five asked, three closed (Q34, Q35, Q36), two opened |
| At v42.0 (Part XVI, R.5) | **44** | **10** — Q25, Q27, Q32, Q33, Q37, Q38, **Q41–Q44** | six asked, two closed on arrival (Q39, Q40), four opened |

Two editions later **Q37 closed by dissolution** — T12 is not a class after Part XVII, so "who may
check it" has no subject — and the decade opened Q45–Q54, six of which it answered on arrival. The
register therefore reads **54 asked, 13 open** at 52.0, and the reconciliation lives in **Appendix
S.6.2** rather than here: R.8 is the ledger as the review round left it, and a ledger that was right
at 42.0 stays right about 42.0.


**So the ledger at the end of Part XVI is 44 questions asked and 10 open**, and the ten are:

> Q25 pinned authorities and revocation in a partition · Q27 whether the conformance claims are
> falsifiable without an implementation · Q32 whether a witness may be a vendor's · Q33 what a
> vendor may contribute, and who validates it · Q37 who may check T12 · Q38 whether kernel results
> transfer to a surface language at all · Q41 whether a hardware capability claim can be evidenced
> by this book's classes · Q42 whether intent preservation deserves to be a seventeenth guarantee
> (S17) · Q43 who validates an elaboration · Q44 whether provenance belongs in the package at all.

Every one of them is an open question with a stated reason, in R.5 or in the chapter that opened
it. None is closed by being listed.

### R.8.1 The recount that was wrong, and why it is recorded here

The first version of this appendix — written minutes earlier, in the same pass that produced this
one — said **seven open** and **seven "with no status recorded anywhere"**. That was wrong. It is
kept in the record because the mechanism was instructive and because a document that deletes its
own mistakes cannot be audited.

The error was mechanical. A script scanned the register for rows whose status cell begins with
**open**, and counted seven. It missed three things:

1. **Q32 and Q33 are open, and their status lives in a per-decade ledger** (Appendix P.7's "33, 4
   open"), not in a status column.
2. **Q37 is open, and its status is a sentence** — "**Open.** The class is specified and nobody may
   execute it" — inside Ch. 76's discussion of T12.
3. **Q38 is open, and its status is a *kind* column** reading "open question" — the very column
   that the earlier recount suspected of causing a miscount. It was not causing one. It was
   telling the truth in a column that happened to be the only place the truth was written.

The lesson is not "check the register". It is the one this book keeps relearning: **a count is a
claim, and a claim needs a witness.** The witness here is the chain in the table above, register by
register, each step naming what closed and what opened. A number that cannot be reproduced that way
is a rumour, whichever direction it points — including when the rumour is "the documented number is
too high".

What it costs: nothing in the language. The guarantees (S1–S16), the refusals (R1–R27), the
proposals (P1–P5, P13–P16) and the invariants (I1–I15) are untouched, and no claim in the book was
derived from the miscount. What it buys is a register that a reader can check in five lines, and a
standing instruction for the next edition that is bookkeeping rather than design: **the status of
every question belongs in one table, in one place.** That is not a language change, so §64.6 does
not forbid it; it is the kind of defect that T13 exists to find in other people's documents.
