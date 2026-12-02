# What the corpus drafts contain, and what was taken from them

A reading of the four overlapping specification drafts supplied on 2 December 2026 — presented as a `v6.0 → v7.0 → v8.0` lineage, then as a merged, version-free rewrite (three copies of which appear in the corpus, differing from one another) — against the book as it stands at **document v2.0**.

The purpose of this note is not to reconcile the numbering. It is to answer one question: **what in that corpus is worth having, and what in it is wrong?**

Short answer: the corpus and the book describe the *same* language. Roughly nine tenths of the corpus is already normative in these 59 chapters, usually in more detail. Of the remaining tenth, five items are genuinely valuable, two of them are now in the book, three are recorded as proposals, and about a dozen defects in the corpus should never be copied anywhere.

---

## 1. Concept inventory: where each idea already lives

Every row below is a construct or framing that the corpus presents as new. "Book" names the chapter where the book already treats it as normative — that is the evidence that the corpus is a parallel lineage, not a superset.

| Corpus concept | Book location | Verdict |
| :--- | :--- | :--- |
| `uid<T>`: 64-bit Hybrid-Logical-Clock identity, typed | Ch. 18 (identity, tables, indexing) | already normative |
| `table<T by key, index: semantic(...)>`: slot-map storage, O(1) row lenses | Ch. 18, Ch. 24 | already normative |
| Refinement types (`where`), SMT discharge, bounds propagating to sliders and decoders | Ch. 14, App. C | already normative |
| `&mut` explicit-mutation lenses compiled to field offsets | Ch. 15, Ch. 24 | already normative |
| Purity by default; `uses { … }` effect rows; `handle` sandboxing; deterministic replay | Ch. 19, Ch. 20, Ch. 27 | already normative |
| Capability attenuation, delegation, CRDT revocation; `@pq` hybrid signatures | Ch. 20, Ch. 21 | already normative |
| `@sync` tiers (`eventual`, `causal`, `strong`), presence streams, BFT-CRDTs | Ch. 36 | already normative |
| Schema evolution compiled into the wire protocol as a migration lens | Ch. 37 (the book calls it a migration; the corpus later renamed the attribute `@schema`) | already normative |
| Session types, global protocols, projection, linear conservation across branches | Ch. 38 | already normative |
| `Linear<T>`: exactly-once consumption | Ch. 16 | already normative |
| `Secret<T>`, the security lattice, `declassify` with an audit record | Ch. 17 | already normative |
| `@zk` proofs of state transitions | Ch. 40 | already normative |
| `@diff`, `grad`, continuous solvers | Ch. 42 | already normative |
| `@npu` grammar-constrained decoding (token-level masks) | Ch. 43 | already normative |
| `sdf` primitives and CSG | Ch. 33 | already normative |
| `rel` Datalog over reactive tables, incremental maintenance | Ch. 39 | already normative |
| `trait` / `behavior` / `mixin` as three mechanisms | Ch. 28, Ch. 29, Ch. 30 | already normative |
| Execution loci `@cpu` / `@wasm` / `@gpu` / `@npu` / `@edge` | Ch. 41 | already normative (the book says *targets*, not *loci*) |
| "Four Laws of Syntactic Ergonomics" (80 columns, one sigil one meaning, explicit mutation, value semantics) | Ch. 5, Ch. 3 §3.1–§3.3 derive the same rules from readability | **proposed**: worth stating as a law |
| "Correctness ladder": defect class → the stage that eliminates it | nothing put all of it on one page | **adopted** — new §3.16 |
| Stage × locus × trust as one matrix | Ch. 23–27, Ch. 41, Ch. 4/17 treat the three axes separately | **proposed** |
| "Proof-carrying package" as the name for a shipped artifact | Ch. 46 (signed manifest, fingerprint, attestations) | **proposed**: better name than the current phrase |
| Benchmark tables | Ch. 50 states numbers as targets and budgets | see §3, D9 |
| Consistency-tier modelling ("CISE-style") | Ch. 36 does the analysis without naming a technique | no action needed |

Two framings in the corpus are *weaker* than the book and should not be imported:

- **A four-tier style cascade.** The book's model has **five** tiers (§34.2): base rules, tokens in scope, environment queries, state variants, interaction states. The corpus's tier list drops "tokens in scope", which is the tier that makes `$color.accent` resolve without a specificity contest.
- **Version numbering as a feature.** `@version(n)` was used both for data-schema revision and, in the surrounding prose, for the language's own version. The corpus's rewrite noticed the collision and renamed it `@schema(n)` — but the rename keeps the defect and only changes its name, so **neither form is adopted**: see §2 below and Appendix L, D17. The book never had the attribute in the first place; Chapter 37 computes compatibility from structural descriptions, and §35.3 is titled "Migrations without schema labels".

---

## 2. What was taken

### §3.16 The correctness ladder (adopted)

Chapter 3 examines the fourteen invariants one at a time; §53.1 states ten formal guarantees; §53.2 lists what is deliberately not claimed. What no part of the book did was put those on one page **sorted by when the defect dies** — parse, compile, boundary, commit, merge, activation, or never. The corpus's framing is exactly right, and it is a *view*, not a new claim: every row cites the chapter that already says it.

The new section is 18 rows plus two closing paragraphs, and its last paragraph is the important one: it names the classes that no stage removes (performance, availability, whether the operator meant what they wrote, whether a capability holder is trustworthy, whether the compiler itself is correct) and points at §53.2 rather than papering over them.

### The three deferred proposals (adopted in document version 12.0)

All three were deferred here as needing a fourth-edition decision; Part XII *is* the fourth through twelfth editions, and each now has a normative location:

| Proposal | Became | Where |
| :--- | :--- | :--- |
| Lexical orthogonality as a stated law | **v4.0**, the leading-token injectivity law | §61.1, A.11, `L-104` |
| Stage × locus × trust matrix | **v11.0**, adopted with the evidence ledger | §63.2, N.2 (60 cells, 19 inhabited) |
| "Proof-carrying package" rename | **v11.0**, `artifact` → `package` with an `evidence:` ledger and S16 | §63.2, C.2, N.3 |

### The refusal of `@version` (adopted, as a recorded decision)

`@version(n)` / `@schema(n)` is not in the book — no numbered schema version of any kind is. Because a rejection that is not written down gets re-proposed every few years, the rejection is now a decision record: **Appendix L, D17 — "A type carries no version label"**, with the context (a tag is a second source of truth the compiler cannot check and a peer can forge), the decision (identity is the structural fingerprint; compatibility is a function of the *pair* of descriptions; conversions are `migrate` blocks whose labels are local to one statement), what it costs (a converter per shape pair; the toolchain must print the description difference rather than a digest; compatibility windows are declared relationally, `compat: [current, previous]`, not numerically), and the alternatives rejected (`@version`, `@schema`, a central schema registry, semver ranges as a compatibility test). §35.3 and §51 were tightened to point at it.

### Three missing citations (adopted)

The claims audit in J.5 checks what the prose asserts. It never checked what the bibliography *covers*, and three foundations the book leans on had no source:

| Invoked in | Now cited |
| :--- | :--- |
| Ch. 12 dimension vectors | Andrew Kennedy, *Types for Units-of-Measure* (CEFP 2009) and *Relational parametricity and units of measure* (POPL 1997) |
| Ch. 16 sealed-bid example (`Pedersen.seal`) | Torben P. Pedersen, *Non-Interactive and Information-Theoretic Secure Verifiable Secret Sharing* (CRYPTO 1991) |
| Ch. 20 delegation lineage | Ellison et al., *SPKI Certificate Theory* (RFC 2693); Rivest & Lampson, *SDSI* (1996) |

---

## 3. What is wrong in the corpus

These are defects in the supplied drafts. They are listed because the drafts are persuasive and copyable, and because two of them are the kind of error a reviewer should catch before anything is published under them.

| # | Defect | Evidence | Fix |
| :--- | :--- | :--- | :--- |
| D1 | **Self-addressed session message.** | `BidAward.at(self_did).send(Sealed(…))` addresses the *sender's own* endpoint; `self_did` is the component's own identity, so the bid is sent to itself. | Address the counterparty: `.at(issuer)`, which the corpus's later copies do by adding `issuer: did` as a component parameter. |
| D2 | **Undefined names in the flagship example.** | Two copies call `prove_compliance(design_vault, zoning)` with no `zoning` in scope; one copy uses `Bond` and `Receipt` in `session BidAward` before any `struct` declares them. | Declare `zoning: ZoningRule` as a component parameter; declare the `Bond`/`Receipt` structs — both fixed in the last copy. |
| D3 | **Attribute block in the wrong position.** | `solid.item:` followed by `[selected=(…)]` on the next line. The corpus's own grammar puts the variant guard *before* the colon (`ElementNode ::= TagIdent … VariantGuard? InlineAttr* (':' …)?`). | `solid.item[selected=(…)]:` — one line, guard before the colon. |
| D4 | **`derived` producing a mutable alias.** | `derived selected_block: Option<&mut Block>`. A `derived` is defined as pure, memoized and lazy; a memoized `&mut` is an aliasing hole — two readers can hold the same writable path. | Return an immutable view plus a `&mut` lens at the use site, or make it `fn selected_block()`; the book's Ch. 15 makes the distinction explicit. |
| D5 | **A `Secret` hashed into a public message.** | `Submit(hash: hash(design_vault), …)` where `design_vault: Secret<Design>`. Hashing is a flow: the digest leaves the secret's label unless the language says otherwise. The corpus's lattice never addresses hashing. | Either `declassify` the digest explicitly (it is a disclosure decision and should be recorded), or state a rule that commitment of a secret is permitted and define what it reveals. |
| D6 | **`@npu` latency presented as a guarantee.** | `max_latency: 30ms` cited alongside "in milliseconds" as if enforced. | State it as a scheduling contract with a defined failure (what happens at 31 ms), the way Ch. 43 does. |
| D7 | **Benchmarks stated as measurements.** | "0.35 ms", "4.6 KB", "1.4 ms", "100% valid JSON", "0 incidents" with no methodology, no hardware, no workload definition. | Label as design targets — which the corpus's rewrite does, and one surviving copy does not. |
| D8 | **`O(1)` claim contradicted by the same document.** | One copy's flagship still uses `blocks.find_mut(|b| …)` (a linear scan) while the same document claims `table` gives O(1) lenses; another still allocates IDs with `blocks.len() + 1` while claiming collision-free `uid<T>`. | Pick one: the `table`-based version is the one that matches the claim. |
| D9 | **Effect row omits the effect used.** | `on intent(cmd: Intent) uses { Clock }` while `decode_intent` requires `Npu`. The hook's row is narrower than the work it performs. | `uses { Npu, Clock }`, or move the decode out of the hook. |
| D10 | **Protocol claim overstated.** | "the bond MUST return on exactly one branch" — but on `Award` the bond is *retained*, not returned; only `Pass` returns it. | Say what is true: the bond is accounted for on every branch, consumed or returned, never dropped. |
| D11 | **Four copies, three different answers.** | `@version` vs `@schema` (both now refused — App. L, D17); four-tier vs five-tier styling; `session … choice at reg` present in some copies and absent in others; `blocks: [Block]` vs `blocks: table<Block by id>` for the same field. | Treat the corpus as one draft lineage, not four sources of truth; the merged rewrite is the closest to usable, and still needs D1–D10 applied. |
| D12 | **A styling-tier list that loses a tier.** | Four tiers vs the book's five: "tokens in scope" is missing. | Keep five, or explain why token resolution no longer needs its own tier. |

---

## 4. Where this leaves the project

- **Book, document v2.0 → 93,700 words, 140 tables, 299 pages.** New §3.16; decision record L.1 D17 (no version label); three bibliography entries. Rebuilt: `BOOK.md`, `book.html`, the PDF, `site/`, `dist/`, and the deploy zip.
- **Audit trail.** Findings 19–20 and the accept/propose/refuse decisions are recorded in `AUDIT.md` §6, so the corpus's influence is auditable rather than invisible.
- **Still on the table (needs a decision, not a proofreading pass):** stating lexical orthogonality as a law (§1.1 of the corpus), the Stage × locus × trust matrix, and renaming the shipped artifact a *proof-carrying package*. Each changes the shape of an argument in a chapter, which is a fourth-edition change; the book's own governance rule (§53.5) says that is a decision to be made explicitly, not smuggled in under an audit.
