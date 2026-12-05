# BetterScript

## The Language, End to End

### A Complete Reference, Rationale, and Implementation Guide

| Attribute | Value |
| :--- | :--- |
| **Document class** | language documentation and design rationale |
| **Language file extensions** | `.bs` (source), `.bst` (design tokens and theme modules) |
| **Document version** | 52.0 — five decades past the three editions: the third-edition delta in Part XI, editions four through twelve in Part XII, the decade under the gate in Part XIII, the decade of evidence in Part XIV, the decade of the kernel in Part XV (a fragment proved on paper and exhausted by machine), a review round in Part XVI that produces proposals rather than editions, and the exponential decade in Part XVII, where ten editions halve the gate's classes from thirteen to one and then double the number of guarantees that class decides from one to sixteen — changing no construct, no annotation and no guarantee, and moving no guarantee a single rung |
| **Date** | 2 December 2026 |
| **Status** | specification commentary: BetterScript exists as a design, not as a shipped implementation. Editions 1 and 2 are published; editions 3–42 are specified here and have no implementation. The guarantee ledger stands at **sixteen** claims (S1–S16, two qualified, each naming the test class that would fail if it were false), the refusal register at **seventeen** (R1–R17), the open questions at **twenty-seven** (three open), and the conformance suite at **ten normative test classes** with witnesses. Edition 12's moratorium held: editions 13–22 add no surface at all |

---

## Abstract

BetterScript is a statically typed, compiled programming language for producing complete software products: web applications, interactive interfaces, real-time services, collaborative workspaces, spatial experiences, and AI-assisted systems. Its thesis is that a software product should be described in **one coherent language** — one type system, one module system, one effect and authority model, one reactivity model, one distribution model — rather than assembled from a polyglot pile of markup, styling, application logic, serialization schemas, state managers, rendering engines, protocol descriptions, and security conventions that must be kept in agreement by hand.

This book documents that language comprehensively. It covers the lexical and grammatical surface, the type system in full (units, refinements, ownership, linearity, information flow, protocol types), the effect and capability model, the reactive runtime, composition mechanisms, the view and style facets, the data and distribution layer (local-first stores, CRDTs, session types, Datalog relations, zero-knowledge computation), heterogeneous compute (WebAssembly, GPU, NPU, automatic differentiation), the compiler and runtime architecture, and the **server-produced product model** in which a trusted production system compiles, tests, signs, and publishes finished artifacts that clients verify and execute.

Throughout, each design decision is examined not only as a language rule but as an **engineering argument**: what class of bug it removes, what it costs, what it cannot prove, what the recognized failure modes are, and which established results in programming-language theory and systems research the design leans on. Where the specification is silent or deliberately vague, this book says so explicitly and marks the gap — and where the gap is closeable, Part XI closes it: the twelve open questions the first two editions left standing are answered in a third-edition delta, argued in Chapters 54–59 and specified in Appendices A.10, B, C.1, D.2, F.6, G.4 and J.5.

Part XVI does something none of the other fifteen do: it stops designing from the inside. Sixteen ideas from programming-language research and engineering practice — location-sensitive borrow checking, aliasing models for unsafe code, row-polymorphic effect inference and evidence passing, garbage-free reference counting, content-addressed code, the component model, capability hardware, separation logics, refinement solvers, gradual typing, multiparty session types, intent-preserving rich text, translation validation, and supply-chain provenance — are put through three filters and one rule: does it delete at least as much surface as it adds, can it be evidenced, and does it break a standing claim. Four become proposals (**P13–P16**, all net-negative), five are refused (**R23–R27**), seven are deferred with closing conditions written down, and the review leaves behind a census class that makes the language's vocabulary visible — which immediately found that twenty of forty-eight attributes cited no chapter at all (**F5**). Part XV is the one that finally stops measuring and starts proving — a fragment. A decade after the moratorium made surface illegal, the book writes down BS-Core: five types, eleven term forms, a type relation, a call-by-value semantics with capture-avoiding substitution, and two theorems. Progress and preservation are proved on paper for that fragment, and then the fragment is *exhausted*: every closed term up to size six, 298,930 of them, 9,218 well typed, with no stuck term and no type change under reduction. The exercise found a defect that seven test classes and 119 fixtures had missed — naive substitution breaks preservation on `let x = true in λx:Nat. x` — and it left the last unverified seam named: elaboration. A kernel result is not a result about BetterScript, and the book says so in the theorem's own scope annotation. Part XIV is the odd one, and the one this book most needed. Edition 12's moratorium forbids further surface until the gate passes, and the gate needs two independent implementations that do not exist; so the third decade changes nothing about the language and everything about how it is measured. Fixtures become normative records, witnesses become mechanical, disagreements between two faithful implementations become corpus entries rather than arguments, independence gets an operational definition and a disclosure form, and coverage becomes an arithmetic with four conditions and three states that exhaust the space. Ten editions, three normative formats, 119 fixtures — and, at the end, still zero guarantees covered, because the one thing no document can manufacture is a second author. Part XIII then does the thing a *closed* design has to do. Edition 12 left a moratorium with an exit condition that cannot be met — it requires a conformance suite passing for two independent implementations, and there are none. Rather than break its own promise, the second decade spends ten releases on the work a moratorium leaves open: six open questions closed by refusal or by arithmetic (semantic canonicalisation refused and its false-incompatible rate budgeted; retention of checkpoint proofs made the writer's recorded obligation; bounded decodes made atomic; revocation bounded by expiry rather than by a promise about networks; identity staleness forbidden from degrading; compositions re-verifiable at their boundary), and **ten normative test classes** with pass criteria and witness formats, whose negative corpus is the eighteen defect classes of §3.16. It adds no construct, no annotation and no guarantee, and it ends by tabling its own best idea — a `@witness` clause — and refusing it. Surface: unchanged. Refusals: eleven to seventeen. Diagnostics: forty-one, in no new family.

Part XII does the thing a maintained design eventually has to do: it advances nine further editions at once. Editions four through twelve add the leading-token law, sizes in the type (`str<n>`, `cost: O(size(x))`), a normative canonical form for contract fingerprints, pinned principals in stored contracts, delegated authority with a root and a revocation point, declassification that names the tier that saw the secret, staleness as a declared policy, and the shipped unit renamed as a **proof-carrying package** with an evidence ledger. The decade adds four guarantees (S13–S16), seven refusals (R5–R11), one invariant (15), twenty-five diagnostics — and no new diagnostic family. Its last release adds nothing at all, by design: edition 12 is the reconciliation, and the moratorium it declares is the only ending a book that keeps promises can defend.

---

## How to read this book

The book is written to be read linearly, but it is structured so that it can also be used as a reference.

| If you are… | Read |
| :--- | :--- |
| Evaluating whether the design is sound | Parts I, III, IV, IX, Chapter 53, and Part XI |
| Learning to write BetterScript | Parts II, V, VI, VII, and the case study in Chapter 52 |
| Implementing a compiler or runtime | Parts III, IX, and Appendices A–M |
| Proposing a change to the language | Chapter 54, then Appendix M's checklist |
| Implementing the third edition | Part XI for the arguments, then Appendices A.10, B, C.1, D.2, F.6 and G.4 for the normative text |
| Implementing the twelfth edition | Part XII for the arguments, Appendix N for the register, matrix and conformance profile, then Appendices A.11, C.2, F.7, G.5 and J.6 for the normative text. Read N.5 first: it is the list an implementation must pass to be allowed to say "v12.0" |
| Implementing, or auditing, the twenty-second edition | Part XIII for the argument, **Appendix O.5** for the fourteen-point profile, **O.3** for the test classes and **O.4** for the witness formats. An implementation that has not run T1–T10 should describe itself as `v20-partial` and publish which guarantees that leaves uncovered |
| Auditing the evidence for the claims | Part XIV for the argument, **Chapter 73.4** for the coverage matrix, **Appendix P** for the release records, the fixture and witness formats, the disclosure form and the ledger at v32.0 — and `conformance/CONFORMANCE.md` for the run that this document's own profiles are computed from |
| Checking the proofs, or attacking them | **Part XV** for the argument, **Appendix Q** for the rules, the substitution rule, the theorems and **Q.4** for what the kernel deliberately leaves out — then `conformance/t11_kernel.py`, which re-runs the exhaustion in half a second |
| Reviewing the security model | Chapters 4, 17, 19–22, 37, 43, 45 |
| Looking for a specific construct | The chapter map below, then Appendix B (keyword index) and Appendix K (view/property reference) |

### Chapter map

**Part I — Foundations**
1. Why BetterScript: the problem space and prior art
2. Two editions, one language
3. The design principles, examined one by one
4. The production, distribution, and execution model

**Part II — The core language**
5. Lexical structure, layout, and formatting
6. Modules, imports, visibility, and dependency resolution
7. Declarations and binding forms
8. Expressions, control flow, and pattern matching
9. Functions, generics, closures, and sub-views

**Part III — The type system**
10. Type-system architecture
11. Data types and the numeric tower
12. Units of measure
13. Records, variants, and derivation
14. Refinement types and boundary validation
15. Ownership, borrowing, and lenses
16. Resources, linearity, and typestate
17. Information-flow typing
18. Identity, tables, and indexing

**Part IV — Authority**
19. The effect system
20. Capabilities, handlers, attenuation, and delegation
21. Identity, cryptography, and algorithm agility
22. The threat model, stated plainly

**Part V — Reactivity and concurrency**
23. The reactive graph and transactions
24. Derived values, lenses, and incremental computation
25. Lifecycle and cleanup
26. Structured concurrency, async, and streams
27. History, replay, and determinism

**Part VI — Composition, view, and style**
28. Traits, implementations, and coherence
29. Behaviors
30. Mixins
31. Components and their facets
32. The view facet and the semantic web interface
33. Graphics, spatial scenes, and signed distance fields
34. The style facet

**Part VII — Data and distribution**
35. Local-first stores and durability
36. Consistency models, replication, and CRDTs
37. Structural data compatibility
38. Session types and global protocols
39. Declarative relations
40. Zero-knowledge computation

**Part VIII — Heterogeneous computing**
41. Execution targets and placement
42. Differentiable programming
43. Neural inference and structured AI

**Part IX — Toolchain, runtime, and production**
44. The compiler
45. Runtime architecture and artifact formats
46. Production, delivery, and supply-chain integrity
47. Diagnostics, tooling, and developer experience

**Part X — Practice**
48. The standard library
49. Testing and verification strategy
50. Performance engineering
51. Web interop, migration, and coexistence
52. Case study: Spatial Studio, end to end
53. Semantics, soundness, and open problems

**Part XI — The third edition: closing the open questions** *(specification from document version 2.0 onward; not part of either published edition)*
54. How a language changes
55. Authority: capabilities, identity, and integrity
56. Proof, dispatch, and cost
57. Data, protocols, and placement
58. The product surface: catalogues, locales, and direction
59. The third edition: what changes, what it costs, what it opens

**Part XII — Editions four through twelve: the decade leap** *(specification from document version 12.0; no implementation of any of it)*
60. Ten editions as one change: the compounding rule
61. Editions four to six: the surface, the size, and canonical identity
62. Editions seven to nine: identity with a history, authority with a root, and the edge
63. Editions ten to twelve: staleness, evidence, and the moratorium
64. The twelfth edition: what it costs, what it refuses, what it opens

**Part XIII — Editions thirteen through twenty-two: the second decade, under the gate** *(specification from document version 22.0; no implementation of any of it)*
65. The gate: what a moratorium actually permits
66. Editions fourteen to sixteen: three questions closed by saying no
67. Editions seventeen to nineteen: freshness, identity, and the boundary that can be re-verified
68. Edition twenty: the conformance suite stops being an outline
69. Editions twenty-one and twenty-two: the second opinion, and the gate exercised

**Part XIV — Editions twenty-three to thirty-two: the decade of evidence** *(specification from document version 32.0; no implementation)*
70. The arithmetic of the gate
71. Editions twenty-three to twenty-five: the fixtures become law
72. Editions twenty-six to twenty-eight: the second author
73. Editions twenty-nine to thirty-one: coverage as arithmetic
74. Edition thirty-two: the audit


**Part XV — Editions thirty-three to forty-two: the decade of the kernel** *(specification from document version 42.0; no implementation)*
75. Why proof, after a decade of evidence
76. Editions thirty-three to thirty-five: BS-Core, and the defect it found first
77. Editions thirty-six to thirty-eight: progress and preservation
78. Editions thirty-nine to forty-one: the seam
79. Edition forty-two: the audit, and the refusal to call it proof

**Part XVI — The outside view: a review round, not a release** *(document 42.0; produces proposals, not editions)*
80. The outside view: sixteen imports, and what they delete

**Part XVII — The exponential decade: editions forty-three to fifty-two** *(specification; machinery, not surface)*
81. The arithmetic and the discipline
82. Editions forty-three to forty-six: the gate halves
83. Editions forty-seven to fifty-one: the reach doubles
84. Edition fifty-two: the audit, and the refusal to call mapping coverage
85. What the decade costs
86. What edition fifty-three inherits

**Appendices**
A. Grammar (EBNF)
B. Keyword and symbol reference
C. Attribute reference
D. Capability reference
E. Units and dimensions
F. Diagnostic catalog
G. Edition delta: first edition → product → third
H. Glossary
I. Bibliography and further reading
J. Traceability: specification → book (section-by-section coverage, construct index, claims audit)
K. View element and property reference
L. Design decisions and questions
M. Proposal register and review checklist
N. Release register, editions 4–12 (register, stage × locus × trust matrix, reconciliation, conformance profile)
O. The gate, the test classes, and the v22.0 profile
P. The evidence register, editions 23–32 (release records, fixture and witness formats, the disclosure form, the coverage matrix, the ledger at v32.0)
Q. The BS-Core kernel (rules, substitution, the two theorems, the fragment boundary, the class and scope arithmetic at v42.0)
R. The comparative review (sixteen imports, the five refusals, the deferred conditions, the one-in-one-out rule with its census, and the ledger of questions with the hole found in it)
S. The exponential register, editions 43–52 (the per-edition register, the two series re-derived, the conserved cases, the report format, the sixteen projection statements, and the two registers)

### Figures

| Figure | Subject |
| :--- | :--- |
| 4.1 | The four roles of the product model and the trust boundary |
| 10.1 | The four layers of the type system and their fallbacks |
| 20.1 | Handler trees, monotonic narrowing, revocation |
| 23.1 | Sources, derived values and observers across a transaction |
| 37.1 | Connection-time compatibility negotiation |
| 41.1 | Partitioning one program into client, worker, edge, server |
| 44.1 | The compiler pipeline inside the production system |
| 45.1 | The ten-step activation path and its fail-closed fallback |
| 54.1 | Triage of the twelve open questions into accepted, deferred, and refused |

Figures live in `diagrams/` as standalone SVG in the source tree, and are inlined in the HTML reading edition.

### Where the third edition lives

Part XI is the *argument* for the third edition and Appendix M is its register; the *normative text* it produced is in the appendices, and a reader implementing the language should start there:

| What you need | Read |
| :--- | :--- |
| new syntax | Appendix A.10 (productions), B.1 (keywords) |
| new annotations | Appendix C |
| new capability mechanism | Appendix D.2 |
| new diagnostics | Appendix F (all families; F.6 lists what edition 3 adds) |
| the delta from edition 2 | Appendix G.4 |
| the construct map | Appendix J.3 |

---

## Document history

| Version | Date | What changed |
| :--- | :--- | :--- |
| 1.0 | 2 Dec 2026 | First complete edition: 53 chapters, 10 parts, Appendices A–L, 8 figures. |
| 1.1 | 2 Dec 2026 | Part XI added: the twelve open questions of Chapter 53 put to a vote in the only form a language accepts — decision, normative text, mechanism, compatibility class, cost note, residual. Appendices A–M. |
| 2.0 | 2 Dec 2026 | **This edition.** The third edition is accepted and its normative text is materialised: grammar (A.10), keywords (B), attributes (C), capabilities (D.2), the diagnostic catalog completed and re-classified (F), the edition delta (G.4), the construct index (J.3). Diagnostic identifiers unified across classes; every identifier the book names is now in Appendix F. The reading edition was rebuilt. |

The rule for version numbers here is the ordinary one: a minor version adds material without changing a claim; a major version changes what the document *asserts*. Version 2.0 is major because Part XI stopped being a proposal and became part of the specified language.

## Notation and conformance language

This book distinguishes three kinds of statement:

- **Normative** statements describe what the language requires. They use the words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** in the conventional standards sense. A conforming implementation that violates a MUST is defective.
- **Rationale** statements explain why a rule exists. They carry no conformance weight but are binding on *design review*: a change that breaks a rationale requires a new rationale.
- **Editorial guidance** statements are this book's engineering advice. Where they describe behavior the specification leaves open, they are labelled, in bold italic, as ***Elaboration***. Where a question is genuinely unresolved, it is labelled ***Open question***.

Code samples are shown in fenced blocks tagged `bs`. Samples are illustrative and are written to be *readable* first: several rely on standard-library functions (`std/spatial`, `std/ai`, `std/security`) whose precise signatures are given only in outline. A sample that is syntactically valid is not thereby a complete program; the specification does not define a `main` convention for products, since a product declares its entry points instead (Chapter 4).

Three typographic conventions recur:

- `monospace` marks language tokens, types, and identifiers.
- *Italic* marks the name of a concept borrowed from the research literature.
- A vertical property block (multiple lines of `key: value`) is the canonical way to configure a node, and is used in preference to long attribute lists throughout.

---

## Provenance of this document

BetterScript exists as a **specification**, not as a shipped implementation. This book was written against two published editions of that specification:

1. The **web edition**: *A Unified Language for the Modern Web and Distributed Applications*. It establishes the language's surface, type system, effect model, reactivity model, view and style facets, distribution model, and heterogeneous computing story.
2. The **product edition**: *A Unified Language for Server-Produced Software Products*. It keeps the web edition's language and adds the manufacturing and delivery model: `product` and `service` declarations, the central production pipeline, artifact signing and distribution, client/server/edge placement, and the corresponding standard-library modules (`std/product`, `std/deploy`) and invariants (13 and 14).

The product edition **supersedes** the web edition where the two overlap and **extends** it where the web edition is silent. Chapter 2 documents the reconciliation in detail, and Appendix G lists every difference. Nothing in the web edition is contradicted; several of its assumptions are made explicit, and one of them — that each client might compile its own copy of the source — is explicitly retired.

Two consequences follow, and they matter for reading the rest of this book:

- **The spec is the boundary of truth.** Statements about what BetterScript *is* are traceable to the specification. Statements about *how a compiler should implement it* are engineering, drawn from the literature and from the practice of building compilers and runtimes. The book keeps these separate on purpose; conflating them is one of the most common failure modes in long-lived language documents.
- **Gaps are named, not papered over.** A specification written at this level of ambition necessarily leaves dozens of questions open: the exact shape of the capability algebra, the precise subset accepted by the zero-knowledge backend, the error semantics of a failed `strong`-consistency commit, whether `derived` values may allocate. Pretending these are settled would make the book useless to an implementer. Each is flagged where it arises and collected in Chapter 53.

---

## A note on the two hard problems

Nearly every interesting failure in application software is one of these two, wearing a costume:

1. **Two descriptions of the same thing drift apart.** A TypeScript interface and a JSON Schema and a database table and a form validator and an OpenAPI document; a state machine in the client and a state machine in the server; a permission list in code and a permission list in infrastructure. Each copy is correct on the day it is written. Drift is the tax.
2. **A guarantee is claimed that the system does not actually provide.** "This is validated." "This is authorized." "This is consistent." "This is private." Each of these needs a precise *who*, *when*, and *against what adversary* — and most systems answer those questions in prose that no compiler ever reads.

BetterScript's entire design is an attempt to reduce (1) by making one description serve every consumer, and to reduce (2) by requiring that guarantees be *declared* — in a form a compiler can check and a runtime can enforce — or else explicitly downgraded to a runtime check with a stated failure mode. Chapter 3 makes this precise; Chapter 53 is honest about how far the current design gets.
