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


---

# Part I — Foundations

---

# Chapter 1. Why BetterScript: the problem space and prior art

## 1.1 The polyglot tax

A modern web product of moderate ambition is typically described in at least eight notations, each with its own semantics, tooling, and failure modes:

| Concern | Typical notation | What only that notation knows |
| :--- | :--- | :--- |
| Document structure | HTML | Which elements exist; implied accessibility semantics |
| Presentation | CSS | Cascade, specificity, layout algorithms, media queries |
| Interaction logic | JavaScript/TypeScript | Event propagation, closures, the DOM API |
| Component composition | A framework's template language | Reactivity granularity, lifecycle, hydration rules |
| Data shapes | TypeScript types or Zod/JSON Schema | Structural constraints and validators (but not both, usually) |
| Persistence | SQL DDL or an ORM's schema | Keys, indexes, referential integrity |
| Wire protocol | OpenAPI / protobuf / GraphQL schema | Serialization, compatibility, versioning |
| Distributed state | A CRDT library or a sync engine | Merge semantics, conflict resolution |
| Permissions | IAM policy documents, framework middleware | Who may do what |
| Infrastructure | YAML | Where code runs |

The cost of this arrangement is not mainly the cost of learning ten notations. It is the cost of **maintaining agreement** between them, at every change, forever, with no mechanical check that the agreement still holds. A field is renamed: the type updates, the schema does not, the form validator still accepts the old name, the migration is written by hand, and a bug lands in production three weeks later when a client that had been offline sends an old payload.

This is not a story about developer discipline. It is a *structural* property: whenever two independent descriptions of one fact exist, they can diverge, and the divergence is only observable at runtime. The engineering response is either to eliminate the second description or to derive it mechanically. BetterScript takes the second route, and pushes it as far as it can: one type, one declaration, many generated artifacts.

## 1.2 Three specific structural failures

It is worth naming the three failure classes that motivate the language, because the type system, the effect system, and the product model are each aimed at one of them.

**(a) The boundary hole.** Values crossing a trust boundary — a form submission, a message from a peer, a row read from storage written by an older version, a model's output — are typed by *assertion*, not by *proof*. TypeScript's `as` operator, Go's `json.Unmarshal` into a struct, Python's `json.loads`, an LLM's parsed JSON: all of these accept data whose shape is claimed rather than checked. The result is that a program's static types describe a world that may not exist. BetterScript's answer is refinement types plus mandatory boundary validation (Chapter 14): if the compiler cannot prove a property, it *emits the check* rather than assuming it.

**(b) The invisible side effect.** Pure-looking functions read the clock, hit the network, allocate unboundedly, or log a secret. The signature tells you nothing, so testing, caching, replay, and auditing all become guesswork. The answer is a capability-based effect system (Chapters 19–20): the port is explicit, the handler is a first-class value, and authority is granted by a parent rather than assumed by an import.

**(c) The unearned guarantee.** "Strongly consistent", "encrypted", "validated", "private" — claims that are true under some threat model and false under another, with nothing in the system recording which. The answer is to make the *claim* a declaration whose strength is either checked by the compiler or enforced by a named protocol at runtime, and to refuse to let a declaration silently mean less than it says (Chapters 22, 36, 46).

## 1.3 Prior art, and what to take from each

BetterScript is not the first attempt at unification, and it should not pretend otherwise. The honest reading of the history is that unified languages succeed on the axis they take seriously and fail when they claim unification without earning it.

**Lisp machines and Smalltalk (1970s–80s).** Both offered a single language from operating system to user interface. Both proved that uniformity is a real productivity multiplier. Both were absorbed by cheaper substrate. Lesson: unification must produce artifacts that run on commodity platforms; a unified language that requires its own hardware loses.

**Curl and the RIA era (1990s–2000s).** Curl combined markup, a typed language, and layout in one document, with a compiler that could *check* layout and types together. It was architecturally close to BetterScript's view and style facets and commercially unsuccessful. Lesson: the value proposition must be expressible on the web's terms, not as a replacement for it.

**Ur/Web (2006– ).** The clearest ancestor of the *correctness* argument. Ur/Web's source is a single typed program from which the compiler generates client JavaScript, server code, and database queries; it statically separates client-safe from server-only code (a monad `transaction` for server-side effects), encodes HTML as typed values with a validity discipline, and uses an expressive row-typed record system. BetterScript's product model (Chapter 4), its `uses { … }` capability annotations, and its structural typing of markup are direct descendants of ideas Ur/Web demonstrated two decades earlier.

**Elm (2012– ).** Proved that a language with no runtime exceptions, a closed type system, and enforced semantic versioning of packages can make front-end work dramatically more reliable. Its architecture — one state tree, one message type, one update function — is the intellectual ancestor of the transactional reactive graph, though BetterScript's graph is finer-grained and does not require a single global store. Elm's supervised effects are the ancestor of the capability handler. Its most transferable lesson is procedural: **a small, opinionated language with excellent errors beats a large permissive one.**

**Dark and Unison (2019– ).** Both attack deployment as a language concern. Dark removes infrastructure from the loop by making deploy a language primitive; Unison removes dependency resolution by content-addressing code. From Dark: the observation that "deploy" should be a typed operation. From Unison: that names should not be the unit of identity; content should.

**Rust (2015– ).** Demonstrated that ownership and borrowing can be taught to a mass audience, and that the borrow checker's social cost is repaid by the elimination of whole bug classes. It also demonstrated the cost precisely: lifetimes are hard, and ergonomics matter as much as soundness.

**Koka, Eff, Frank, and the algebraic-effects lineage.** Showed that effects can be inferred, composed, and *handled* — reified as values that a caller can interpret differently. BetterScript's `handle … with …` construct is algebraic effect handling restricted to a fixed capability vocabulary, which trades expressiveness for toolability and security reviewability.

**Jif and the information-flow lineage.** Demonstrated that a compiler can track security labels and enforce noninterference in a real language, and that declassification must be *explicit and audited* or the model is vacuous. Chapter 17 inherits both the machinery and the caution.

**E, CapTP, and object-capability systems.** The deepest influence on the authority model. In capability systems, authority is a value you hold, not a name you invoke; rights are attenuated by wrapping; delegation is reference-passing. Chapter 20 is essentially applied object-capability design, with the addition of cryptographic delegation for the parts of the system that span trust domains.

**Svelte, Solid, and fine-grained reactivity.** Demonstrated that a compiler can turn declarative state into surgical DOM updates without a virtual DOM, and that glitch-free propagation is achievable with push-pull hybrid scheduling. Chapter 23 formalizes the semantics these systems implement by convention.

**Automerge, Yjs, and the local-first movement.** Established that CRDT-based collaborative data can be a product foundation, and — critically — that consistency *choices* should be surfaced to developers rather than assumed by a framework. Chapter 36 adopts the taxonomy (eventual / causal / strong) and the corollary that arbitrary objects are not automatically mergeable.

What no prior system combined, and what BetterScript claims as its contribution, is the *whole rectangle*: one type system spanning logic, interface, persistence, wire format, and distributed protocol; one authority model spanning client and server placement; one delivery model in which the product is manufactured centrally and verified by the client.

## 1.4 What the language deliberately does not do

Scope discipline is part of the design. BetterScript does not attempt to:

- **Replace the web platform.** It compiles *to* semantic HTML, CSS-equivalent style rules, and standards-based browser APIs (Chapter 32).
- **Guarantee correctness.** It checks what is decidable and enforces the rest at runtime (Chapter 14, Chapter 53).
- **Guarantee security.** It makes authority explicit and boundaries checked; it does not make a careless application safe (Chapter 22).
- **Guarantee liveness in distributed systems.** It makes consistency assumptions explicit and checks protocol structure; it cannot make a network available (Chapters 36, 38).
- **Guarantee that a model's output is correct.** It guarantees well-typedness of decoded model output, nothing more (Chapter 43).
- **Eliminate operational complexity.** It relocates it into declarative form; someone still runs the servers.

Each of these "does nots" corresponds to a place in the specification that says the same thing in different words. Reading the specification well requires noticing that the honest limits are *stated*, not hidden — and the design's credibility depends on keeping them stated as the language grows.

---

# Chapter 2. Two editions, one language

## 2.1 What the second edition changed, and why it had to change

The first (web) edition addresses a language for the web and distributed applications. It is a languages-and-runtime document: how do you express data, state, interaction, distribution, and compute in one notation, and what does the runtime do with the result.

The second (product) edition adds a question the first leaves implicit: **where does the artifact come from, and who is allowed to build it?**

That question is not academic. The first edition's model is compatible with a world where each client compiles the source. That world has three properties most product owners cannot accept:

1. **The source becomes public.** Anything a client compiles is, by construction, available to the client. Secrets, privileged business rules, and private algorithms cannot live there.
2. **Supply chain control is lost.** If every device compiles, every device needs a toolchain, a dependency graph, and a resolution policy. There is no single point at which to enforce "this build was produced from reviewed sources with audited dependencies."
3. **Performance and correctness are device-dependent.** Compilation on a constrained phone is slow, and a compiler that must run on the long tail of devices cannot use aggressive whole-program optimization.

The second edition therefore introduces the **server-produced product model**: a trusted production system resolves, type-checks, tests, optimizes, packages, signs, and publishes; clients verify and execute. The language gains three constructs (`product`, `service`, and the placement annotations that go with them), two standard-library modules (`std/product`, `std/deploy`), and two invariants (13 and 14).

## 2.2 The reconciliation, precisely

The two editions are reconciled by the following principles. Each is normative for this book.

**R1 — The language is one language.** No construct from the web edition changes meaning in the product edition. `state`, `store`, `derived`, `lens`, `component`, `behavior`, `mixin`, `trait`, `session`, `rel`, `@sync`, `@zk`, `uses { … }` all behave identically. The product edition adds *placement* and *manufacturing* concerns; it does not fork the semantics.

**R2 — Production is not deployment.** The build that manufactures artifacts (production infrastructure) is a different responsibility from the servers that run the product's live services (application infrastructure) and from the service that delivers artifacts (distribution). They may share hardware; they must not share trust assumptions. Chapter 4 develops the three-role model.

**R3 — The product is declarative; the toolchain is not.** A `product` declaration states boundaries and requirements (entry points, platforms, offline behavior, delivery properties, which services exist and how they are placed). It does not contain build recipes. The compiler, not the author, decides chunking, target selection, and artifact layout.

**R4 — Client, server, and edge are placement decisions of one program.** There is one source project, one type system, and one set of capabilities. Which code lands where is derived from explicit declarations plus capability constraints (Chapter 41). A function that requires a server-only capability cannot be shipped to a client; this is a compile-time error, not a runtime surprise.

**R5 — Secrets and privileged logic never enter a client artifact.** The compiler removes code unreachable from the client entry point; the production pipeline additionally enforces a *taint* discipline for confidentiality (Chapter 46). A client package may contain public verification material (public keys, hashes, manifests), never signing keys or server credentials.

**R6 — Verification beats trust.** Published artifacts are immutable and content-addressed; clients verify signatures and integrity before activation; updates are atomic and rollback-capable. This applies the same principle as the type system: don't assert, check.

**R7 — The web edition's claims become product-edition mechanisms.** Where the first edition says "the compiler decides which code belongs in each artifact," the second edition says *how*: by entry-point reachability, capability compatibility, and policy checks. Where the first edition says "the runtime should be modular," the second says *why it matters commercially*: a client should not download spatial physics it cannot use.

## 2.3 What remains unresolved between the editions

Three seams are visible, and honesty requires naming them.

- ***Open question.* Sub-client placement and edge generality.** The product edition names edge/worker placement as a third execution site, but the specification does not define how a `component`'s reactive state behaves when its `logic:` facet is split across an edge region and a client — for example, whether a `derived` value can be computed at the edge and streamed. The design intent is yes for `derived` and no for `state` (which is client- or store-owned), but this is not yet written down. → **Closed in edition 3** (P1, §57.1): `derived` may be hoisted to the lowest *sound* tier under three conditions, `state` remains owned by exactly one tier, and epochs are pinned across tiers so that an observer cannot mix pre- and post-commit values; the conformance test is tier invariance.
- ***Open question.* Version negotiation for `product` manifests.** Chapter 37 defines structural compatibility for *data*. The product edition's `updates: atomic` implies a compatibility check for *code and contract* together. The mechanism (manifest fingerprinting) is described but not fully specified. → **Closed in edition 3** (P2, §57.2): the manifest carries a hash of the canonical public surface, negotiation is a greatest-common-candidate search over compatibility classes, and a client with no compatible artifact is served a *compat shell* rather than a mismatched bundle.
- ***Elaboration.* Local development vs. production parity.** The product edition permits a developer compiler for fast feedback. This book recommends that the developer compiler be the *same* front end as production with the back end stubbed (Chapter 47), so that "works locally, fails in production" cannot arise from a different parser.

## 2.4 Reading rule for this book

Where the editions differ, this book documents the product edition and notes the web edition's position only if it clarifies intent (Appendix G lists all such cases). Where the web edition is the *only* source — most of the type system, view facet, style facet, and distribution chapters — it is authoritative.

---

# Chapter 3. The design principles, examined one by one

The specification states fourteen permanent invariants. Invariants in a language document are dangerous things: they are easy to write and expensive to keep. This chapter takes each in turn and asks three questions — *what does it rule out? what does it cost? what enforces it?* — because a principle with no enforcement mechanism is a preference, and a preference that is presented as a guarantee is the very failure mode Chapter 1 named.

## 3.1 Clarity: syntax is predictable, readable, consistent

- **Rules out:** DSL-within-DSL escapes, syntactic sugar that changes the meaning of a symbol by context, punctuation-heavy type syntax, attribute soup.
- **Costs:** some expressiveness. Layout-sensitive parsing (Chapter 5) is stricter than brace matching; it forbids the "one-line clever hack" style.
- **Enforced by:** the grammar (Appendix A), a canonical formatter that is part of the toolchain and whose output is idempotent, and the "one symbol, one meaning" rule — for example `:` always introduces a block or a type ascription and never an assignment; `&mut` means *mutable borrow* everywhere, including in `bind:` expressions.

The strongest clarity commitment in the specification is subtler than formatting: **declarations read from purpose into detail.** `store blocks: table<Block by id> = []` names the purpose (`blocks`), the structure (`table`), the key (`by id`), and the initial value, in that order. This is the opposite of a declaration that begins with modifiers and ends with the name, and it is why attribute blocks in BetterScript describe *properties* (`@sync(…)`, `@history(…)`) rather than *effects on the declaration*.

## 3.2 One type system: logic, interfaces, data, and compute share one set of rules

- **Rules out:** a separate schema language; a separate validation language; a wire-format definition that is not the data type; a "client model" and a "server model" of the same entity.
- **Costs:** the type system must be expressive enough for all consumers at once, which is why units, refinements, and information-flow labels are in the *kernel* rather than in a library.
- **Enforced by:** the compiler's single type checker, plus derivation of structural descriptions (Chapter 37), validators (Chapter 14), and protocol endpoints (Chapter 38) from the same types.

## 3.3 Explicit mutation

- **Rules out:** implicit two-way binding with no readable write location; hidden setters; a `state` value mutated from a function that does not declare access to it.
- **Costs:** ceremony for mutable paths (`&mut`), and a lens type that must be understood to bind deeply nested fields.
- **Enforced by:** the borrow checker plus the rule that a write through a lens is a *typed* operation with a single, tracked target (Chapter 15).

The interesting design decision here is that **lenses are compiler-tracked, not library-defined.** A `lens` is a path expression the compiler understands; it can therefore notify only the subscribers of that path, and it can reject a lens that aliases an illegal mutable borrow. A library-level lens would be opaque to the reactive graph, and the graph would have to over-invalidate.

## 3.4 Explicit effects and authority

- **Rules out:** a pure-looking function that reads the clock; a component that gains network access by importing a module; a test that secretly talks to production.
- **Costs:** every signature that touches the world grows a `uses { … }` clause, and library design must thread capabilities.
- **Enforced by:** effect inference plus the capability handler (Chapters 19–20). Crucially, *delegation is monotonic*: a handler can only narrow.

## 3.5 Safe boundaries

- **Rules out:** trusting `as`-style assertions; accepting a network payload because the sender claimed a type; trusting a model's JSON.
- **Costs:** generated validators cost code size and cycles; every boundary crossing is checked, and checks fail — which means failure paths must be designed.
- **Enforced by:** refinement validation at boundaries (Chapter 14), structural compatibility negotiation (Chapter 37), and the rule that model outputs are `Result<T, InferenceError>` and consequently untrusted (Chapter 43).

## 3.6 Privacy by construction

- **Rules out:** a `Secret<T>` flowing into a log, an analytics event, a public field, or a presence channel without an audited declassification.
- **Costs:** a label lattice must be maintained; libraries must be written to be label-polymorphic; declassification needs a capability (`Audit`) and produces records.
- **Enforced by:** information-flow typing (Chapter 17). The specification is careful to bound the claim: the compiler tracks *flows it can see*, which excludes side channels (timing, memory access patterns, model behaviour on encrypted input). Chapter 22 states this as an explicit non-goal.

## 3.7 Local-first by default

- **Rules out:** an application that cannot function without a server for purely local interaction.
- **Costs:** durable local storage, conflict handling for anything replicated, and honest offline UX.
- **Enforced by:** stores being local by default (Chapter 35); `@sync` being opt-in (Chapter 36); and the rule that the runtime MUST NOT report an unavailable network operation as succeeded — a rule that forces the offline state into the type system as an explicit `Result` or queued effect.

## 3.8 Distributed when needed

- **Rules out:** implicit replication with unspecified merge semantics; consistency claims with no protocol behind them.
- **Costs:** the developer must choose `eventual`, `causal`, or `strong`, and must supply merge policies for custom types.
- **Enforced by:** the consistency declaration being part of the store's type-level attributes, checked for known mismatches (for example, a `strong` invariant on a collection whose operations the runtime cannot serialize), and by CRDT semantics in the standard library.

## 3.9 Hardware-aware, not hardware-dependent

- **Rules out:** a product that requires a GPU to start; a shader-only code path that has no CPU fallback.
- **Costs:** optional acceleration requires fallback code that must be tested on the fallback path — the classic "we never run the fallback" bug.
- **Enforced by:** `@gpu`/`@wasm`/`@npu` being *preferences* rather than requirements unless declared `required`, and by the runtime's capability discovery reporting unsupported targets (Chapter 41). Chapter 49 recommends differential testing across fallbacks.

## 3.10 Native web quality

- **Rules out:** a rendering model that turns every control into a canvas; a router that breaks the back button; a component library that discards focus.
- **Costs:** mapping the view tree onto platform semantics restricts what the view facet can do; the compiler must check accessibility obligations (Chapter 32).
- **Enforced by:** the view facet's element vocabulary being semantic, `surface` being the only bridge from 3D to 2D content, and compiler checks for labels, focus order, and landmark structure.

## 3.11 Honest guarantees

- **Rules out:** presenting a runtime check as a static proof; presenting a heuristic as a decision procedure; claiming a probabilistic property as absolute.
- **Costs:** documentation and diagnostics must distinguish check-time from run-time, and must state assumptions. This is why `uid` is described as *extraordinarily unlikely to collide* rather than *impossible* (Chapter 18), and why `@zk` is described as proving the predicate but not the truth of the inputs (Chapter 40).
- **Enforced by:** review discipline, and by the conformance suite's requirement that every diagnostic carry a classification (Appendix F).

## 3.12 Interoperable data contracts

- **Rules out:** hand-maintained version numbers in application source; "schema registry" side channels.
- **Costs:** structural fingerprints must be computed and stored; incompatible changes must fail closed, which means an upgrade can be blocked until an explicit conversion is supplied.
- **Enforced by:** derivation of structural descriptions from types, plus negotiation at connection boundaries (Chapter 37).

## 3.13 Server-produced delivery

- **Rules out:** shipping source and a compiler to end users by default; device-dependent builds; unsigned artifacts.
- **Costs:** a production service to build and secure; a signing and key-management programme; a distribution service with entitlement checks.
- **Enforced by:** the `product` declaration, the production pipeline (Chapter 46), and manifest verification in the client runtime (Chapter 45).

## 3.14 Execution follows responsibility

- **Rules out:** placing privileged logic on the client because it is convenient; placing latency-critical interaction on the server because it is "safer".
- **Costs:** the compiler must prove placement compatibility, which constrains how capabilities are threaded; developers must think about where data lives.
- **Enforced by:** capability-based placement checking (Chapter 41) and the product manifest's permission declarations.

## 3.15 The invariants as a system

The invariants are not independent. Two groupings explain most of the design:

- **Epistemic group (2, 5, 11, 12):** about what the program *knows* and what it merely *asserts*. One type system, safe boundaries, honest guarantees, derived contracts.
- **Authority group (3, 4, 6, 13, 14):** about who may *do* what, *where*. Explicit mutation, explicit effects, privacy, central production, responsibility-based placement.

The Clarity and Web-quality invariants (1, 10) are the *interface* between the language and its users; Local-first, Distributed, and Hardware-aware (7, 8, 9) are the *environmental* stance. A proposed language change should be evaluated against the group it touches: a change that improves ergonomics by weakening the epistemic group is a bad trade even if it looks like a win in isolation — which is exactly the argument that defeated `as`-style casts and implicit replication in earlier designs.

## 3.16 The correctness ladder

The fifteen principles above are enforced at different moments, and the difference matters more than the list itself. Each class of defect is assigned to the earliest stage that can eliminate it: a mechanism that moves work from testing into compilation is worth its cost, and a mechanism that only moves work from one runtime to another is not.

| Defect class | Mechanism | Claim | Eliminated at |
| :--- | :--- | :--- | :--- |
| Ambiguous or unreadable syntax | layout algorithm, LL(k) grammar (Ch. 5) | — | parse |
| Type mismatch | inference and checking (Ch. 10) | S1 | compile |
| Dimensional mismatch | dimension vectors (Ch. 12) | S1 | compile |
| Out-of-range value, provable | SMT discharge of the refinement (Ch. 14) | S2 | compile |
| Out-of-range value, arriving from outside | generated validator (Ch. 14) | S2 | every boundary crossing |
| Aliasing, use after move | ownership and `&mut` lenses (Ch. 15) | S3 | compile |
| Asset duplication or loss | linearity and typestate (Ch. 16) | S3 | compile |
| Ambient authority | effect rows, handler discipline (Ch. 19–20) | S4 | compile |
| Secret reaching a public sink | information-flow lattice (Ch. 17) | S5 | compile |
| Undisclosed disclosure | `declassify` plus its audit record (Ch. 17) | S5 | the call site, at run time |
| Protocol deadlock, role confusion | session projection (Ch. 38) | S6 | compile |
| Definition placed where its authority cannot exist | placement lattice and partition (Ch. 41) | S7 | compile |
| Substituted or tampered artifact | manifest, fingerprints, reproducibility (Ch. 46) | S8 | activation |
| Torn or glitched observer read | transaction and topological commit (Ch. 23) | S9 | commit |
| Replica divergence | CRDT merge (Ch. 36) | S10 | merge |
| Schema drift between versions | structural compatibility, migrations (Ch. 37) | — | compile for declared peers; rejection at the boundary otherwise |
| Malformed model output | grammar-constrained decoding (Ch. 43) | — | decoding, by construction |
| Invariant broken by a too-weak tier | consistency-tier analysis (Ch. 36) | — | compile, for invariants that are declared |

Two readings are worth keeping separate. Read down the column, the table is the language's statement of what it eliminates. Read across the rows, it is a schedule: the rows that stop at *compile* are the ones that cost nothing at run time, and the rows that stop later are the ones that need a boundary, a transaction, a merge, or a verifier in order to stay honest.

What no row contains is as deliberate as what it does. A defect class that names a property of the *world* rather than of the program — performance, availability, whether the operator meant what they wrote, whether a capability holder is trustworthy, whether the compiler itself is correct — is not eliminated by any stage, and §53.2 lists those refusals rather than hiding them. A language that had eliminated everything would have no run time left to run.

---

# Chapter 4. The production, distribution, and execution model

## 4.1 Three roles that must not be conflated

The specification names three responsibilities. This chapter develops each, states its trust properties, and draws the boundaries that the rest of the book assumes.

| Role | Responsibility | Trust property | Typical operator |

![Figure 4.1 — The four roles of the product model and the trust boundary between factory and device.](diagrams/trust.svg)

**Figure 4.1 — The four roles of the product model and the trust boundary between factory and device.**
| :--- | :--- | :--- | :--- |
| **Production infrastructure** (the factory) | Resolve, verify, type-check, test, compile, optimize, package, sign | Holds signing keys; reads source; never receives live user traffic for the product | Platform provider or the product owner's CI |
| **Distribution network** (the dealer) | Store immutable artifacts, enforce entitlement, deliver the right target, support rollout and rollback | Holds no signing keys; may be untrusted for *integrity* because artifacts are signed and content-addressed | CDN / registry |
| **Application infrastructure** (the premises) | Run the product's `service` declarations, own authoritative data, run jobs, enforce authorization | Holds data secrets and credentials; never holds signing keys | The product owner |
| **Client** (the device) | Verify, install, render, interact, compute locally | Untrusted from the server's perspective; must not be trusted with secrets or privileged operations | The end user |

The most common architectural mistake — and the one this model is designed to prevent — is to collapse *factory* and *premises*. A build server that also serves user traffic is a build server whose compromise yields both signing keys and data. The specification's separation is not bureaucratic; it is the mechanism by which key compromise is contained.

## 4.2 The production pipeline

```text
Developer workstation
    │  submit source project + product declaration
    ▼
Production service (build farm)
    │  1. resolve + verify dependencies (lockfile, provenance, vulnerability scan)
    │  2. parse → canonical syntax tree
    │  3. resolve names, generics, traits, product declarations
    │  4. infer/verify types, units, refinements, ownership, resources
    │  5. check effects, capabilities, security labels, data boundaries
    │  6. analyze reactivity, transactions, relations
    │  7. validate protocols; generate @zk circuits
    │  8. lower graphics/spatial/neural/differentiable operations
    │  9. partition into client / server / worker / edge
    │ 10. optimize; emit artifacts
    │ 11. generate manifest + contract fingerprints + permissions
    │ 12. sign (in a signing service, keys never in the builder)
    ▼
Registry / distribution
    │  immutable, content-addressed, entitled, staged
    ▼
Client                                Application server
    │ verify signature + integrity      │ run services
    │ install/cache                     │ authoritative data
    │ load + render + compute locally   │ jobs, integrations, policy
```

Steps 2–9 are the compiler (Chapter 44). Steps 1, 10, 11, 12 are the *production system*, which wraps the compiler in supply-chain controls (Chapter 46). The distinction matters: the compiler is a program with a schema of passes; the production system is a *policy enforcement point*.

## 4.3 What a product artifact actually contains

The specification enumerates six artifact classes. In practice an implementation should treat them as a **manifest plus blobs**:

| Artifact | Contains | Excluded by construction |
| :--- | :--- | :--- |
| Client artifact | Interface code, client-safe logic, styles, assets, wasm/shaders for client targets | Server-only modules, secrets, privileged queries, source maps (separate dev artifact) |
| Portable compute | WASM modules, WGSL shaders, worker bundles | Anything requiring server capabilities |
| Server artifact | `service` implementations, migrations, jobs, integrations | Client rendering code |
| Shared contracts | Typed operations, messages, constraints, fingerprints | Implementation bodies |
| Manifest | Entry points, platform requirements, permissions, asset hashes, signatures, update policy | Build caches, debug symbols |
| Provenance (optional but recommended) | Source revision, builders, inputs digest, SBOM | — |

The **manifest is the security-critical object.** It is what the client reads to decide "am I allowed, able, and willing to run this?" Its fields answer exactly the questions in the fourth column of §4.1: which capabilities does this product request, on which platforms, with what update policy, signed by whom, with what content hashes.

## 4.4 Where execution happens, and why it is a typing question

Placement is the product edition's most novel language-level contribution, because it is expressed *inside the type system* rather than in deployment configuration:

- A function requiring `Storage` with durable, authoritative semantics cannot be placed on a client.
- A function requiring `Gpu` may be placed on a client only if a fallback (or an explicit `required` declaration) exists.
- A component's `logic:` facet lives where its capabilities resolve; its `view:` facet lives on the client by definition.
- A `service` is server-placed by declaration, and referencing a service from a component is a *typed remote call* (Chapter 45), not a network request assembled by hand.

The consequence: **placement errors are compile errors.** "Oops, we shipped a database credential to the browser" is not a possible outcome of a successful production build; it is a type error, or a manifest violation, or a build failure — three independent checks, any one of which is sufficient to stop it.

## 4.5 Updates, rollback, and the offline client

Published artifacts are immutable and content-addressed. An update produces a *new set*; it never mutates bytes a client is running. The client's activation protocol is:

1. Fetch the manifest for the entitled product.
2. Verify signature chain and content hashes.
3. Check platform and capability compatibility against the device.
4. Check contract compatibility against local durable data (Chapter 37) — *fail closed* if incompatible.
5. Stage, then atomically activate; retain the previous known-good artifact.
6. On any failure, continue running the previous artifact and report.

Step 4 is the one most systems omit and most incidents come from. A client that has been offline for six weeks holds data written under an older contract; activating a new client that cannot read that data is a data-loss bug wearing an update's clothing. The specification's `updates: atomic` plus "a client must not silently apply an incompatible update to local data" is the rule; Chapter 37 provides the mechanism.

## 4.6 The development loop

Production is not the only place a build runs, but it is the only place a *shipped* build runs. The recommended development model:

- **Local**: same front end, incremental type checking, fast dev server, hot reload of `view:` and `style:` facets. No signing, no manifest, debug symbols on.
- **Preview**: a full production-shaped build in an isolated environment, with capability handlers substituting mocks (`Random.seeded`, `Net.mock`, `Npu.stub`), so preview deployments cannot touch production data (Chapter 20 makes this a language feature, not a framework convention).
- **Production**: as §4.2.

The invariant to preserve across all three: **the same source must produce the same semantics in each mode.** A preview that behaves differently because its capabilities were substituted is acceptable and desirable; a preview that behaves differently because a *different compiler* was used is a defect.

## 4.7 Applying this chapter's model

Everything that follows can be read as filling in one cell of the following table, which is the book's spine:

| Layer | Question it answers | Chapters |
| :--- | :--- | :--- |
| Surface | How is it written? | 5–9 |
| Types | What can be proven about values? | 10–18 |
| Authority | What may it do, and who says so? | 19–22 |
| Time | When does it run, and in what order? | 23–27 |
| Composition | How are parts assembled? | 28–34 |
| Distribution | What happens when there is more than one copy? | 35–40 |
| Hardware | Where does it run? | 41–43 |
| Production | How does it become a product? | 44–47 |
| Practice | How is it used well? | 48–53 |


---

# Part II — The core language

---

# Chapter 5. Lexical structure, layout, and formatting

## 5.1 Source units

A BetterScript source file is a sequence of Unicode scalar values encoded in UTF-8. Two extensions matter:

- `.bs` — modules: types, functions, components, behaviors, services, products, tests.
- `.bst` — token (theme) modules: design tokens such as colors, spacing, typography, radii, shadows, materials, and motion curves (Chapter 34). A `.bst` file is a module whose top-level declarations are token groups; it can be imported like any other module.

A file MUST begin with an optional module header (`module studio`), then imports, then declarations. The module header is optional when the file name determines the module name; the canonical formatter inserts it for top-level modules and omits it for leaf modules, which keeps diffs small.

***Elaboration.*** Files SHOULD be limited to roughly 400–800 lines. The specification does not mandate a limit; the reasoning is that a reader's ability to hold a module's exports in mind degrades sharply past that point, and small modules make the compiler's unused-code elimination and the production pipeline's per-module caching more effective.

## 5.2 Character set, comments, and whitespace

```
# A line comment runs to the end of the line.

# There is no block comment syntax; comment out with #
# on each line. This is deliberate: unterminated block
# comments are a recurring source of confusion, and
# nested block comments have no standard semantics.
```

- **Comments** begin with `#` and extend to the end of the line. A `#` inside a string literal is ordinary text.
- **Blank lines** are insignificant except inside layout blocks, where a blank line MAY be used to group declarations and MUST NOT affect meaning.
- **Tabs** are forbidden in indentation. The formatter rejects them with a dedicated diagnostic rather than silently converting, because silent conversion makes a file's meaning depend on editor settings.
- **Trailing whitespace** is insignificant and is stripped by the formatter.

The absence of block comments is a deliberate clarity trade. It costs the convenience of commenting out a region, and buys unambiguous lexical structure and a formatter that can never disagree with the parser about where a comment begins.

## 5.3 Layout: indentation defines blocks

BetterScript uses **layout-sensitive syntax**. Eight rules define it.

1. **A block opens with `:` at the end of a line** and continues on the following lines, indented strictly deeper than the line that opened it.
2. **Four spaces per indentation level** is the canonical width. The parser accepts any consistent depth increase, but the formatter normalizes to four. Mixing widths within one file is a warning; mixing within one block is an error.
3. **A block closes** when a line's indentation returns to or below the indentation of the opening line, or at end of file.
4. **Continuation lines** — lines that continue an expression because the previous line ends with an operator, a comma, an open delimiter, or the `and`/`or` keywords — are exempt from block rules. This is what makes the following legal:

```bs
let snap = sin(position.x / 1m * pi)^2
         + sin(position.z / 1m * pi)^2
```

5. **Inline forms** exist for short declarations. A declaration of one line with no block is inline. Where a block form exists, the two MUST be semantically identical (Chapter 9, §9.4).
6. **Explicit delimiters** `(`…`)`, `[`…`]`, and property blocks `:` … (indented `key: value` lines) are available where layout would be ambiguous.
7. **No braces for ordinary blocks.** Braces are not part of the language for grouping statements; `{` and `}` appear only inside string interpolation delimiters and inside record/variant syntax where noted in Appendix A.
8. **A vertical property block is preferred** whenever a node has more than about three properties.

### Why layout rather than braces

Layout-sensitive syntax has a well-known cost: the parse depends on invisible characters, which means tools that reflow text can break code, and copy-paste through media that mangle leading whitespace is dangerous. Languages have adopted it anyway (Haskell, Python, F#, Elm, YAML) because it enforces the property that matters most for review: **the code on screen shows its own structure.** A brace language permits a misleadingly indented block; a layout language cannot.

BetterScript mitigates the standard risks:

- The formatter is canonical and idempotent; there is exactly one formatted representation of an abstract syntax tree.
- Tabs are rejected, so indentation cannot be ambiguous across editors.
- The parser reports the *opening line* of an unterminated or mis-indented block, not merely the offending line, because the common error is a block that was never closed several lines earlier.
- Inline forms mean that a one-liner does not require a block at all, so simple code stays flat.

## 5.4 Identifiers and naming

| Form | Example | Rule |
| :--- | :--- | :--- |
| Value, function, field, parameter | `blocks`, `selected_id`, `parse_intent` | `snake_case` |
| Type, trait, enum case, component, behavior, mixin, product, service | `Block`, `Shape`, `OrbitRig`, `SpatialStudio` | `PascalCase` |
| Module | `studio`, `std/spatial` | `snake_case`, path-separated for standard-library modules |
| Generic parameter | `T`, `E`, `K`, `V` | single uppercase letter, or `PascalCase` if it carries meaning |
| Token group | `StudioTheme`, `color`, `material` | `PascalCase` for the module, `snake_case` for tokens |
| Attribute | `@sync`, `@history`, `@zk` | lowercase; `@server`/`@client`-style placement attributes are reserved (Chapter 41) |
| Lifecycle/event hook | `on click`, `on frame`, `on key(...)` | the hook name is the framework's vocabulary, not an identifier |
| Struct literal field | `Block(id: id, name: …)` | field name is `snake_case` |

Identifiers are Unicode letters, digits, and underscores, must not begin with a digit, and are compared case-sensitively. Keywords (Appendix B) are reserved. The naming conventions are **checked by the linter, not the parser**: the parser accepts `let Selected_Id = 1`, the toolchain warns. This separation matters because a hard syntactic rule would make it impossible to generate identifiers mechanically from external systems' field names without a mapping layer, and mapping layers are exactly the "two descriptions of one fact" problem Chapter 1 named.

## 5.5 Literals

### Numbers and units

A numeric literal is an integer or floating-point value, optionally followed **immediately** (no space) by a **unit suffix**:

```bs
let count = 42
let ratio = 0.9975
let distance = 120m
let duration = 12s
let speed = 120m / 12s            # type: m/s
let mass = 2.5kg
let angle = 45deg
let ratio_hex = 0xCAFED00D        # Random.seeded(seed: 0xCAFED00D)
let bytes = 5mb                   # storage quotas: mb, gb, kib …
```

The adjacency rule is load-bearing: `120 m` is the number `120` followed by an expression `m`, which is a parse error in most contexts and a confusing one everywhere. The suffix is part of the literal token.

Composite units appear in type position and in expressions as products and quotients: `m/s`, `m/s^2`, `m^2`, `kg·m/s^2` (written `kg*m/s^2` in source). Unit arithmetic is checked by the type system (Chapter 12), so `120m * 12s` has type `m*s` and cannot be assigned to `m`.

### Strings

```bs
let name = "Orbital Studio"
let quoted = "He said \"go\" — or did he?"   # escapes: \" \\ \n \t \r \{ \}
let brace = "A literal \{ brace"             # \{ escapes interpolation
let greeting = "Project: {project_name}"     # interpolation of an expression
let computed = "{blocks.len} blocks in {project_name}"
```

- Strings are **Unicode text**, not byte arrays; `str` is a sequence of scalar values with O(1) length for ASCII-only fast paths and O(1) `len` for all strings (length is a stored property of the string's canonical representation).
- **Interpolation** uses `{expr}`. Only *pure* expressions may be interpolated: an interpolation site is a rendering site, and rendering is a public output for information-flow purposes (Chapter 17). Interpolating a `Secret<T>` is therefore an error unless declassified.
- **Bytes** are distinct: `bytes` literals use `b"..."` and are not text. Conversion between `str` and `bytes` requires an explicit encoding call, because "which encoding" is exactly the sort of ambiguous conversion the specification forbids (Chapter 11).
- **Raw strings** are written `r"..."`; no escapes, no interpolation. Useful for regular expressions and for embedding other languages' source.

### Other literals

```bs
let flag = true
let nothing = None
let list = [1, 2, 3]
let map = ["a": 1, "b": 2]
let vec = [0m, 0m, 0m]                 # vec3<m>, from the ascription context
let point = Point(x: 1m, y: 2m)        # struct literal
let chosen = Shape.Cube                # enum case
let c = 'x'                            # char
let col = oklch(65% 0.19 260)          # color, from the color vocabulary
let day = 30d                          # duration literal with day unit
```

Note that `[ … ]` is overloaded by *context* — list, map, or vector — and that this is resolved by the expected type, not by the contents. This is the one place where BetterScript accepts genuine syntactic ambiguity resolved by type-directed elaboration, and it is a deliberate concession to readability: `[0m, 0m, 0m]` reads as a vector, and requiring `vec3(0m, 0m, 0m)` at every site would be noise. The elaboration rule (Chapter 10, §10.6) makes it well-defined: if the expected type is `vec2`/`vec3`/`vec4`, brackets denote a vector literal of that arity; otherwise brackets denote a list, and `[k: v, …]` denotes a map.

## 5.6 The canonical formatter

The toolchain includes a formatter whose output is **canonical**: for any abstract syntax tree there is exactly one formatted text, and formatting a formatted file is a no-op. The formatter's rules are normative for style review and non-normative for semantics. Notable rules:

- One declaration per line unless the declaration is inline by form.
- Property blocks always vertical when there are three or more properties.
- Binary operator chains broken at the operator, with the operator leading the continuation line.
- Import groups sorted by kind (standard library, external, relative), then alphabetically.
- Line length target 90 columns; the formatter will not break a token, a string literal, or an indented block to meet it. Exceeding the target is a style warning, never an error, because the specification explicitly says line length is a guideline.

The last point deserves emphasis because it is a *language-design* statement disguised as a style rule: a formatter that is allowed to fail (by leaving a long line) is strictly better than one that is allowed to mangle, and a language whose style guide is enforced by a formatter has no arguments about style at all.

---

# Chapter 6. Modules, imports, visibility, and dependency resolution

## 6.1 Modules

A module is the unit of compilation, of visibility, and of incremental checking. A module may contain types, functions, components, behaviors, mixins, traits, services, products, sessions, relations, and tests.

```bs
module studio

import { OrbitRig, PlaneDrag } from "std/spatial"
import StudioTheme from "./StudioTheme.bst"

export struct Project:
    id: uid<Project>
    name: NonEmpty
```

The `module` declaration names the module. A module's public interface is exactly its `export`ed declarations; everything else is private to the module. There is no `protected`/`internal` tier: two visibility levels are enough, and a third invites the "which one means what" problem that clearer languages avoid.

## 6.2 The import forms

| Form | Meaning |
| :--- | :--- |
| `import { A, B } from "std/spatial"` | Named imports from a module |
| `import StudioTheme from "./StudioTheme.bst"` | Default/nominal import — the module's exported name binding |
| `import * as spatial from "std/spatial"` | Namespace import (accepted; discouraged in review because it defeats unused-import elimination and makes call sites less legible) |
| `import { type Block } from "./model"` | Type-only import; erased entirely from output where possible |

Import specifiers beginning with `std/` resolve to the standard library (Chapter 48). Specifiers beginning with `./` or `../` resolve to relative module paths. Bare specifiers resolve through the project's dependency manifest (Chapter 46). `std/` is reserved and cannot be shadowed by a local module — a rule that prevents the classic supply-chain attack in which a malicious package registers a name that looks standard.

Imports are **explicit and static**. There is no dynamic `import()` in the language; code splitting is the compiler's decision, driven by reachability and by the `product` declaration's `loading:` policy (Chapter 4). This removes a large class of bugs — a dynamic import is a place where the type checker cannot see the dependency graph — at the cost of making "load this only when needed" a declaration rather than an imperative action. The specification's product model is what makes that trade affordable.

## 6.3 Resolution and the dependency graph

The compiler resolves imports as follows:

1. **Parse** each module to a canonical syntax tree, independently. Parsing is embarrassingly parallel and never requires resolution.
2. **Build the import graph.** Cycles between modules are permitted only for *type* references, never for *value* initialization that would require an ordering. A cyclic value initialization is a compile error reported with the cycle path.
3. **Resolve names** against the imported interfaces. Name resolution is per-module and deterministic: the ordering rules are (a) local declarations shadow imports, (b) imports shadow prelude names, (c) ambiguity between two imports is an error requiring an alias, never a silent first-match.
4. **Check interfaces**, then bodies. Interface checking is what makes incremental builds possible: a module whose interface is unchanged does not force re-checking of its dependents.

***Elaboration.*** An implementation should cache interface hashes per module and re-check only the transitive dependents of changed interfaces. In practice this turns a large project's clean build from minutes into seconds for incremental edits, and it is the single largest developer-experience lever available to a compiler of this shape.

## 6.4 Public interfaces and the "explicit export" rule

A module's exported interface includes, for each exported declaration:

- Its name and kind.
- Its type, with generic parameters (including *inferred* effect rows — Chapter 19).
- For `struct`/`enum`, the field/variant structure, plus which derived operations are provided.
- For `component`, its parameters and its declared `uses { … }` capabilities.
- For `behavior`/`mixin`, their parameters and the surface they require.
- For `service`, its operations and their effects.
- For `product`, its full declaration.

Crucially, the interface also includes the **structural fingerprint** of each data type (Chapter 37). That fingerprint is what makes cross-version compatibility decidable, and it is why "public interface" in BetterScript is a richer notion than "exported symbols".

## 6.5 Unused-code elimination and the artifact boundary

The specification promises that the compiler removes unused code "when it is safe to do so". The safety conditions are worth spelling out, because tree-shaking bugs are common in the wild:

- **Reachability** is computed from the product's entry points (`product.client.entry`, `product.server.services`, plus any declared workers and jobs).
- **Reflection-free:** BetterScript has no runtime name lookup for declarations, so unreachable code has no way to re-enter. The one exception is *protocol dispatch* (Chapter 38), where session types generate dispatch tables that the compiler must treat as roots.
- **Side-effect-preserving:** a top-level `let` whose initializer has effects cannot be dropped merely because its binding is unused. The compiler treats effectful initializers as roots. This is why the effect system matters beyond security: it is what makes dead-code elimination *sound*.
- **Metadata-independent:** pruning must not alter structural fingerprints of exported types, or cross-version compatibility would change depending on build optimization. Fingerprints are computed before pruning.
- **Server/client partition safety:** pruning runs after partition, so a symbol reachable from the server artifact is not removed because it is unreachable from the client artifact.

The last two conditions are the interesting ones, and both exist because of the product model: an optimization must never change a *contract* or a *placement*.

## 6.6 Tests, fixtures, and module-private testing

A module may declare tests. Tests are part of the module's source, are type-checked with it, and are excluded from production artifacts unless the product declares otherwise:

```bs
module studio

# …

test "area is dimensional":
    let a = area(2m, 3m)
    expect a == 6m^2

test "scale rejects out-of-range":
    expect_validation_error:
        let bad: Scale = 9m
```

The `test` declaration is a module-level construct; `expect` and `expect_validation_error` are `std/test` facilities. Chapter 49 covers the testing strategy in depth.

---

# Chapter 7. Declarations and binding forms

## 7.1 The complete set

BetterScript has a small number of declaration keywords, each with one purpose. The full list, with where each is legal, is:

| Keyword | Declares | Legal in | Mutability | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `const` | compile-time or module-level immutable value | module, `logic:` | none | value is fixed at build time where possible |
| `let` | immutable local binding | any block | none | |
| `let mut` | reassignable local binding | any block | reassignment | not reactive |
| `state` | reactive mutable value | `component`, `behavior` | write via assignment | triggers the reactive graph |
| `store` | structured transactional data | `component`, `behavior`, service | transactional | durable and/or replicated on request |
| `derived` | pure computed value | `component`, `behavior` | none | memoized, dependency-tracked |
| `lens` | tracked path to a value | `component`, `behavior` | through `&mut` | used for binding and surgical updates |
| `effect:` | post-commit side effect | `component`, `behavior` | — | runs after the transaction commits |
| `fn` | function | module, `logic:`, `trait`, `service` | — | may be `async`, may declare `uses` |
| `type` | alias or refinement | module, `logic:` | — | `type X = T where P` |
| `struct` | record type | module | — | fields with defaults |
| `enum` | closed sum type | module | — | variants may carry data |
| `trait` | contract over types | module | — | |
| `impl` | trait implementation | module | — | |
| `component` | reusable unit with facets | module | — | public params + `uses` |
| `behavior` | reusable interaction logic | module | — | attachable |
| `mixin` | reusable presentation rules | module | — | parameterized |
| `view` | local sub-view | module, `logic:` | — | composition unit |
| `session` | global protocol | module | — | endpoint APIs generated |
| `rel` | relation | module | — | Datalog-style |
| `service` | server-owned operations | module | — | not shipped to clients |
| `product` | the deliverable declaration | module | — | exactly one per product |
| `tokens` | design token group | `.bst` module | — | colors, spacing, materials |
| `transaction:` | grouped writes | `logic:` | — | atomic commit |
| `handle … with …` | capability substitution | module, `logic:` | — | narrows authority |
| `on …` | event/lifecycle subscription | `component`, `behavior` | — | registered at attach time |

If a construct is not in this table it is not a declaration. In particular there is no `var`, no `class`, no `interface`, no `namespace`, no `function`, no `def`. The absence of synonyms is invariant 1 in practice: one symbol, one meaning, one way to say a thing.

## 7.2 `const`, `let`, and `let mut`

```bs
const gravity: m/s^2 = 9.81m/s^2
const max_retries: u32 = 5

fn process(items: [Item]) -> Result<(), Error>:
    let threshold = gravity * 2s * 1s / 1m      # type inferred: dimensionless ratio
    let mut retries: u32 = 0

    while retries < max_retries:
        match attempt(items):
            case Ok(_): return Ok(())
            case Err(_): retries += 1
    Err(Error.Exhausted)
```

`const` values are evaluated at compile time when their initializer is pure and its effects are compile-time computable (units and literal arithmetic are). A `const` whose initializer requires a capability is a compile error — a constant cannot read the clock, because a "constant" that varies is a lie.

`let` bindings are immutable; `let mut` permits reassignment of the binding. Neither participates in the reactive graph. **`let mut` is not a small `state`.** A component that wants a UI update must use `state`; a local scratch variable must use `let mut`. The distinction is checked: assigning to `let mut` inside an `on` handler does not schedule a render, and the linter warns when a `let mut` is written in a handler that also produces no observable output — a common early mistake.

## 7.3 `state`

```bs
state selected_id: Option<uid<Block>> = None
state command_text: str = ""
state smooth_blend: bool = true
```

`state` is initialized once per instance and is written with ordinary assignment. Every write is a *mutation event* that the reactive graph records and processes at commit time (Chapter 23). The type annotation is required — reactive state has no inference from its initial value, deliberately: a `state` is part of a component's interface to its own logic and to any parent that binds to it, and making it explicit keeps that surface readable.

***Elaboration.*** `state` variables are conventionally initialized to a value that is valid for the *first frame*: the specification permits `None` as an initial value for optional state, but a component that renders `blocks` before its first load SHOULD declare an explicit empty value (`[]`) and a separate `loading: bool` rather than relying on `None` to mean "not yet".

## 7.4 `store`

```bs
store blocks: table<Block by id> = []
@history(limit: 500)
store documents: table<Document by id> = []
@sync(room: "studio:{project_id}", consistency: causal)
store layers: table<Layer by id> = []
```

A `store` is structured application data with transactional updates. Its type must be a *collection* type — `table<T by k>`, `[T]`, `[K: V]`, `Set<T>` — or a `struct` of such types. A scalar cannot be a store: scalars are `state`, and forcing the distinction keeps the transactional machinery (indexes, history, replication) attached to things that can be transactional.

Store operations are transactional by default: a sequence of writes inside one event handler commits atomically, and no observer sees a partial state (Chapter 23, §23.4).

## 7.5 `derived`

```bs
derived progress: f32 = playhead / duration
derived blend_radius: m = if smooth_blend then 0.25m else 0m
derived label: str = "{blocks.len} blocks"
derived impacted: [uid<Block>] =
    match selected_id:
        case Some(root): query(|id| supports(root, id))
        case None: []
```

A `derived` value is **pure**: its body may read `state`, `store`, `const`, other `derived` values, and its own parameters, and may call pure functions. It may not perform effects, allocate unboundedly declared resources, or read capabilities. This restriction is what makes memoization sound and what makes the reactive graph's dependency tracking complete — a pure body's only inputs are the values it read, so recording them is a complete record of its dependencies.

`derived` values are **lazily evaluated and memoized**, recomputed when a dependency's committed value changes (Chapter 24). They are *not* recomputed on every read, and they are *not* recomputed speculatively during a transaction.

## 7.6 `lens`

```bs
lens selected_block: Option<&mut Block> =
    selected_id.and_then(|id| blocks.get_mut(id))

lens playhead_position: &mut s = &mut playhead
```

A `lens` is a compiler-tracked path to one value. It is the mechanism behind `bind:` in the view facet and behind surgical updates: writing through a lens notifies subscribers of that path, not subscribers of the whole store.

The specification is explicit about the limits: *a lens is not a promise that every operation takes constant time*. A lens through a table index is O(1) expected; a lens through a computed search is not. The compiler reports the expected cost class of a lens where it can (Appendix F, diagnostic `L-104`), and the formatter shows it in hover documentation.

## 7.7 `effect:`

```bs
effect:
    Storage.persist(blocks.snapshot())

effect on selected_id:
    Net.track("selection_changed", selected_id)
```

An `effect:` block runs **after the current state transaction commits**, with the committed values visible. It is the only place where a component's logic may perform capability-requiring work in response to state, and it is the reason handlers can stay synchronous and predictable.

`effect on x:` names a dependency explicitly. Without a dependency list, the effect runs after any commit that could have changed a value the body reads — the compiler infers the read set from the body, but an explicit `on` clause is preferred in review because it documents intent and avoids surprise re-runs.

## 7.8 Functions, types, and composition declarations

These are covered in their own chapters: `fn` and generics in Chapter 9; `type`/`struct`/`enum` in Chapters 11–13; `trait`/`impl` in Chapter 28; `behavior` in Chapter 29; `mixin` in Chapter 30; `component` in Chapter 31; `session` in Chapter 38; `rel` in Chapter 39; `service` and `product` in Chapter 4 and Chapter 41.

## 7.9 Declaration order and initialization

Within a module, declaration order is irrelevant for values that have no effects; the compiler forms a dependency order. For `const` and pure `let`, forward references are legal. Within a `logic:` facet, `state`/`store`/`derived`/`lens` may reference each other in any order subject to the acyclicity rule (Chapter 24): a cycle among `derived` values, or between a `lens` and a `derived`, is a compile error naming the cycle. A cycle between a `state` and a `derived` is legal and common (`derived x = f(state)`, and the reverse direction goes through a handler).

## 7.10 Attributes attach to declarations

```bs
@history(limit: 500)
store documents: table<Document by id> = []

@sync(room: "studio:{project_id}", consistency: strong)
store escrow: table<Bond by id> = []
    invariant: escrow.total_locked <= treasury.balance

@npu(prefer: local, max_latency: 40ms)
fn parse_intent(text: str, context: [Block]) -> Result<StudioIntent, InferenceError>
    uses { Npu }
```

Attributes are compiler-recognised properties, not a general macro system. There is no user-defined attribute macro; the set is closed and specified (Appendix C). The rationale is toolability: every attribute has a defined effect on the type system, the runtime, or the artifact, and the compiler can therefore reason about the complete set. A macro system would reintroduce exactly the "compiler cannot see the dependency graph" problem that the missing dynamic import avoids.

---

# Chapter 8. Expressions, control flow, and pattern matching

## 8.1 Everything is an expression (almost)

BetterScript is expression-oriented: `if`, `match`, blocks, and `transaction:` produce values. Statements are expressions of type `()` used for effect.

```bs
let message = if is_saved then "Saved" else "Unsaved"

let status = match selected_id:
    case Some(_): "selected"
    case None: "empty"

fn classify(n: u32) -> str:
    if n == 0: "none"
    else if n < 10: "few"
    else: "many"
```

A block's value is its last expression. `if` without a concluding `else` whose branches produce values is an error, not a silent `()`. This one rule eliminates the class of bug where a branch forgets to return.

## 8.2 Operators and precedence

The operator set is deliberately small.

| Precedence | Operators | Associativity |
| :--- | :--- | :--- |
| 1 (tightest) | `.` (field/method), `()` (call), `[]` (index), `?` (error propagation), `^` (power, right) | left (except `^`) |
| 2 | unary `-`, `not` | prefix |
| 3 | `*`, `/`, `%` | left |
| 4 | `+`, `-` | left |
| 5 | `..`, `..=` (ranges) | none |
| 6 | `<`, `<=`, `>`, `>=`, `==`, `!=` | none (non-chaining) |
| 7 | `and` | left |
| 8 | `or` | left |
| 9 | `??` (optional coalescing) | right |
| 10 (loosest) | `=` (assignment), `+=`, `-=`, `*=` | right |

Three decisions are worth defending:

- **`and`/`or`/`not` are keywords, not `&&`/`||`/`!`.** They read as English, they cannot be confused with bitwise operators (which are `band`, `bor`, `bxor`, `bnot`), and they leave `|` free for its two real uses: closure parameter lists (`|id| …`) and pattern alternatives (`backspace | delete`). The specification uses `|` for both, and the parse is unambiguous because closures appear in expression position and pattern alternatives in pattern position.
- **Comparison does not chain.** `a < b < c` is a parse error. Chained comparison means different things in different languages; in a language with units, `a < b` across incompatible dimensions is already a type error, and silent chaining invites `1m < 2s < 3kg` style mistakes.
- **Assignment is an expression of type `()`, and its value cannot be used.** `x = (y = 1)` is an error. This prevents the assignment-in-condition family of bugs entirely.

Unit-carrying operands are checked by dimension (Chapter 12): `5m + 20cm` is legal (the compiler inserts the conversion), `5m + 45deg` is a compile error. The precedence table is unaffected by units, which is why units can be a type-level concern rather than a syntactic one.

## 8.3 Pattern matching

```bs
match selected:
    case Some(block): inspect(block)
    case None: show_empty_state()

match intent:
    case StudioIntent.Create(shape, name, position, scale):
        blocks.insert(Block(id: uid.new<Block>(), name: name, shape: shape,
                            position: position, scale: scale))
    case StudioIntent.Move(target, offset):
        if let Some(block) = blocks.get_mut(target):
            block.position += offset
    case StudioIntent.Delete(target):
        blocks.remove(target)
    case StudioIntent.NoAction:
        ()
```

Pattern forms:

| Pattern | Example | Notes |
| :--- | :--- | :--- |
| Wildcard | `_` | matches anything, binds nothing |
| Binding | `block` | binds the whole value |
| Constant | `0`, `"ok"` | equality against a literal |
| Tuple/positional | `(a, b)` | fixed arity |
| Struct | `Block(name, shape)` or `Block { name, .. }` | field patterns; `..` rest |
| Variant | `Shape.Cube`, `Option.Some(x)` | closed enums |
| Option sugar | `Some(x)`, `None` | shorthand for `Option.Some`/`Option.None` |
| Alternatives | `backspace \| delete` | same bindings required in each arm |
| Guard | `case Some(x) when x > 0:` | `when` clause |
| Range | `case 0..=9:` | numeric/unit ranges |
| Binding with type test | `case x: Scale:` | refinement narrowing (Chapter 14) |

### Exhaustiveness

Match must be exhaustive over `Option`, `Result`, and user-defined enums, "unless the developer explicitly handles an unknown case." The mechanism for the exception is a `default:` arm:

```bs
match shape:
    case Shape.Cube: "box"
    case Shape.Sphere: "ball"
    default: "other"
```

`default:` is permitted on enums only when the enum is declared `open` (which makes it extensible by any module) — a closed enum with a `default:` arm is a **warning**, because a `default:` over a closed set silently absorbs every future variant, which is precisely the bug exhaustive matching exists to prevent. On `Option` and `Result` a `default:` is an error.

***Elaboration.*** The recommended checking algorithm is *usefulness* checking (Maranget's algorithm, as used by OCaml, Rust, and Elm), which reports not merely "non-exhaustive" but the *witness*: a minimal example of an unmatched value, such as `Shape.Cylinder(_, _)`. Rust's experience is decisive here: witness reporting converts the most frustrating diagnostic in ML-family languages into a usable one.

### Refutable `if let` and `while let`

```bs
if let Some(id) = selected_id:
    blocks.remove(id)

while let Some(frame) = queue.pop():
    process(frame)
```

`if let` is the single-arm case; a missing `else` is fine because no value is required. Assignment-from-matching in `let` position (`let Some(x) = f()` without `if`) is an error: it would be a partially defined binding.

## 8.4 Loops

```bs
for block in blocks key=block.id:
    render_block(block)

for i in 0..10:
    total += i

for [key, value] in map:
    log("{key} = {value}")

while retries < max_retries:
    retries += 1

loop:
    let event = await events.next()?
    if event.is_terminal: break
```

The `key=` clause is not decoration. In a view context, `for` over a collection is a **keyed reconciliation**: the key identifies the element across renders so that state, focus, animation, and DOM nodes follow the element rather than the index (Chapter 32, §32.6). In a non-view context, `key=` is a hint that has no semantic effect and is rejected as an error, so that a copy-pasted view loop cannot silently acquire meaning it does not have.

`break` and `continue` are unlabelled; nested loops that need to exit more than one level use a named block:

```bs
search:
    for row in grid:
        for cell in row:
            if cell.matches(q): break search
```

## 8.5 Error handling

```bs
async fn load_project(id: uid<Project>) -> Result<Project, LoadError> uses { Net }:
    let response = await Net.get("/projects/{id}")?
    response.decode<Project>()?
```

- `Result<T, E>` represents expected failure; `Option<T>` represents absence. They are distinct, and there is no implicit conversion between them: turning a `Result` into an `Option` is an explicit call (`ok()`), because discarding *why* something failed is a decision.
- The `?` operator propagates an error in a function whose return type is a compatible `Result`. "Compatible" permits widening through a declared `From`-style conversion (`impl From<LoadError> for ApiError`), which is how a service method can use `?` on a nested call and still return its own error type.
- `?` is **not** permitted in `derived` bodies or `const` initializers: those contexts have no error channel, so a fallible operation there must be handled explicitly. This is a small rule with a large effect: it stops `derived` values from acquiring hidden failure states.
- Panics exist (`panic("…")`), are intended for invariant violations only, and are a distinct type of failure from `Result`. A panic in a component is caught at the component boundary, rendered as an error state, and reported; it does not take down the client. In a `service`, a panic aborts the request and is logged with a trace.

The `?` operator's soundness requirement is stated in Chapter 26 alongside structured concurrency, because cancellation and error propagation interact: a `?` inside a cancelled scope must yield `Cancelled`, not the error that happened to be in flight.

## 8.6 Closures

```bs
selected_id.and_then(|id| blocks.get_mut(id))
button "Add cube" on:click=(|| add_block(Shape.Cube))
query(|id| supports(root, id))

let scale_by = |factor: f32| |x: f32| x * factor
```

Closures use `|params| body`; a zero-parameter closure is `|| body`. Capture is by move or by shared borrow, inferred from use; a closure that mutates a captured variable requires the enclosing binding to be `let mut` or a `state` write, and is checked by the borrow checker (Chapter 15). A closure may not capture a `Secret<T>` into a context with a lower label (Chapter 17).

Closures are not implicitly `async`. An `async` closure is written `async |x| …` and produces a `Future`; the runtime governs where it may be awaited.

---

# Chapter 9. Functions, generics, closures, and sub-views

## 9.1 Function declarations

```bs
fn area(width: m, height: m) -> m^2:
    width * height

fn move_block(block: &mut Block, next: vec3<m>):
    block.position = next

async fn fetch(url: Url) -> Result<bytes, NetError> uses { Net }:
    Net.get(url).await

export fn format_bytes(n: u64) -> str:
    # …
```

A function signature is: optional `async`, `fn`, name, generic parameters, parameter list, optional return type (default `()`), optional `uses { … }` effect row, then a block or `=`-less inline body. Parameters are `name: type`; there are no default parameter values in functions (defaults exist only in `struct` fields and in component/behavior/mixin parameters, where they describe *configuration* rather than *calls*). The rationale: default arguments pit readability against versioning — adding one changes a call's meaning silently. Configured things get defaults; called things get explicit arguments.

Return type elision is permitted only for `()`. A non-unit function must declare its return type: inference across a function boundary is what makes error messages in large codebases unreadable, and the specification's clarity invariant is explicit about this trade.

## 9.2 Effects in signatures

`uses { Clock, Random }` declares the capabilities a function requires. Effects are inferred *within* a function and checked *at* the boundary: a function may call another that requires `Net` only if its own row includes `Net`, or if it handles the capability locally (Chapter 20). Effect rows are part of the type, participate in subtyping (a function requiring fewer capabilities is usable where one requiring more is expected), and appear in hover documentation.

```bs
fn create_random_block() -> Block uses { Random, Identity }:
    let id = uid.new<Block>()
    let x = Random.range(-4m, 4m)
    Block(id: id, name: "Module", position: [x, 0m, 0m])
```

Note that `uid.new<Block>()` requires `Identity` while `Random.range` requires `Random`: the row is the union of what the body needs, inferred and then displayed. The author does not have to compute the union by hand; the compiler does, and reports it in the editor as an inlay hint.

## 9.3 Generics

```bs
export behavior Selectable<T>(id: T, selected: &mut Option<T>):
    logic:
        on click.stop:
            selected = Some(id)

fn first<T>(items: [T]) -> Option<T>:
    if items.len == 0 then None else Some(items[0])

trait Display:
    fn display(self: &Self) -> str

fn joined<T: Display>(items: [T], sep: str) -> str:
    # …
```

Generic parameters are `<T>`, optionally with trait bounds `<T: Display>`. Where the specification shows generics without explicit bounds (as in `Selectable<T>`), the bound is inferred from use: `selected: &mut Option<T>` and `selected = Some(id)` force `T: Eq + Clone`, and the compiler reports inferred bounds in documentation rather than requiring them in source. This is a deliberate ergonomic choice in the spirit of *let the compiler state what it inferred*, and it has a well-known cost (inferred bounds can surprise on refactor); the specification's answer is that the inferred set is shown in the interface and any change to it is a breaking-change event for the module (Chapter 28, §28.6).

**Monomorphization vs. dictionary passing.** ***Elaboration.*** A compiler targeting WASM and browser runtimes should monomorphize for concrete-type instantiations in performance-critical paths and fall back to dictionary passing for large generic surfaces, to bound code size. The observable semantics must be identical; the choice is an optimization.

## 9.4 Inline and block forms must be equivalent

The specification requires that the parser treat equivalent inline and block forms consistently:

```bs
button.primary "Save" on:click=save

button.primary:
    label: "Save changes"
    disabled: not is_dirty
    on click: save()
```

The equivalence rule is structural: an inline node is **desugared to the block form** before any checking, so there is exactly one internal representation. Consequences:

- There is no "inline-only" or "block-only" feature. Anything expressible inline is expressible in a block and vice versa.
- Formatting decisions cannot change semantics, which is what makes the canonical formatter safe.
- Diagnostics report in the form the author wrote, by retaining source spans through desugaring.

This is a small rule with a large payoff: it removes an entire category of specification drift, namely two code paths through the compiler that must be kept in agreement.

## 9.5 Sub-views

```bs
view ToolButton(label: str, action: fn()):
    button.tool "{label}" on:click=action
```

A sub-view is a parameterized fragment of the view tree, declared near its use. It is a **composition unit**, not a component: it has no `logic:` facet, no state, no capabilities of its own (it inherits the enclosing component's), and no lifecycle. It is the right tool for the "I have a five-line fragment used three times in this component" case, which in other frameworks forces either copy-paste or a premature component extraction.

The distinction between `view` and `component` is one of BetterScript's better ergonomic decisions, because the usual framework pressure is to make everything a component, which then requires state plumbing, prop drilling, and a lifecycle that the fragment never needed.

## 9.6 Calling conventions and the meaning of `&`, `&mut`, and move

| Parameter type | Meaning at the call site | Borrow checker obligation |
| :--- | :--- | :--- |
| `T` | ownership moves to the callee | caller may not use the value afterwards unless `T: Copy` |
| `&T` | shared borrow | no mutable borrow may overlap the call |
| `&mut T` | exclusive borrow | no other borrow (shared or mutable) may overlap |
| `Linear<T>` | move-only resource, consumed | callee must consume or return it on every path (Chapter 16) |
| `Secret<T>` | labeled value | callee's label context must permit (Chapter 17) |

`Copy` types are the primitives, unit-carrying scalars, `uid<T>`, and small structs of `Copy` fields declared `@copy`. Collections, stores, and resources are not `Copy`, which is what makes `blocks.insert(new_block)` a move and forces the author to notice that `new_block` cannot be used afterwards. That noticing is the entire point (Chapter 15).

## 9.7 Higher-order functions and the `fn()` type

```bs
view ToolButton(label: str, action: fn())

fn apply_ops(x: f32, ops: [fn(f32) -> f32]) -> f32:
    let mut acc = x
    for op in ops:
        acc = op(acc)
    acc
```

`fn(A) -> B` denotes a function value. It may capture nothing (a reference to a declared `fn`) or be a closure (in which case the type is `fn(A) -> B` with an inferred capture set, not expressible by the author). Effects of a function value are part of its type: `fn() uses { Net }`. Passing a `fn() uses { Net }` where `fn()` is expected is an error — the callee would silently acquire network authority, which is exactly the invariant-4 leak the effect system exists to prevent.

## 9.8 Documentation comments

```bs
### Computes the area of a rectangle.
### Dimensions must be lengths; the result carries the squared unit.
fn area(width: m, height: m) -> m^2:
```

`###` introduces a documentation comment attached to the following declaration. Documentation is extracted by the toolchain (Chapter 47), type-checked for example snippets where they are marked as such, and shown by the language server. Units in prose are a documentation responsibility that the compiler cannot enforce — with one exception: a doc comment's declared unit in the first line is checked against the signature's return unit by the documentation generator, catching the depressingly common "doc says metres, code returns seconds" error.


---

# Part III — The type system

---

# Chapter 10. Type-system architecture

## 10.1 The design problem

A language that must type application logic, user interfaces, persistence rows, wire messages, distributed protocols, and GPU kernels with one checker faces a genuine tension:

- **Expressiveness** wants dependent types, so that `vec3<m>` and `Scale` and "non-empty" and "this string is a URL" are all *types*.
- **Decidability** wants simple types, so that checking terminates quickly and errors are explainable.
- **Ergonomics** wants inference, so that annotations are rare.
- **Diagnosis** wants annotations, so that errors are local and messages are short.

BetterScript resolves this with a **stratified** type system: four layers, each with a different mechanism, each with a defined cost, each able to fall back to the next.

| Layer | Mechanism | Decision procedure | Fallback |
| :--- | :--- | :--- | :--- |
| L1 — Core | Hindley–Milner-style inference with bidirectional checking (Chapter 10) | decidable, near-linear | requires annotation |
| L2 — Dimensions | Abelian-group exponents over base dimensions (Chapter 12) | decidable, linear arithmetic only | explicit conversion |
| L3 — Refinements | Predicates over a decidable fragment, checked by an SMT solver or by a validator generator (Chapter 14) | semi-decidable; bounded by timeout and fragment | generated runtime validator |
| L4 — Effect/flow/protocol | Rows, label lattices, and session types (Chapters 17, 19, 38) | decidable with declared approximations | runtime enforcement |

![Figure 10.1 — The four layers of the type system, each with its own decision procedure and its own fallback.](diagrams/types.svg)

**Figure 10.1 — The four layers of the type system, each with its own decision procedure and its own fallback.**

The critical property is that **each layer degrades to a runtime check rather than to a compile error or to silence.** An unimplementable refinement does not make the program wrong; it makes the value *validated on entry*. This is invariant 5 ("safe boundaries") and invariant 11 ("honest guarantees") operating inside the type system itself.

## 10.2 Bidirectional checking

Types flow in two directions:

- **Checking** (`expr ⇐ T`): the expected type is known and pushes inward. Used for function bodies (the declared return type pushes in), arguments (the parameter type pushes in), annotated bindings, `struct` field initializers, and view nodes.
- **Synthesis** (`expr ⇒ T`): the type is computed outward. Used for literals, field accesses, calls (from the callee's signature), and most operators.

Bidirectional checking is the standard modern answer to HM's worst ergonomic property — inference that fails far from the mistake. It gives errors at the site of the mismatch, it makes most annotations optional, and it makes the *few* places that require annotations (function parameters, `state` declarations, struct fields) principled rather than arbitrary.

The rules worth stating because they explain observed behavior:

```
Γ ⊢ e ⇐ T     if Γ ⊢ e ⇒ S and S <: T          (subsumption, used sparingly)
Γ ⊢ λx. e ⇐ A → B   if Γ, x:A ⊢ e ⇐ B          (checking a closure against a function type)
Γ ⊢ [] ⇐ vec3<m>    = vector literal of arity 3 (see §10.6)
Γ ⊢ if c then a else b ⇐ T   if a ⇐ T and b ⇐ T
Γ ⊢ match e: … ⇐ T   if every arm ⇐ T
```

Subsumption is applied only at *coercion points* (assignment, argument passing, return), never inside inference of an operator's operands, because unrestricted subsumption destroys inference by making the principal type ambiguous.

## 10.3 What is nominal and what is structural

BetterScript mixes the two deliberately, and the pattern is worth memorizing:

| Nominal (name matters) | Structural (shape matters) |
| :--- | :--- |
| `struct`, `enum` — declared types, opaque outside their module | Contract descriptions derived for the wire (Chapter 37) |
| `uid<T>` — a `uid<Block>` is never a `uid<User>` | Field order in serialization is by name, not position |
| Refinement aliases — `Scale` is not `m` | Error and event payloads at boundaries, which must interoperate with systems that have no notion of BetterScript's names |
| `trait` bounds and `impl` coherence | View node property sets |

The rule of thumb: **inside the program, names are identity; at the boundary, shape is compatibility.** A `Block` is a `Block` because it was declared, not because it happens to have those fields — that is what prevents two independently evolved record types from being silently interchangeable. But the *wire format* of a `Block` is derived from its structure, because the peer on the other side may be a different language entirely, and requiring it to know BetterScript's nominal identity would make interoperability impossible.

## 10.4 Subtyping, variance, and the mutability rule

The subtype relation is small and explicit:

- Numeric widening: `u8 <: u16 <: u32 <: u64`, `i32 <: i64`, `f32 <: f64`, and integer-to-float only through explicit conversion. No `u64 <: i64`, no float-to-integer.
- Unit-compatible: `m <: m` after dimensional equality; `cm` is *convertible* to `m`, not a subtype (Chapter 12).
- Refinement: `Scale <: m`, and `m <: Scale` only with a check. Refinement subtyping is one-directional and never inferred backwards.
- Option/mutability: `&mut T <: &T` (a mutable borrow may be used as a shared borrow), never the reverse.
- Effect rows: `uses {} <: uses { Net }` — fewer effects is a subtype.
- Function types: **contravariant in parameters, covariant in results, covariant in effect rows.** The effect covariance direction is the subtle one: a function that requires *fewer* capabilities can be used where one requiring more is expected, never the reverse.
- Collections: `[T]` is **invariant** in `T`. This is the correct choice given mutable stores: covariant mutable collections are exactly the array-store bug of Java and TypeScript. `Set<T>` and map keys require `T: Eq + Hash`.

Invariance for mutable collections is one of the few places where BetterScript makes a choice that is less convenient and refuses to negotiate. The convenience alternative — covariant reads with a separate writable view — is available to library authors through `readonly [T]`-style traits if needed, but is not the default.

## 10.5 Elaboration and the internal representation

Checking produces an explicitly typed intermediate form. Between surface and core sit:

1. **Desugaring** — inline→block normalization (Chapter 9), `?` to explicit `match` on `Result`, `if let` to `match`, view sugar to node constructors, `and`/`or` to short-circuit trees.
2. **Unit insertion** — each unit literal becomes a `Quantity { value: f64, dim: Dimension }` at compile time and, where an implementation prefers, a plain machine float with the dimension in the type only (Chapter 12, §12.7).
3. **Refinement elaboration** — each place a value enters a refined type gets either a proof-carrying coercion (when the solver discharges the obligation) or a call to a generated validator.
4. **Reactive scoring** — `state`/`derived`/`lens` references are rewritten to graph node identifiers with explicit dependency edges (Chapter 23), so that the runtime never reflects on names.
5. **Effect lowering** — capability calls become operations on explicit handler values passed in the function's implicit environment.
6. **Partition annotation** — each definition is tagged with its target set (client, server, worker, edge) before codegen (Chapter 41).

Because desugaring happens *before* checking and the checks operate on core, there is exactly one meaning for each construct. It also means diagnostics must carry source spans throughout; an implementation that loses spans in desugaring produces the "error in generated code" class of messages, which is the worst possible developer experience and is entirely avoidable.

## 10.6 Type-directed disambiguation of `[…]`

As noted in Chapter 5, brackets are overloaded. The rule:

- If the expected type is `vec2<U>`, `vec3<U>`, or `vec4<U>`, a bracket literal of matching arity is a **vector literal**; element units are unified, so `[0m, 0m, 0m] : vec3<m>`.
- If the expected type is `[T]`, a bracket literal is a **list**.
- If the expected type is `[K: V]`, a bracket literal containing `k: v` pairs is a **map**.
- In `let` position with no expected type, `[…]` synthesizes as `[T]` (list). A vector must be annotated or contextual.
- A mixed literal (`[1, "a"]`) is an error listing the conflicting element types.

This is the only place where BetterScript resolves syntax by expected type, and the language pays for it by making the rule total (every bracket is decidable) and by never guessing: when there is no expected type, the list interpretation is chosen, never a vector.

## 10.7 What the type system deliberately does not include

- **No dependent types.** Length-indexed vectors, singleton types, and proofs as first-class values are out. The cost is that "this list has exactly 3 elements" cannot be expressed as a type; the benefit is that every check is quick and every error is explainable. The three-element case is handled by `vec3`.
- **No higher-kinded types.** Generic abstraction over *type constructors* (`F<_>`) is absent, which means `Functor`-style abstractions are not expressible. This limits library elegance and eliminates a well-known source of incomprehensible errors.
- **No subtyping of records.** A `Block` is not a subtype of a structural record with the fields it happens to possess. Conversions are explicit or derived.
- **No implicit numeric coercion beyond widening.** `1m + 20cm` works because both are lengths; `1 + 1.5` is an error. This is unpopular for thirty seconds and then appreciated forever.

Each omission is reversible in a future edition in the sense that adding a feature is backward compatible, whereas removing one is not. That asymmetry — *be conservative about what you add, permissive about what you keep* — is the right stance for a language that expects to live for decades, and it is why the specification's language has stayed so small while expressing so much.

---

# Chapter 11. Data types and the numeric tower

## 11.1 Primitives

| Group | Types | Notes |
| :--- | :--- | :--- |
| Boolean | `bool` | no truthiness; conditions must be `bool` |
| Signed integers | `i8`, `i16`, `i32`, `i64` | two's complement; `i128`/`u128` reserved, not in the specification |
| Unsigned integers | `u8`, `u16`, `u32`, `u64` | |
| Floating point | `f32`, `f64` | IEEE-754 binary32/binary64 |
| Text | `str` | Unicode scalar sequence; immutable; O(1) `len` and slicing by grapheme cluster where requested |
| Bytes | `bytes` | raw octets; no encoding implied |
| Character | `char` | one Unicode scalar value |
| Temporal | `date`, `time`, `datetime`, `duration` | `datetime` is absolute (UTC-based instant); `duration` is a quantity, distinct from `s` (a unit-carrying number) |
| Color | `color` | colorimetric value with declared space; `oklch(…)`, `oklab(…)`, `srgb(…)`, `p3(…)` |
| Identity/crypto | `did`, `PublicKey`, `Signature`, `hash<T>`, `ZkProof` | Chapter 21 |
| Never | `!` | type of a diverging expression (`panic`, infinite `loop`) |
| Unit | `()` | the empty value type |

Two asymmetries are worth pointing out. First, `datetime` vs `duration` vs `s`: a *timestamp* is not a *length of time*, and neither is a `s`—the last is a dimensionless-in-time quantity that participates in unit arithmetic. Conflating them is one of the most common date-handling bugs, and the type system prevents it.

Second, `hash<T>` is *parameterized by the type it hashes*. A `hash<Design>` cannot be compared with a `hash<Block>`, which prevents the "we compared hashes from two different structures" bug that shows up in every content-addressed system eventually.

## 11.2 The numeric tower

```
        f64
         ▲
        f32
         ▲
   i64 ◀ u64        (no implicit edge between i64 and u64)
    ▲     ▲
   i32    u32
    ▲     ▲
   i16    u16
    ▲     ▲
    i8     u8
```

Widening only, and only when the target can represent every value of the source. Consequences:

- `u32` → `i64` is legal (widening), `u32` → `i32` is not (may be lossy).
- `i32` → `f64` is legal (f64 represents all i32 exactly), `i64` → `f64` is **not** (f64 loses precision above 2^53) and requires `to_f64()`.
- `f64` → `i32` requires `round()`/`trunc()`/`floor()` with an explicit out-of-range policy, because every one of those is a decision.

Arithmetic overflow: integer arithmetic is **checked in debug and in any code path whose governing build profile selects checked arithmetic**; in optimized builds, wrapping must be requested explicitly with `wrapping_add` etc. or the arithmetic is saturated according to the profile. ***Elaboration.*** The specification does not fix a single default; this book recommends checked-by-default for application logic with an explicit `@unchecked_arith` attribute for hot inner loops, in the spirit of "explicit where it matters". A silent-wrap default would contradict the honesty invariant.

## 11.3 Collections

| Type | Semantics | Ordering | Complexity guarantees |
| :--- | :--- | :--- | :--- |
| `[T]` | dynamic list | insertion order | index O(1), push amortized O(1), insert O(n) |
| `[K: V]` | hash map | unordered (iteration order unspecified unless `@ordered`) | expected O(1) lookup/insert |
| `Set<T>` | hash set | unordered | expected O(1) membership |
| `table<T by k>` | keyed collection with declared key, reactive, persistent | by key index | expected O(1) point lookup; see Chapter 18 |
| `Queue<T>` | FIFO | FIFO | amortized O(1) |
| `Grid<T>` | 2D fixed-shape | row-major | O(1) |
| `Rope<str>` / `Text` | large editable text | — | Chapter 32 discusses text editing |

`table` is the most important of these and gets its own chapter (18) because it is where identity, reactivity, persistence, and replication meet. The others are ordinary collections with ordinary guarantees, and the specification is careful to phrase the guarantees as *expected* (hash-based) rather than worst-case, which is the honest description and avoids the classic "we promised O(1) and then someone adversarial found collisions" incident.

## 11.4 Option and Result

```bs
enum Option<T>:
    Some(T)
    None

enum Result<T, E>:
    Ok(T)
    Err(E)
```

Both are ordinary enums in the standard library rather than compiler magic, with three compiler privileges: `?` operates on `Result`; `Some`/`None`/`Ok`/`Err` are available unqualified in pattern position; and exhaustiveness checking treats them as closed. Being library-defined means user code can define its own two- and three-case types without special cases in the compiler, and it means `Option` can gain methods (`map`, `and_then`, `unwrap_or`) as methods rather than as built-ins.

## 11.5 Spatial types

```bs
struct Particle:
    position: vec3<m>
    velocity: vec3<m/s>
    color: color
```

`vec2<T>`, `vec3<T>`, `vec4<T>`, `quat`, `mat3`, `mat4` are parameterized over their *unit* where geometric, and fixed-precision (`f32` by default on GPU paths, `f64` where declared). The element unit participates in type checking:

```bs
let p: vec3<m> = [1m, 2m, 3m]
let v: vec3<m/s> = [1m/s, 0m/s, 0m/s]
let q: vec3<m> = p + v * 2s        # legal: (m/s) * s = m
# let bad = p + v                  # error: vec3<m> + vec3<m/s>
```

This is genuinely useful and genuinely underused in practice. Dimensional vectors eliminate an entire class of graphics and simulation bugs — adding a velocity to a position, forgetting to multiply by `dt`, mixing radians and degrees in a quaternion's angle — and the runtime cost is zero because the dimensions live only in the type.

`quat` is unit-quaternion by construction: constructing a `quat` normalizes or rejects, and `quat` arithmetic preserves unit length within a documented tolerance. The tolerance is part of the specification's honesty: quaternion drift under repeated multiplication is a numerical reality, and pretending otherwise produces the "my model slowly shears over 20 minutes" bug.

## 11.6 Text and encoding

`str` is text. Nothing in the language converts text to bytes implicitly, and nothing indexes a string by byte offset:

```bs
let s = "naïve"
s.len            # number of Unicode scalar values (5)
s.graphemes()    # user-perceived characters ("n", "a", "ï", "v", "e")
s.bytes()        # bytes under a named encoding, e.g. s.bytes(Utf8)
```

`str` is immutable and shares structure; concatenation produces new values but the implementation may use ropes internally without changing semantics. The `Text` type is for large editable documents with cursor-oriented edits (a code editor, a rich-text field), and exists separately because the performance profile of "edit one character in a 5 MB document" is incompatible with immutable flat strings.

***Elaboration.*** Sorting "by `str`" is byte-wise or code-point-wise by default and locale-aware only through an explicit `Collator`, because the default must be deterministic across devices. A locale-sensitive default would make a `table`'s iteration order differ between a user's phone and a server, which is precisely the class of bug the language tries to prevent.

## 11.7 Conversion discipline

| Conversion | Allowed | Form |
| :--- | :--- | :--- |
| Numeric widening | implicit | `u8` → `u32` |
| Numeric narrowing | explicit | `x.to_u8()` returning `Option<u8>` |
| Integer ↔ float | explicit | `to_f64()`, `round()` (with policy) |
| Unit conversion within a dimension | implicit, exact-rational where possible | `5m + 20cm` |
| Unit conversion across dimensions | never | — |
| `str` ↔ `bytes` | explicit with encoding | `s.bytes(Utf8)`, `bytes.decode(Utf8)?` |
| `T` → `hash<T>` | explicit, via a hasher | `hash_of(value)` |
| Refined → base | implicit | `Scale` → `m` |
| Base → refined | explicit or checked | `Scale.try_from(x): Result<Scale, ValidationError>` |
| Struct → structural record | explicit or derived | `to_record(block)` |

The pattern in every row: **implicit when information cannot be lost; explicit when a decision must be made.** That single sentence is the whole of BetterScript's coercion philosophy, and it explains the apparent inconsistency of allowing `5m + 20cm` (no information lost — the conversion factor is exact) while forbidding `i64` → `f64` (information lost above 2^53).

---

# Chapter 12. Units of measure

## 12.1 The problem units solve

Dimensional analysis is one of the oldest forms of mechanical verification. The Mars Climate Orbiter was lost to a pound-seconds versus newton-seconds mismatch; spacecraft, medical devices, and financial systems have all suffered from unit confusion. The error class is characterized by *type-correct but dimension-wrong* computation: `duration` divided by `length` where the intent was `length` divided by `duration`. No ordinary type system catches it, because both are `f64`.

BetterScript makes dimensions part of the type:

```bs
const distance: m = 120m
const duration: s = 12s
const speed: m/s = distance / duration
const area: m^2 = 20m * 19m
const converted: m = 5m + 20cm

# Compile error: length and angle cannot be added.
# const invalid = 5m + 45deg
```

## 12.2 The formal model

A dimension is a vector of exponents over a set of **base dimensions**. BetterScript's standard base set:

| Base dimension | Symbol | Canonical unit |
| :--- | :--- | :--- |
| Length | `L` | metre (`m`) |
| Mass | `M` | kilogram (`kg`) |
| Time | `T` | second (`s`) |
| Electric current | `I` | ampere (`A`) |
| Thermodynamic temperature | `Θ` | kelvin (`K`) |
| Amount of substance | `N` | mole (`mol`) |
| Luminous intensity | `J` | candela (`cd`) |
| Information | `B` | byte (`byte`) |
| Angle | `A` | radian (`rad`) |
| Currency (open) | `C` | per-application, e.g. `usd` |

A dimension is a vector in ℚⁿ over these bases; multiplication adds vectors, division subtracts, and exponentiation scales. Angle is deliberately its **own base dimension** rather than dimensionless, which is a contested choice with a clear payoff: `sin(x)` requires `x: rad`, and passing `45deg` requires the explicit conversion the compiler will insert (`45deg` = π/4 rad, exactly representable as a rational multiple of π). Making angle dimensionless — as SI does formally — would let `sin(45)` (degrees or radians? nobody knows) type-check, and that bug is far more common than the inconvenience of carrying an extra dimension.

Units are *named* elements of a dimension with a conversion factor to the canonical unit:

```bs
unit cm: L = 1/100 m        # exact rational factor
unit km: L = 1000 m
unit ms: T = 1/1000 s
unit deg: A = pi/180 rad
unit px:  L = 1/96 in       # screen units, defined in layout contexts (Chapter 34)
unit rem: L = 16 px         # relative unit; resolved against a layout context
unit fr:  L = 1 fr          # fractional; only meaningful in grid layout
unit usd: C                 # base for currency
```

Conversion factors must be **exact rationals or exact rational multiples of π** to be implicit. `cm` → `m` is `1/100`, exact. `deg` → `rad` is `π/180`, exact as a symbolic multiple. An inexact factor (say, a legacy unit defined by a measured constant) must be applied through an explicit conversion function that documents the rounding.

## 12.3 What is checked

Given `a: Q₁` and `b: Q₂` where `Q` denotes unit-carrying quantities:

| Operation | Requirement | Result |
| :--- | :--- | :--- |
| `a + b`, `a - b` | same dimension (convertible) | the dimension of the wider operand's unit |
| `a * b` | none | dimension product |
| `a / b` | none | dimension quotient |
| `a % b` | same dimension | left operand's unit |
| `a ^ n` | `n` a literal rational | dimension scaled by `n` |
| `a < b` etc. | same dimension | `bool` |
| `sin(a)`, `cos(a)`, `tan(a)` | `A` (angle) | `f32`/`f64` (dimensionless) |
| `sqrt(a)` | dimension exponents all even after doubling check | half dimension |
| `log(a)` | dimensionless | `f32`/`f64` |
| `exp(a)` | dimensionless | `f32`/`f64` |
| format/display | any | `str`, with the unit rendered |

The `sqrt` rule is worth stating because it is where dimensional systems usually cheat: `sqrt(4m^2) = 2m` is fine, `sqrt(2m)` has dimension `m^{1/2}` which BetterScript **permits in principle** (the exponent field is rational) but which appears in no standard unit, so it will propagate as `m^0.5` and fail at any boundary requiring a named unit. Permitting it is better than rejecting it, because rejecting it would make generic numeric code unable to be written once.

## 12.4 Refinements over quantities

The specification combines units with refinements immediately:

```bs
type Scale = m where 0.2m <= self <= 3.0m
type Coverage = f32 where 0.0 <= self <= 1.0
```

`Scale` is a length with a domain constraint. This composition is what makes units *useful* rather than merely correct: a `Scale` cannot be a negative length, a `Coverage` cannot exceed one, and both properties flow into validators, sliders, and serialization (Chapter 14).

## 12.5 Layout and screen units

Screen and layout units (`px`, `rem`, `vw`, `vh`, `fr`, `%`) exist in layout contexts and are deliberately **not** freely interchangeable with physical units:

```bs
style:
    .panel:
        width: 320px
        pad: $space.s4
        max_width: 40vw
        grid: [1fr, 280px]
```

The rationale is that a physical length and a device-independent pixel are different kinds of thing: a 2 cm border is meaningful on a printer and nonsense on a layout engine whose coordinate space is defined by CSS-pixel conventions. Mixing them requires an explicit conversion through a device-metric query, which is the point at which the developer must decide what "2 cm" means on a given display.

`%` and `fr` are *context-dependent* units: they only have meaning inside a layout container that defines the reference. The compiler enforces this by making them available only in `layout:`/`style:` property position within an appropriate solver block (Chapter 34, §34.4).

## 12.6 User-defined units and the registry problem

Applications can define units:

```bs
unit usd: C
unit bps: 1/s          # basis points per second, e.g., interest accrual
unit mol_eq: N
```

***Elaboration.*** Unit definitions are module-scoped and exported explicitly, and a unit's *name* is checked for collision across the whole program after imports, not per module. A program with two conflicting definitions of `ton` (metric vs. short) is rejected at link time with a diagnostic that shows both definitions — a scenario that is not hypothetical, and whose silent resolution would be worse than useless.

## 12.7 Runtime representation and cost

Units are **erased**. A `m` is a machine float at runtime; the dimension lives in the type. This means:

- No runtime overhead for unit-carrying arithmetic in the canonical-unit representation.
- Conversion factors are applied at compile time when exact, and as a multiply when inexact or when the value's unit is not statically known (an un-unit-annotated value read from a boundary).
- Serialization carries the *unit* in the structural description (Chapter 37), so a value written as `cm` is decoded into `m` with conversion, not silently reinterpreted. Getting this wrong is a real incident class: a JSON number that meant metres read as feet.
- Where a value's unit is dynamic (user-selected display unit), the representation carries a runtime unit tag. This is the only case where units cost memory, and it is opt-in by using the dynamic-units API in `std/math`.

***Elaboration.*** The recommended precision policy: `f64` for unit-carrying application quantities, `f32` for vectors on GPU paths, and an explicit `Quantity<f32>` (rather than an implicit downcast) when crossing into a GPU kernel, because a silent f64→f32 truncation in a coordinate system is a visible bug at scale and an invisible one at small scale.

## 12.8 Limits of the dimensional model

Units catch *dimensional* errors, not *semantic* ones. `speed = distance / duration` is dimensionally correct whether the duration is measured in the lab frame or the moving frame; a quantity in euros and a quantity in dollars have the same dimension unless the application defines distinct currency units; and a "temperature difference" and an "absolute temperature" are the same dimension but not the same kind of thing, which is why `std/math` provides distinct `Temperature` and `TemperatureDelta` nominal wrappers.

This is the honest boundary. Units are a *proof of dimension*, and the specification does not claim more.

---

# Chapter 13. Records, variants, and derivation

## 13.1 Structs

```bs
struct Block:
    id: uid<Block>
    name: NonEmpty
    shape: Shape = Shape.Cube
    position: vec3<m> = [0m, 0m, 0m]
    scale: Scale = 1.0m
    anchor: Option<uid<Block>> = None
```

A struct is a nominal product type with named fields. Fields may have defaults; a field without a default must be supplied at construction. Construction is always explicit by field name:

```bs
let b = Block(id: id, name: "New Block")          # shape, position, scale, anchor defaulted
let c = Block(id: id, name: "New Block", shape: Shape.Sphere, position: [1m, 0m, 2m])
```

Positional construction is not permitted. This is a trade of verbosity for readability at the call site, and it is the right trade for data whose fields are frequently of the same type: `Point(1m, 2m)` and `Point(2m, 1m)` are indistinguishable to a reader, while `Point(x: 1m, y: 2m)` is not.

Field defaults are evaluated per construction, not once: a default of `[]` produces a fresh empty list each time. A default that requires a capability is an error (a default must be pure), which prevents the "every constructed value secretly reads the clock" pattern.

**Mutability of fields** is a property of the *borrow*, not the declaration: a `Block` value owned by a mutable binding can have its fields assigned; a `&Block` cannot. There is no per-field `readonly` modifier, because the borrow checker already expresses the distinction and two mechanisms for one property is exactly what invariant 1 forbids.

## 13.2 Enums

```bs
enum Shape:
    Cube
    Sphere
    Cylinder(radius: m, height: m)

enum StudioIntent:
    Create(shape: Shape, name: NonEmpty, position: vec3<m>, scale: Scale)
    Move(target: uid<Block>, offset: vec3<m>)
    Delete(target: uid<Block>)
    NoAction
```

An enum is a nominal sum type. Variants may be nullary (`Cube`) or carry named payloads (`Cylinder(radius: m, height: m)`). Payloads are named, not positional: `Cylinder(radius: 2m, height: 5m)` at the construction site, and patterns may use positional binding shorthand (`case Shape.Cylinder(r, h):`) when the payload's meaning is obvious from context.

**Closed by default.** Matching on a closed enum must be exhaustive. An enum declared `open` permits extension by other modules and therefore permits (and warns about) exhaustive matching degradation. Open enums exist because protocols and plugin interfaces need them (Chapter 37), and they are marked because they give up one of the type system's strongest guarantees.

**No subtyping between enums**, and no "optional payload" sugar beyond `Option`. A variant that may or may not carry data is `Foo(Option<T>)`, explicitly.

## 13.3 Derivation

The compiler can derive a set of operations for a type when the fields support them:

| Derived operation | Requires | Rejected when |
| :--- | :--- | :--- |
| `Eq` | all fields `Eq` | a field is `f32`/`f64` without explicit `@eq_approx(tol:)` |
| `Hash` | all fields `Hash` | a field is `f32`/`f64`, a `Secret<T>`, or a resource |
| `Debug` | all fields `Debug` | a field is `Secret<T>` (would print a secret) |
| `Serialize`/`Deserialize` (canonical) | all fields serializable | a field is a resource (`Linear<T>`), a handler, or a `Secret<T>` without a declared policy |
| `Display` | all fields `Display` | — |
| `Default` | all fields `Default` or have struct defaults | a field is a resource |
| `Ord` | all fields `Ord`, no float fields | floating-point fields |
| `Lens` accessors | — | — |

The rejection rules are the interesting part, and each corresponds to a real hazard:

- **Floats are not `Eq`.** `NaN != NaN`, `0.0 == -0.0` in IEEE, and `1.0 + 2.0 - 3.0 != 0.0` in general. Deriving `Eq` on a struct with a float field produces an equality relation that is not an equivalence relation, which then breaks `Hash`, sets, and map lookups in ways that are almost impossible to debug. BetterScript requires an explicit tolerance: `@eq_approx(tol: 1e-9)` or a wrapper type with a declared semantics.
- **`Debug` on a secret is a leak.** This is the single most common information-flow incident in practice — the value is logged by a `{:?}`-style formatter nobody thought about. Chapter 17 makes it a compile error.
- **Resources are not serializable.** A `Linear<Bond>` represents an obligation that exists in the world; writing it to JSON and reading it back would duplicate it. Chapter 16 develops this.
- **Handlers are not serializable.** A capability handler is authority; serializing authority is how capability systems are broken.

Derivation is opt-in per operation, with a shorthand:

```bs
@derive(Eq, Hash, Debug, Serialize)
struct Layer:
    id: uid<Layer>
    name: NonEmpty
    opacity: f32          # error: f32 with derived Eq — use @eq_approx
```

***Elaboration.*** Where a whole program wants a default policy (derive `Eq`, `Hash`, `Debug`, `Serialize` for every eligible struct), the specification permits a project-level `@derive_default(…)` policy attribute in the module manifest. This is a build policy, not a language change, and its output must appear in the module's interface so that a change of policy is visible as an interface change.

## 13.4 Canonical serialization

Derived serialization has a **canonical form**, which matters for hashing, signatures, and content addressing:

- Struct fields are ordered by **field name in code-point order**, not declaration order. Reordering fields in source therefore does not change the wire format or the fingerprint — a small rule that removes an entire class of spurious "released a breaking change by moving a line" incidents.
- Units are carried as a unit tag plus a canonical-unit value, so `1m` and `100cm` serialize identically (`1.0` with unit `m`).
- Absent optional fields are omitted; `Some(None)` and absent are distinct in the encoding.
- Maps serialize key-sorted, since iteration order is unspecified.
- Floats serialize as IEEE-754 bit patterns in a canonical width (f64), with `NaN`, `±0`, and `±∞` having defined encodings.
- No field-name abbreviations, no implicit type coercion at decode time.

Canonical form is what makes `hash<T>` meaningful: two structurally equal values hash identically regardless of how they were constructed. Without it, content addressing is unreliable, and content-addressed systems that skip canonicalization eventually discover hash collisions between semantically identical objects — which then look like integrity failures.

## 13.5 Structural description and fingerprints

From any serializable type the compiler derives a **structural description**: a deterministic, order-normalized summary of fields, variants, units, refinements, and labels. Its hash is the type's **fingerprint** (Chapter 37). The description is what peers exchange to decide compatibility, and the fingerprint is what the product manifest embeds.

The derivation is stable across builds (no dependency on declaration order, no pointer addresses, no compiler version in the digest), which is a hard requirement: a fingerprint that changes when the compiler is upgraded makes every deployed client incompatible with every server, which is the update-mechanism failure mode that takes products down.

---

# Chapter 14. Refinement types and boundary validation

## 14.1 The core idea

A refinement type is a base type plus a predicate over the value:

```bs
type Scale = m where 0.2m <= self <= 3.0m
type Coverage = f32 where 0.0 <= self <= 1.0
type NonEmpty = str where self.len > 0
type Percentage = f32 where 0.0 <= self <= 100.0
```

`self` denotes the candidate value. The predicate is checked in two ways depending on what the compiler knows:

1. **Prove** — when the compiler can discharge the predicate from available facts (literal bounds, a previous check, a branch condition), no code is emitted.
2. **Validate** — when it cannot, and a value crosses a boundary, the compiler emits a validator and the result is a `Result`-typed failure.

This is the *liquid types* idea (Rondon, Kawaguchi, Jhala) in a practical, deliberately limited form: predicates come from a decidable fragment (quantifier-free linear arithmetic over reals/integers, string length and prefix/suffix, set membership, enum membership, and conjunctions/disjunctions/negations thereof), checks are discharged by an SMT solver with a per-obligation timeout, and *failure to decide is not failure to compile* — it degrades to a validator.

## 14.2 Where proofs come from

```bs
const normal_scale: Scale = 1.5m           # proved: 0.2 <= 1.5 <= 3.0 by arithmetic

fn clamp_scale(x: m) -> Scale:
    if x < 0.2m then 0.2m
    else if x > 3.0m then 3.0m
    else: x                                 # proved on this branch: bounds hold

fn scaled(block: Block, factor: Scale) -> m:
    block.scale * factor                    # both sides carry refinements
```

The solver's inputs are *facts in scope*: refinements on parameters, branch conditions, and the results of previous checks. A `match` arm binds facts (`case Some(x) when x > 0:` gives `x > 0` to the body). A failed proof attempt is not an error; it produces a validation site, which the IDE shows as an inlay annotation so that the developer can see exactly where proofs became checks.

***Elaboration.*** The recommended default solver timeout is 200 ms per module with a per-obligation cap of 1 s, all results cached by obligation hash (which makes incremental builds cheap). Obligations that time out are recorded and reported at the end of a build so that the developer knows the validator count — a *quality metric*, not an error. Teams should track that number over time; a rising count means the refinements have outgrown the fragment.

## 14.3 Boundaries force validation

The specification's rule is unambiguous: *"Invalid external data becomes a typed validation error; it is never accepted merely because its source claimed to have the correct type."*

The boundary set is closed and enumerable, which is what makes the rule enforceable:

| Boundary | Validator is emitted |
| :--- | :--- |
| HTTP request body / query / path parameter | yes, on decode |
| WebSocket / WebRTC / protocol message | yes, on decode |
| Replicated store delta from a peer | yes, on merge |
| Durable storage read (from a prior version) | yes, when the contract changed |
| Form field submission | yes, on submit |
| File/stream ingest | yes |
| Device/sensor reading | yes |
| Model output (structured decode) | yes (Chapter 43) |
| `Storage`/`Net` capability results typed as a refined type | yes |
| `unsafe` interop boundary (JS/WASM calls in) | yes |

And the non-boundaries:

| Context | Validator emitted |
| :--- | :--- |
| Literal construction in pure code | no (proved or rejected at compile time) |
| Function-to-function passing of an already-refined value | no (refinement is carried by the type) |
| Deserialization of a value the program itself just serialized | no, *if* the compiler can see both ends in the same artifact (an optimization with a correctness obligation) |

The last row is the interesting one: the compiler may skip a validator only when it can prove the value came from a value of the same type in the same version of the same artifact. Across artifacts, across versions, or across trust boundaries, validation is mandatory.

## 14.4 Validation is a first-class value

Validators are values of type `Validator<T>`, usable and composable:

```bs
let v: Validator<Scale> = Scale.validate
match v.check(user_input):
    case Ok(scale): apply(scale)
    case Err(e): show_error(e.summary, at: e.path)
```

`Validator<T>` composes: `Validator.all([...])`, `Validator.optional`, `Validator.list`, and struct-derived validators that report **all** failing paths rather than the first. This matters for forms: a form with four invalid fields should mark four fields, and a validator that stops at the first error forces the user into a serial fix loop.

Validation errors carry a *path* (`order.items[3].quantity`), a *rule* (the failing predicate, rendered), and a *message template*. The path is what lets the view facet attach the error to the right field automatically (Chapter 32, §32.6).

## 14.5 Refinements flow into interfaces

The specification's most under-appreciated claim is that refinement information is *reusable by the interface layer*:

```bs
field label="Scale":
    slider bind=&mut block.scale
```

The `slider` node needs `min`, `max`, and a step. Because `block.scale: Scale` and `Scale = m where 0.2m <= self <= 3.0m`, the compiler supplies `min = 0.2m`, `max = 3.0m` automatically, and the slider cannot produce an out-of-range value *by construction* — not because a validator rejects it afterwards, but because the control's range is the type's range. When the type changes, the control changes. There is exactly one description of the constraint.

The same flow applies to:

- **Network decoding**: the decoder applies the predicate before accepting (Chapter 37).
- **Database constraints**: the server artifact emits the predicate as a column constraint where the store is durable and the backend supports it (Chapter 35).
- **Documentation**: the generated docs state the constraint once.
- **Test generation**: property tests sample the refined domain (Chapter 49).
- **Zero-knowledge circuits**: a refinement is a natural predicate to prove (Chapter 40).

This is invariant 2 doing real work rather than being asserted.

## 14.6 What refinements cannot do

- **No relational refinements.** `type Interval = ... where self.start <= self.end` — a predicate about *two fields* — is not expressible in the fragment. The workaround is a smart constructor (`Interval.new(start, end) -> Result<Interval, _>`), and the specification is silent on whether relational refinements will be added. ***Open question.*** A restricted relational form (linear inequalities between fields of the same struct) would cover most of the demand at the cost of a much harder solver interaction. → **Closed in edition 3** (P3, §56.1): linear difference atoms are admitted, decided by cycle detection in polynomial time and reported with a witness; products of variables and disjunctive relations stay refused (R3).
- **No quantified refinements.** `[T] where all(self, |x| x > 0)` is not in the fragment. Lists of refined elements (`[Positive]`) express the common case.
- **No refinement on `f64` equality/identity.** Predicates are inequalities and membership; exact float equality is not offered, consistent with §13.3's rejection of derived `Eq` on floats.
- **Refinement is not a security label.** `Secret<T>` and `T where P` are orthogonal: a value can be both, and the compiler tracks them separately.

## 14.7 The cost, honestly

Refinement checking costs build time (solver calls), code size (validators), and developer attention (the fragment's boundaries are visible in error messages). The mitigations are caching, a bounded fragment, and a documented fallback that is *correct by default* — a validator, not an assumption. The failure mode this design is built to avoid is the one liquid-type systems have historically hit: using predicates the solver cannot decide, which produces either a build that hangs or a system that silently assumes.

Chapter 49 discusses how to test validators, and Chapter 53 states the soundness claim precisely: **no value of a refined type exists in the program that has not been either proved or validated.** That is a strong and checkable property, and it is stronger than anything a schema-plus-assertions stack can claim.


---

# Chapter 15. Ownership, borrowing, and lenses

## 15.1 Why a reactive language needs ownership

It is fair to ask why a language that mostly manipulates a reactive graph, whose values are copied into state and rendered to the DOM, needs a borrow checker at all. Applications written in managed languages seem to survive without one.

Three forces make ownership load-bearing here:

1. **Mutation discipline.** Reactive state is shared by construction: a handler mutates it, a derived value reads it, a lens binds it into a control, an effect persists it. Without a rule about who may mutate what and when, the reactive graph's guarantees (no partially observed state, no stale dependency edges) become unenforceable.
2. **Resource safety.** Moves and linearity (Chapters 15, 16) are what make "a payment authorization is used exactly once" a checkable property rather than a comment.
3. **Zero-copy performance on the client.** A language that must run on a phone and hand data to WebAssembly and WebGPU without copying needs precise ownership information; garbage-collected aliasing everywhere would force copies at every boundary.

BetterScript's borrow checker is **region-free and NLL-style**: it tracks borrows as live ranges inferred from use rather than lexical scopes, using a middle-end IR with explicit, ordered borrow regions (the "polonius" formulation: a loan is live at a program point if it may be dereferenced later *on some path*). Lifetimes are not user-writable; they are inferred and appear only in diagnostics.

***Elaboration.*** Not exposing lifetime annotations is a significant ergonomic decision. Rust's lifetimes are famously what makes the language hard, and they are largely needed to express zero-copy borrows across *long-lived data structures*. BetterScript's data lives in reactive containers with observable identity, so most values that Rust expresses as borrows are here `uid<T>` handles into a store — a design that removes the need for lifetimes while keeping ownership of the *value stored*.

## 15.2 The rules

For every value there is exactly one owner. Relationships:

| Operation | Effect | Checked |
| :--- | :--- | :--- |
| `let y = x` where `x: T` and `T` is not `Copy` | ownership **moves** | `x` is unusable afterwards |
| `let y = x` where `T: Copy` | copies | none |
| `&x` | shared borrow | no mutable borrow may be live concurrently |
| `&mut x` | exclusive borrow | no other borrow may be live concurrently |
| passing `T` to a function | moves | caller's binding is dead |
| passing `&mut T` | exclusive borrow for the call | aliasing forbidden for the call's duration |
| returning `&T` from a function | borrow of an input | caller's lifetime must cover the use |
| storing `T` in a `store` | moves into the store | the store owns it; the original handle is `uid<T>`, not `T` |

Reassignment `x = y` drops the old value of `x` (running its destructor) and moves `y` in.

The **two-phase/reborrow rule** allows the common nesting pattern without ceremony: `blocks.get_mut(id)` returns a temporary `&mut Block` that is reborrowed for the duration of the statement, so `blocks.insert(...)` can be called afterwards without an error. Getting this right in the implementation is what stops a language from being unusable in practice; Rust's two-phase borrows exist for exactly this reason.

## 15.3 Mutation in a reactive context

The reactive layer has its own aliasing discipline, layered on top:

- **`state` writes are exclusive at commit granularity.** Two handlers cannot interleave writes to the same `state` within one transaction; the runtime serializes commits.
- **A `derived` may read any `state`/`store`; a `derived` may never write.** Enforced structurally: `derived` bodies have no `&mut` access at all.
- **A `lens` is an exclusive path during its use.** Two live lenses to overlapping paths cannot both be mutable; the compiler proves this by pointing at the path expressions.

```bs
fn bad(blocks: &mut table<Block by id>, a: uid<Block>, b: uid<Block>):
    let x = blocks.get_mut(a)
    let y = blocks.get_mut(b)      # error if a and b could be equal (they can)
    x.position = y.position
```

This is a real restriction, and the language gives a real workaround: **the table is the unit of borrowing, and `get_mut` borrows the table.** To mutate two elements, either sequence the operations or use a transaction with an explicit read-then-write pattern. The diagnostic names the fix (`O-320: two overlapping mutable paths into the same table; consider a transaction or a snapshot`), because a good diagnostic is the difference between a language that feels principled and one that feels obstructive.

***Elaboration.*** The recommended implementation supplies `table.modify(k, |v| ...)` for in-place updates without exposing a borrow, which covers the majority of the multi-element mutation cases.

## 15.4 Lenses as first-class paths

A **lens** is a compiler-tracked path: `&mut active.position`, `&mut block.scale`, `selected_id.and_then(|id| blocks.get_mut(id))`.

Lenses serve three purposes:

1. **Binding**: `input bind=&mut block.name` — the control reads and writes exactly that path.
2. **Granular invalidation**: subscribers to `blocks[x].name` are notified when that path changes, not when the table changes (Chapter 24).
3. **Explicit mutation**: a function that takes `&mut Block` and writes `block.position` documents a mutation in its signature.

A lens must be **deterministic and stable**: for the same store state, the path must resolve to the same location. A lens through a *search* (`first_match(|b| …)`) is legal but resolves to whatever matches at the time, and the compiler reports it as an *unstable lens*; binding an input to one is a diagnostic (`L-211`) because the input would silently retarget when the match changed.

```bs
lens selected_block: Option<&mut Block> =
    selected_id.and_then(|id| blocks.get_mut(id))
```

An optional lens is the standard way to bind "the currently selected thing". `bind=` on an `Option`-lens produces a control that is disabled (or absent) when `None` — the specification's `match selected_block` example makes this explicit at the view level, and the binding form is shorthand for the same thing.

## 15.5 Cost classes

The specification is careful not to promise constant time. The documented cost classes:

| Lens form | Cost class | Notes |
| :--- | :--- | :--- |
| `&mut state_var` | O(1) | direct slot |
| `&mut table[k].field` with the declared key | expected O(1) | hash/slot map on the declared index |
| `&mut table[k].field` where the declared index is not the accessed key | O(n) scan, or O(1) if a secondary index exists | Chapter 18 |
| `&mut list[i]` | O(1) for vector-backed; O(log n) for rope/persistent | implementation detail of the backend |
| lens through a closure/search | O(cost of the search) | flagged as unstable |

The compiler shows the class in hover and lists *changed* cost classes as a breaking change in the module interface (a lens that was O(1) becoming O(n) is a performance regression the type system can see).

## 15.6 Why not garbage collection for everything

***Elaboration.*** An implementation may use reference counting or a cycle collector *inside* the runtime's own bookkeeping (the reactive graph, subscriptions, handler tables), and the specification's ownership rules govern *values in the language*. The distinction matters because the reactive graph is a cyclic structure by nature (a component holds subscribers that point back to it), and ownership rules alone would make it unrepresentable without weak handles. The runtime uses:

- **Owned values** in the language (deterministic destruction).
- **Weak references** for graph edges that must not keep a node alive (subscriber→owner).
- **Explicit scope teardown** for lifecycle (Chapter 25), which is where cycles are broken.

This hybrid is what allows deterministic cleanup (an `effect` that closes a socket runs at unmount, not at "some GC point") while keeping the graph tractable.

---

# Chapter 16. Resources, linearity, and typestate

## 16.1 The motivating problem

Some values must not be duplicated and must not be dropped. A payment authorization, a lease on a physical asset, an escrowed bond, a one-time receipt, a file handle that must be closed, a lock that must be released — each of these has an obligation attached, and the obligation is *not* about the bits.

The classic example in the specification:

```bs
fn place_bid(amount: usd, bond: Linear<Bond>) uses { Net }:
    BidAward.at(issuer).send(
        Sealed(commit: Pedersen.seal(amount), bond: bond)
    )
```

The `Bond` is a resource. Passing it to `send` consumes it. It cannot be used afterwards, it cannot be copied, and a path that *fails to consume it* is a compile error.

## 16.2 The three disciplines

BetterScript distinguishes three ownership disciplines, chosen by the type:

| Discipline | Duplicable | Droppable | Declared as | Use for |
| :--- | :--- | :--- | :--- | :--- |
| Affine | no | yes (implicitly) | default for non-`Copy` types | most data |
| Linear | no | **no** — must be consumed | `Linear<T>` | resources with an obligation |
| Copy | yes | — | `@copy` or primitive | small values |

"Affine" means *may be used at most once*; "linear" means *must be used exactly once*. BetterScript's default is affine (dropping a value is fine, which matches the 99% case of ordinary data), and `Linear<T>` opts into the stronger discipline. This is the right default for ergonomics and the wrong one for security-critical resources, which is why the type is explicit and why the standard library returns `Linear<T>` for anything with an obligation.

## 16.3 Consumption and the "must release" rule

```bs
struct FileHandle:
    @linear
    fd: i32

impl FileHandle:
    fn close(self: Linear<FileHandle>) -> Result<(), IoError>:
        # …
```

A `Linear<T>` value must be consumed on every path. The check is a flow analysis over the function's control-flow graph: at every exit (including `return`, `?` propagation, `break` out of a loop, and the implicit end of the function), each linear value must have been consumed or explicitly returned. The compiler reports *the specific path* that leaks:

```
error O-301: linear value `bond` is not consumed on this path
   → place_bid(amount: usd, bond: Linear<Bond>)
   note: 3 exit paths from this function; this one exits here
     at line 12: return AwaitConfirmation(...)
   help: return the bond to the caller, or consume it with `Bond.escrow(bond)`
```

Reporting the path, not just the function, is what makes linearity usable; "this function does not consume its argument" without a path is a puzzle, and puzzles get worked around with an `unwrap`-style escape hatch that defeats the discipline.

## 16.4 Why linearity rather than a runtime check

A runtime "used twice" check (a flag on the value) catches duplication but not *leakage*, and it fails at run time, in production, on a path that was hard to test. Linearity catches both statically, and — crucially — it forces the *design* question ("what happens to this on failure?") to be answered in code rather than in a meeting.

The specification is careful about what linearity does **not** prove:

> *"This reduces double-use and resource-leak errors without pretending that a type system can guarantee the behavior of an external institution."*

That sentence is the honest boundary. A `Linear<Bond>` proves the program consumed the bond exactly once. It proves nothing about whether the counterparty honours it, whether the escrow contract is solvent, or whether the network delivered the message. Chapter 22's threat model restates this as a rule: *type-level properties are about the program, not about the world.*

## 16.5 Typestate

A related but distinct discipline: values whose *type changes* as they progress through a protocol.

```bs
struct Draft:
    content: str
    @state(Next = Review)

struct Review:
    content: str
    reviewer: Option<did>
    @state(Next = Published, Rejected = Draft)

struct Published:
    content: str
    at: datetime
```

A function that takes `Draft` cannot be given a `Published`; a transition is a function from one typestate to another:

```bs
fn submit(d: Draft) -> Result<Review, SubmitError>:
    if d.content.len == 0: Err(SubmitError.Empty)
    else Ok(Review(content: d.content, reviewer: None))
```

Typestate is the right tool for workflows that must not be performed out of order: a document cannot be published before review, an order cannot be shipped before payment, a build cannot be signed before it passes checks (Chapter 46 uses exactly this discipline in the production manifest's lifecycle).

***Elaboration.*** Typestate is *not* the same as a session type (Chapter 38). Typestate is a per-value property enforced within one program; a session type is a multi-party protocol enforced across programs. Using typestate where a session type is needed produces a protocol that only one side believes in — a mistake that shows up as "the client and server disagree about what the sequence is", which is precisely what session types exist to prevent.

## 16.6 Resources in the reactive and distributed settings

Two interactions deserve explicit rules:

- **Resources cannot be stored in replicated stores.** A `Linear<T>` inside a `@sync`-annotated store is a compile error. Replication duplicates values by definition, and a duplicated obligation is exactly what linearity forbids. Where a replication-like workflow needs to represent an obligation, it must be represented as a *claim* with an explicit token and an external arbiter (the `strong` consistency mode of Chapter 36 is where such arbiters live).
- **Resources survive across `await` and hold their consumption obligation.** An `async fn` that takes `Linear<T>` and awaits must consume it on every path through the await, including the cancellation path. Cancellation of a task holding a linear value invokes its `on_cancel` handler if declared, else the program is rejected at compile time with a diagnostic naming the await point. This is a subtle rule, and it is the correct one: structured concurrency (Chapter 26) makes cancellation normal, and a discipline that ignores cancellation leaks on every cancelled request.

## 16.7 The capability connection

There is a deep structural similarity between linearity and capabilities (Chapter 20): both are values whose *possession* confers something, both must not be duplicated, and both are attenuated by wrapping rather than by mutating. The specification exploits this: a capability is a `Linear`-like value in the sense that it cannot be forged, and a delegated capability is a *new* value derived by attenuation, never a mutation of the original.

The difference: capabilities are often *copyable within a trust domain* (a component may hold one and pass it to a child, which is delegation) while resources are strictly single-use. That is why the two have separate types (`Cap<T>` and `Linear<T>`) with separate rules, even though the underlying intuition — possession, not naming, confers authority — is shared.

---

# Chapter 17. Information-flow typing

## 17.1 The model

Values carry **security labels** drawn from a lattice:

```
         Top (joins everything above; unusable)
                        ▲
                     Secret
                        ▲
                    Internal
                        ▲
                     Public
```

The lattice order is *confidentiality*: `Public ⊑ Internal ⊑ Secret`. Labels compose in the obvious way:

| Expression | Label |
| :--- | :--- |
| literal, constant | `Public` |
| `classify(x)` | the label the enclosing context declares |
| `a + b` | join(label(a), label(b)) |
| `f(x)` where `f` declares `secret` | join of argument labels |
| struct field access | label of the struct |
| `declassify(x, …)` | the declared target label, audited |

The typing rule is the classic **noninterference** discipline: a value with label `L` may only flow into a context whose required label is `L` or higher. Writing a `Secret<T>` into a `Public<str>` (a log line, a public field, an analytics event, a presence channel, a rendered string) is a compile error.

```bs
let private_design: Secret<Design> = classify(design)
```

```bs
fn share_design(d: Secret<Design>, firm: did) uses { Audit, Net }:
    let approved = declassify(d, to: firm, ttl: 30d)
    Net.send_encrypted(firm, approved)
```

## 17.2 Sinks, sources, and the fail-closed rule

The value of an information-flow type system is entirely determined by how completely it enumerates the places data can *leave*. BetterScript's sink set is closed and specified:

| Sink | Rule |
| :--- | :--- |
| `log`/`trace`/diagnostics | `Public` only; a `Secret` requires an explicit declassify-and-redact call |
| Analytics/telemetry APIs | `Public` only |
| Presence channels (`@sync(mode: presence)`) | `Public` only |
| `Display`/`Debug` derivation | labels preserved; `Debug` on a `Secret` rejected (§13.3) |
| Network send | label must be permitted by the channel's declared policy; encrypted channels to a named principal MAY accept `Secret` with an audit record |
| Storage | label is preserved in the stored record and re-established on read |
| Rendered output (string interpolation in a view) | `Public` only |
| Error messages thrown to a client | `Public` only (with a separate `internal_detail` channel for operators) |
| Model prompts (Chapter 43) | label of the prompt is the join of its parts; remote inference requires an explicit grant |
| Crash reports | `Public` only; stack traces are redacted by the runtime |

The last three rows are where real incidents live. An error message that includes a database row, a stack trace that includes a local variable holding a token, a prompt that includes the user's private document — all of these are information-flow violations that no type system catches unless the sinks are in the type system. That is the entire argument for putting labels in the *language* rather than in an annotation convention: a convention is advisory at every sink.

## 17.3 Declassification

Declassification is the deliberate, audited, scoped release of information. It is the only way a `Secret` leaves the secret domain, and it requires:

- **A capability**: `uses { Audit }`, so a component that cannot audit cannot declassify.
- **A recipient or audience**: `to: firm`.
- **A lifetime**: `ttl: 30d`.
- **A record**: an `AuditRecord` is produced, with the value's fingerprint, the recipient, the time, the reason, and the declassification's identifier.

```bs
let approved = declassify(d, to: firm, ttl: 30d) 
```

The design has three properties worth defending:

1. **It cannot be silent.** There is no `as Public` cast; there is a call that is visible in review and produces an audit record.
2. **It is time-bounded.** A declassification with no expiry is refused; the default TTL comes from policy, not from the call site.
3. **It is purpose-bound.** ***Elaboration.*** The specification's `declassify` takes a recipient; the recommended implementation also takes a `purpose:` string drawn from a declared enumeration, because "who may see this" and "what for" are different questions and compliance regimes ask both.

## 17.4 Where labels are inferred, and where they are declared

Labels are inferred through expressions and *declared at boundaries*:

```bs
fn process_intake(form: FormData) -> Secret<Intake>:
    Secret(Intake(
        name: form.name,          # form data enters as Secret by policy
        budget: form.budget,
    ))
```

The boundary's label is a **policy declaration**, not an inference: a form submission is `Secret` because the deployment says so, and that policy lives in a declared `Policy` block (Chapter 22) rather than being sprinkled through code. Changing the policy is a reviewed change to one declaration, and the compiler re-checks every flow.

***Elaboration.*** The recommended default policy for a web product is: user-submitted content is `Internal`; anything identifying a person or a commercial term is `Secret` when the product's data classification says so; model outputs inherit the join of their prompt's labels and are `Internal` unless the model is local and the prompt was `Public`. These defaults must be *written down per product*, because the type system can only enforce a policy that is declared somewhere.

## 17.5 The honest limits

The specification states them, and this book will not soften them:

- **No side channels.** Timing, memory-access patterns, power, cache state, and the behaviour of an accelerator on encrypted data are outside the model. A constant-time discipline is a *coding* discipline, and `std/security` provides primitives (`constant_time_eq`, fixed-latency compare) plus lint rules for obvious violations.
- **No protection against a malicious runtime.** If the client runtime is compromised, labels are decoration. This is why Chapter 4's trust model puts secrets on the server, not in the client with a label.
- **No protection in the model's internals.** Sending a prompt to a remote model provider is a declassification *by the provider*, and the provider's retention policy is a contractual control, not a type-system one. Chapter 43 requires the grant to be explicit for exactly this reason.
- **Labels do not compose into inference guarantees.** A model that has seen `Secret` data in training can leak it in `Public` output; no label system prevents that, and claiming otherwise would be the "unearned guarantee" of Chapter 1.

## 17.6 Why the lattice is small

Three confidentiality levels and no integrity levels may look under-powered compared to the literature (which routinely offers richer lattices, integrity labels, and per-principal sets). The reasoning:

- **A four-level lattice is reviewable.** A security reviewer can read every label in a diff. A principal-set lattice with 20 principals is not reviewable by inspection, and unreviewable security configuration is a liability.
- **Per-recipient control lives in declassification**, which carries the recipient explicitly — so the granularity is where it matters.
- **Integrity labels are a plausible future addition.** ***Open question.*** The literature's dual (integrity / trustworthiness) would let a program distinguish "data from an authenticated source" from "data from an untrusted form" at the type level rather than only at the boundary. The specification does not include it; the boundary-validation rule (Chapter 14) covers the security-relevant part of the same ground, which is why the omission is defensible today. → **Closed in edition 3** (P4, §55.3): the lattice gains an integrity axis, boundary validation promotes a value to `Validated`, and `declassify` (confidentiality down) is separated from `attest` (integrity up), each with its own audit record.

---

# Chapter 18. Identity, tables, and indexing

## 18.1 `uid<T>`: typed identity

```bs
struct Block:
    id: uid<Block>
    …
```

`uid<T>` is a **strongly typed identifier**: 128 bits of cryptographically secure randomness, tagged with the type it identifies. `uid<Block>` cannot be used where `uid<User>` is required, even though both are 128-bit values. Type confusion between identifiers is one of the most common bugs in systems with many entity types ("we passed the order id where the customer id was expected"), and it is entirely preventable at zero runtime cost.

The specification is precise about the identity model, and the precision matters:

- **Identity is not time.** There is no embedded timestamp; causal ordering is tracked separately with logical-clock metadata. Systems that embed a millisecond timestamp in an ID (as ULIDs and Snowflake IDs do) conflate "when it was created" with "what it is", and the conflation bites in two ways: the timestamp leaks creation time (a privacy issue), and two creations in the same millisecond need tie-breaking hacks.
- **Collisions are extraordinarily unlikely, not impossible.** 128 bits of CSPRNG gives a birthday bound around 2^61 identifiers for a 50% collision probability; the honest statement is "you will not see one", not "it cannot happen". The specification says exactly this, which is invariant 11 in action.
- **Generation requires a capability.** `uid.new<Block>()` requires `Identity` (Chapter 20). This is not ceremony: identifier generation is a source of entropy, and a system that can generate identifiers needs a CSPRNG, which is a security-relevant resource.

## 18.2 Names versus identity

A subtle but important distinction the language makes structurally:

| Concept | Type | Changes when renamed? | Used for |
| :--- | :--- | :--- | :--- |
| Identifier | `uid<T>` | never | references, keys, links |
| Name | `NonEmpty` (a `str` refinement) | yes | display |
| Structural hash | `hash<T>` | when content changes | content addressing, dedup |
| Fingerprint | structural description digest | when the *shape* changes | compatibility |

Because `Block.anchor: Option<uid<Block>>` references identity and `Block.name` is display text, renaming a block does not break an anchor. This sounds obvious and is violated constantly in real systems that key on names — the "renaming a folder breaks every saved query" bug. The type distinction is what makes it hard to violate: you cannot accidentally store a name where a `uid` is expected.

## 18.3 Tables

```bs
store blocks: table<Block by id> = []

let active = blocks[selected_id]
blocks.insert(new_block)
blocks.remove(selected_id)
```

A table is a keyed, reactive, persistent collection. Its semantics:

| Operation | Complexity (standard backend) | Reactive effect |
| :--- | :--- | :--- |
| `blocks[id]` / `get(id)` | expected O(1) | subscribes to that row |
| `get_mut(id)` | expected O(1) | returns a lens path |
| `insert(v)` | expected O(1) | notifies row-set subscribers, and row subscribers for that key |
| `remove(k)` | expected O(1) | notifies row-set and row subscribers; the row's subscribers are torn down |
| `len` | O(1) | subscribes to the row set |
| `values()` / `iter()` | O(n) | subscribes to the row set |
| iteration with `key=` in a view | O(n) with keyed reconciliation | per-row subscriptions (Chapter 32) |

"Expected" is the correct word for a hash-based backend and the specification uses it. A tree-backed persistent backend would give O(log n) worst case and a different (also documented) complexity class. The language does not promise a specific backend; it promises a *cost class per backend*, reported in the interface.

## 18.4 Secondary indexes

```bs
store blocks: table<Block by id, index: semantic(name)> = []
```

Three index kinds are specified:

- **`index: by(field)`** — a B-tree or hash index on a field, giving O(1)/O(log n) equality lookup and (for ordered types) range queries. Reactive: a query on the index subscribes to matching rows only.
- **`index: semantic(name)`** — a retrieval index for similarity ("find blocks whose name is like this"). The specification is explicit that *search cost and recall depend on the chosen index and dataset*: it promises a capability, not a complexity bound.
- **`index: unique(field)`** — enforced uniqueness, with a typed error on conflict.

The semantic index is the place where the specification is most careful, and correctly so. A vector index has no worst-case guarantee that resembles a database index: recall is a function of the algorithm, the data distribution, and the query. Presenting it as "an index" without qualification would be exactly the unearned guarantee Chapter 1 warns about. The language's answer is to name it differently (`semantic`) and to make its properties reportable at runtime (`index.stats()` gives recall estimates where the backend can compute them).

## 18.5 Referential integrity

A table's key is enforced; **references between tables are not** by default, because referential integrity across a replicated, offline-capable, causally consistent system is not a local property. What the language offers instead:

- **Declared relations** (Chapter 39) express reachability, dependency, and ownership, and can be incrementally maintained.
- **Cascade declarations** express local deletion policy:

```bs
store blocks: table<Block by id> = []
    on remove: cascade(children via anchor)
```

- **Dangling references are explicit.** `blocks[some_uid]` on a missing key returns `Option<Block>`, not an exception and not a panic. Every traversal of a relationship therefore has a `None` case, which is where the designer decides what a dangling reference means. That decision is a *product* decision (a deleted parent's children become roots, or orphans, or are deleted), and the language forces it rather than silently choosing.

***Elaboration.*** A `@require_integrity` attribute on a table declaration opts into a runtime-checked policy (insert fails if a referenced row is absent; remove fails if referenced), implemented as a transaction-level check on the authoritative store. In a replicated setting the check must run at the arbiter for `strong` stores, and it is unsound for `eventual` stores — a rule the compiler enforces by rejecting the attribute combination.

## 18.6 Deterministic iteration

Iteration order over a hash-based table is **unspecified**. Where determinism matters (rendering a list, generating a document, computing a hash), the language requires an explicit ordering:

```bs
for block in blocks.ordered_by(|b| b.name):
    render(block)
```

This is deliberate and it is one of the most valuable disciplines in the language. Non-deterministic iteration order causes: flaky visual-diff tests, hydration mismatches in server-rendered output (Chapter 32, §32.8), irreproducible builds, and diverging replicas. Making the developer write `ordered_by` costs one method call and removes the class.

For content-addressed or signed structures, the canonical serialization (Chapter 13) is order-normalized independently of iteration, so a signature never depends on map order — the belt-and-braces version of the same discipline.

## 18.7 Identity across boundaries

Identifiers are 128-bit values but serialize as strings (`"blk_7f3a…"`, with a type prefix) for interoperability and debuggability. Decoding validates the prefix and the length; a `uid<User>` arriving in a field typed `uid<Block>` is a decode error, not a silent reinterpretation. This is the type-level version of "safe boundaries": the wire format carries the type tag, so an identifier from the wrong domain cannot be smuggled in, even by a peer that does not understand BetterScript's type system.

The prefix is not security — a malicious peer can forge one — but it converts an entire class of accidental cross-domain identifier confusion into a clean, early failure.


---

# Part IV — Authority

---

# Chapter 19. The effect system

## 19.1 Pure by default

A BetterScript function is pure unless it says otherwise. "Pure" here has a precise meaning: it depends only on its arguments, allocates only from a declared arena or from its own stack frame, and reads no ambient state. It may not read the clock, draw randomness, touch storage, use the network, read sensors, or invoke a model.

That list is not a security afterthought; it is the definition of what makes a function *reusable*. A pure function can be cached, replayed, memoized, verified, moved to any execution target, and tested without fixtures. Each capability a function requires is a context it must be given, and every one of those is a place where reuse is constrained.

```bs
fn create_random_block() -> Block uses { Random, Identity }:
    let id = uid.new<Block>()
    let x = Random.range(-4m, 4m)
    Block(id: id, name: "Module", position: [x, 0m, 0m])
```

## 19.2 The standard capability vocabulary

The specification names the standard set; the full reference is Appendix D.

| Capability | Grants | Typical targets |
| :--- | :--- | :--- |
| `Clock` | reading wall time, monotonic time, timers | any |
| `Random` | entropy for simulation, sampling | any |
| `Net` | outbound network: HTTP, WebSocket, WebRTC, protocol channels | client, server, edge |
| `Storage` | durable local or remote persistence | client (scoped), server |
| `Clipboard` | read/write the user's clipboard | client |
| `Camera` | camera stream access | client |
| `Microphone` | microphone stream access | client |
| `SpatialSensor` | device pose, depth, plane detection | client (XR) |
| `Haptics` | actuator output | client |
| `Gpu` | GPU compute/render | client, server |
| `Npu` | neural inference (local or brokered) | client, edge, server |
| `Identity` | key generation, signing, DID operations, identifier creation | server, client (scoped) |
| `Audit` | writing to the tamper-evident audit log | server |
| `Files` | local filesystem | desktop client, server |
| `Process` | spawning processes | server, desktop |
| `Deploy` | publishing artifacts, rollout | production only (`std/deploy`) |

The vocabulary is **closed**: an application cannot define a new ambient capability. It can define a *service* (a typed remote interface) or a *handler* over existing capabilities, but "give me unlimited ambient authority under a new name" is not expressible. This is the deepest expression of invariant 4, and it is why the capability list looks like an operating system's system-call table: it is one.

## 19.3 Effect inference

Effects are inferred within a function body and *checked* at its boundary:

```bs
fn draw_all(blocks: [Block]) -> [Shape]:
    let jitter = Random.range(-0.1, 0.1)     # requires Random
    blocks.map(|b| jittered(b, jitter))
```

Hovering `draw_all` shows `uses { Random }`. Declaring it explicitly is required for `export`ed functions (the interface must state its authority), optional but recommended for private ones. The rule of thumb: **an exported function's effect row is part of its contract and must be written; a private function's row is inferred and shown.**

Effect rows obey a subtyping rule: `uses { Random }` is a subtype of `uses { Random, Net }`. So a function requiring fewer capabilities can be passed where more are expected, and a component declaring `uses { Identity, Net, Npu }` may call functions requiring any subset.

## 19.4 Structured effects: what the rows do not capture

Effect rows answer "may this function use the network?" but not "how much?", "to where?", "with what latency?", "in what order?". Those questions are answered by three other mechanisms:

- **Capability values** carry *scoped* authority, so `Net` in a child may be restricted to one host (Chapter 20).
- **Attributes** carry quantitative intent: `@npu(prefer: local, max_latency: 40ms)`, `@gpu(workgroup: 256)`, `@sync(room: …, consistency: causal)`.
- **Protocols and sessions** carry order (Chapter 38).

This layering is deliberate: an effect row that tried to carry quotas and endpoints inline would become unusable, and a quota that lives only in configuration would be invisible to the compiler. Splitting them means the compiler checks the *shape* of authority (which capabilities, in which order), and the runtime enforces the *size* of authority (quotas, scopes, TTLs), and the manifest declares both to the user (Chapter 46).

## 19.5 The effect system and dead-code elimination

An under-discussed benefit: purity makes optimization *sound*. The compiler may reorder or eliminate a pure call freely; for an effectful call it must preserve order and must not eliminate it merely because its result is unused. Consequently:

- Unused `derived` values are dropped only if provably unused and pure (they always are pure).
- `effect:` blocks are never dropped, even if their reads are unused, because they are declared side effects.
- A service operation is never dropped as "unused" if it is exported in the product manifest, because a caller outside the artifact may use it.

Without an effect system, a bundler's tree-shaking has to guess, and its guesses are the source of the notorious "the CSS/side-effect import got removed in production" class of bugs.

## 19.6 Cost

Effect annotations cost keystrokes and, in the worst case, a "what capability does this need?" round trip through the compiler. In practice the cost is small because capability needs are local and inference reports them. The benefit compounds: tests are pure unless declared; preview builds substitute handlers rather than mocking modules; and a security review can enumerate a component's authority by reading one line.

---

# Chapter 20. Capabilities, handlers, attenuation, and delegation

## 20.1 Authority is a value

The central move of capability-based security is that authority is *possessed*, not *named*. There is no global namespace in which an unprivileged party can call `openFile("/etc/shadow")`; there is a value that represents the right to open certain files, and if you were not given it, you cannot obtain it.

BetterScript implements this at the language level:

```bs
handle UntrustedPlugin():
    with Net.deny()
    with Storage.ephemeral(quota: 5mb)
    with Random.seeded(seed: 0xCAFED00D)
```

A `handle` block wraps a component instance (or a function call) and supplies the capabilities it will receive. Everything the child requests is resolved against the handler. Denied requests fail with a typed `CapabilityDenied` error at the point of use.

The properties this buys:

- **Imports confer no authority.** Importing `std/net` does not give network access; it gives access to *the API*, which requires a `Net` handler to actually work. This is the single most important asymmetry between BetterScript and module-system-as-permissions designs.
- **Third-party components are containment-able.** An untrusted plugin can be given ephemeral storage with a quota, seeded randomness (making it deterministic and testable), and no network — and it still works, because it was written against capabilities rather than against globals.
- **Tests are handlers.** A test supplies `Random.seeded`, `Clock.fixed(…)`, `Net.mock(routes)`, `Npu.stub(output)` and gets determinism without a mocking framework (Chapter 49).

## 20.2 Handlers compose and narrow

Handlers form a tree. A parent's handler constrains its children:

```bs
handle Workspace():
    with Net.scoped(hosts: ["api.example.com"], tls: required)
    with Storage.durable(path: "/workspace/{project_id}", quota: 50mb)
    with Identity.session(current_user)

    handle InspectorPanel():
        with Net.deny()                 # narrower than the parent
        with Clipboard.read()
```

The checking rule is **monotonicity**: a child's authority must be a subset of its parent's. A handler that *widens* is a compile error. This is the language-level statement of the safety property of object-capability systems, and it is what prevents the classic "the plugin asks the framework for more permissions than the host has, and the framework's permission table disagrees with the host's" bug.

```text

        Parent: Net.scoped(api.example.com), Storage.durable, Identity.session
          │
          ├── Child A: Net.deny, Clipboard.read          ✓ subset
          └── Child B: Net.scoped(["*"])                 ✗ widens → compile error
```

![Figure 20.1 — Handler trees, monotonic narrowing, revocation, and the handler kinds available uniformly.](diagrams/caps.svg)

**Figure 20.1 — Handler trees, monotonic narrowing, revocation, and the handler kinds available uniformly.**

## 20.3 Revocation

```bs
let cap = Storage.cap.scoped("/projects/{id}")
let child_cap = cap.attenuate(quota: 5mb, ttl: 1h)
cap.revoke(child_cap)      # or revoke the whole subtree
```

Revocation is a first-class operation with these semantics:

- **Revocation is transitive** by default: revoking a capability invalidates everything derived from it.
- **Revocation is checked at use**, not at issue. An operation with a revoked capability fails with `CapabilityRevoked`.
- **Offline holders must re-check on reconnect.** The specification states this explicitly: *"an offline device must re-check revocation status when it reconnects before performing protected operations."* This is not a formality. A capability model that permits offline use must accept that a revoked capability continues to work offline until the holder reconnects — that is a real window, and it must be a *declared* window with a bound, not an accident.

***Elaboration.*** The recommended implementation gives each capability a `revocation_epoch` and requires the holder to have seen an epoch at least as new as the issuer's minimum at the moment of a protected operation. The window is then bounded by a declared `max_offline` in the capability's policy, and a product's threat model can state it: "a revoked contractor can continue to work offline for at most 24 hours".

## 20.4 Attenuation and delegation

Attenuation produces a *weaker* capability from a stronger one:

```bs
let project_access = Storage.cap
    .attenuate(path: "/projects/{project_id}", quota: 50mb, ttl: 7d)
    .delegate(to: contractor_did)
```

Dimensions of attenuation:

| Dimension | Example | Effect |
| :--- | :--- | :--- |
| Path/scope | `path: "/projects/{id}"` | narrower resource set |
| Quota | `quota: 50mb` | bounded resource consumption |
| Rate | `rate: 10/s` | bounded operation frequency |
| Time | `ttl: 7d`, `not_before`, `not_after` | bounded validity |
| Operation set | `ops: [read, list]` | narrower verbs |
| Recipient | `to: did` | bound to a principal |

Delegation across a trust boundary requires cryptography: the delegated capability is a signed token (the specification's model is closest to macaroon/Biscuit-style tokens with caveats, or SPKI authorization certificates) that the recipient can present to the resource server, which verifies the chain and the caveats. The language's contribution is that the *type* of the capability records its chain, so `cap.attenuate(...)` cannot produce a token that is not a subset — the attenuate call is checked against the capability's declared authority at compile time where the scope is static, and at issue time where it is dynamic.

The monotonicity invariant is worth restating because everything depends on it: **a delegated capability cannot grant more authority than the capability from which it was derived.** If it could, delegation would be indistinguishable from escalation, and the entire model would collapse into a permission table with extra steps.

## 20.5 Handlers as interpreters

A handler is not merely a gate; it is an interpreter for a capability's operations. That makes possible a set of facilities that are otherwise expensive:

- **Recording**: `with Net.record(to: "session.cassette")` captures every operation for replay (Chapter 27).
- **Replaying**: `with Net.replay("session.cassette")` reproduces a bug exactly.
- **Mocking**: `with Net.mock(routes)` for tests and previews.
- **Throttling**: `with Net.rate(10/s)` to protect a dependency.
- **Instrumenting**: `with Storage.trace()` to measure access patterns.
- **Constraining**: `with Gpu.required(max_dispatch: 1024)` to keep a shader within a device's limits.
- **Failing**: `with Npu.deny()` to test the fallback path (Chapter 41 insists on this being testable).

Because handlers are values, these compose, and because they are declared, they are *visible in the source* rather than buried in test setup. That visibility is the difference between a mocked test and a test that pretends to be hermetic.

## 20.6 Cost and limits

The honest costs:

- **Threading.** Library authors must accept capabilities as parameters rather than reaching for globals. The specification mitigates this with inference and with the convention that a component declares its `uses` and the runtime threads the handlers, so application code rarely mentions them.
- **Handler subtlety.** A handler that permits an operation but silently degrades it (a `Storage` handler that writes to memory instead of disk) is a handler that makes a durability claim false. The specification requires handlers to be **honest**: a handler MAY refuse, MUST report its actual guarantees (`Storage.ephemeral` reports `durable: false`), and MUST NOT silently substitute. Chapter 27 shows how replay relies on this.
- **Not a sandbox.** A capability model constrains the *program's* access through the language's APIs. It does not constrain code inside a WASM module that was compiled from another language and granted a raw memory view, or a JS interop boundary. Chapter 22 handles this by treating interop as a separate, explicitly-audited boundary.
- **Fixed vocabulary.** The closed capability set means a genuinely novel resource (an unusual hardware peripheral) cannot be granted by name; it must be modelled as a service behind `Net` or `Files` or a declared extension in a future edition. ***Open question.*** A `Capability` extension mechanism with a declared policy document is the obvious future direction, and its design must avoid re-creating ambient authority under a new name. → **Closed in edition 3** (P5, §55.1): a `@capability` descriptor must name a `grant_source` — `OsGrant`, `OperatorGrant`, or `ProxyOf(existing)` — ships signed with the toolchain, and application code may only narrow; there is no syntax for an ambient grant (R1).

---

# Chapter 21. Identity, cryptography, and algorithm agility

## 21.1 `did` and the identity model

`did` is a cryptographic identity: a stable, self-certifying identifier whose control is proved by possession of a private key. The product's identity model has three levels:

| Level | Type | Meaning |
| :--- | :--- | :--- |
| Principal | `did` | a person, organization, device, or service |
| Session | `Identity.session(...)` | a capability bound to an authenticated principal with an expiry |
| Delegation | `Cap<T>.delegate(to: did)` | authority transferred to a principal, attenuated |

A `did` is used for: authorship and signatures, addressing (who to send to, who may decrypt), authorization decisions, audit records, and delegation targets. It is *not* a username: there is no global registry, no uniqueness guarantee of the human-readable form, and no implication that the principal is trustworthy.

## 21.2 What the standard library provides

`std/security` provides:

- **Hashing**: `hash_of`, `hash<T>` typed digests, SHA-2/SHA-3 families by profile, plus keyed hashing for non-cryptographic integrity.
- **Signatures**: `sign`, `verify`, with algorithm selected by profile.
- **Key exchange and encryption**: sealed boxes and channels, with the algorithm by profile.
- **Key management**: `Keyring`, `PublicKey`, generation and rotation.
- **Capability tokens**: issue, attenuate, verify, revoke.
- **Audit**: append-only, hash-chained records.
- **Secret handling**: `Secret<T>`, `constant_time_eq`, zeroizing buffers where the target supports it.
- **Randomness**: `Random.bytes(n)`, `Random.range`.

The API surface never exposes raw algorithm identifiers to application code. That is the single most important design rule in this chapter.

## 21.3 Algorithm agility, and why it is not optional

Applications written to a fixed algorithm become unmaintainable the moment the algorithm is deprecated. The 2020s made this concrete: the US standards body finalized three post-quantum standards in August 2024 (ML-KEM for key establishment, ML-DSA and SLH-DSA for signatures), and migration deadlines followed — deprecation of RSA-2048 and P-256 starting around 2030, full disallowance around 2035 in the US federal guidance; EU guidance with a 2026 start, 2030 for high-risk and 2035 for the remainder; national-security systems on a faster 2030–2033 track. Hybrid deployment (classical + post-quantum) is the recommended interim posture in European and French guidance.

The practical consequence for a language is blunt: **any signature or key-establishment call written against a named algorithm in 2026 will need to be migrated, and the cost of migration is proportional to how many call sites name the algorithm.** BetterScript's answer is a *profile*:

```bs
let profile = Security.profile("web-2026")     # resolves to a declared suite
let sig = sign(profile, key, message)
let ok = verify(profile, key.public, message, sig)
```

A profile names a suite (for example: hybrid X25519 + ML-KEM-768 for key establishment; Ed25519 or ML-DSA-65 for signatures; SHA-256/SHA-384 for hashing), with a validity window, and it is resolved from the runtime's configured policy. Migrating means publishing a new profile and setting a policy; call sites are unchanged, and stored artifacts record which profile produced them.

The properties that make this work:

- **Versioned formats.** A signature's wire format carries its profile identifier. Verification dispatches on the identifier; unknown profiles are a typed error, not a silent failure.
- **Downgrade resistance.** A profile declares a minimum acceptable strength; verification rejects a signature whose profile is weaker than the verifier's floor. Without this rule, agility becomes an attack: an attacker strips the post-quantum component and the verifier happily accepts the classical one.
- **Multi-signature during transition.** ***Elaboration.*** The recommended migration pattern is dual-signing (classical + PQC) with verification requiring *both* until the classical component is retired — the cryptographic analogue of the compatibility negotiation in Chapter 37.
- **Long-lived data re-protection.** Encrypted blobs record the profile that protected them and can be re-wrapped under a new profile without re-encrypting the payload where a key-wrapping scheme permits it.

## 21.4 What the language does not do

- It does not invent cryptography. Every primitive comes from a vetted library per target.
- It does not guarantee side-channel resistance (Chapter 17, §17.5).
- It does not provide a global PKI or a trust root; trust anchors are product configuration, declared in the manifest, and reviewed.
- It does not make keys safe. Key custody is an operational discipline: production signing keys live in a signing service, never in the build environment (Chapter 46), and client keys live in the platform keystore where one exists.

The specification's phrase — *"the language should support algorithm agility and post-quantum migration without embedding a particular signature scheme into application logic"* — is exactly the right ambition, and the profile mechanism is the minimum design that delivers it.

## 21.5 Identifiers, keys, and rotation

A subtle design question: is a `did` stable across key rotation? The specification does not fix the mapping, and this matters for every audit log and every stored reference. ***Open question.*** Two viable designs:

- **DID-per-key**: rotation creates a new DID, and a "principal" is a set of DIDs with a signed linkage chain. Simple, but every reference to the old DID must be updated or resolved through the linkage.
- **DID-per-principal with key history**: the DID is stable, and its document lists current and retired keys with validity windows. References are stable; verification must consult the document at the record's timestamp, which requires retained key history.

This book recommends the second for products where references outlive keys (which is most products), and notes that it requires a resolution service with honest availability semantics — another instance of "authority is a value" rather than a global name lookup.

→ **Closed in edition 3** (P6, §55.2): the stable-DID design is adopted and given a mechanism — a key event log in which every inception and rotation commits to the *hash of the next key*, so a compromised current key cannot forge a future rotation. Audit records pin `(did, seq)` as `Pinned<Principal>` rather than naming a mutable identity, and chains are checkpointed and bounded.

---

# Chapter 22. The threat model, stated plainly

## 22.1 Why a language document needs a threat model

A security model that is not written down is a set of assumptions held by different people. BetterScript's own claim structure — that authority is explicit, boundaries are checked, and secrets cannot flow to public sinks — is only meaningful against a stated adversary. This chapter states it.

## 22.2 Assets

| Asset | Where it lives | Loss mode |
| :--- | :--- | :--- |
| User data (personal, commercial) | application storage; client cache | disclosure, corruption, deletion |
| Secrets (API keys, signing keys, tokens) | production infrastructure; server env | disclosure, misuse |
| Product integrity | signed artifacts, manifests | tampering, substitution, rollback |
| User attention and trust | UI, notifications, permissions | phishing, deceptive UI, dark patterns |
| Availability | app infra, edge, client | DoS, dependency failure |
| Auditability | audit log | silent deletion, forgery |

## 22.3 Adversaries

| Adversary | Capability | What defends |
| :--- | :--- | :--- |
| **Curious or careless developer** | writes code, makes mistakes | type system, refinement validation, information-flow labels |
| **Malicious end user** | controls the client, can modify it arbitrarily, sends arbitrary inputs | boundary validation on every server entry; authorization on the server; never trusting the client |
| **Malicious peer / remote service** | sends malformed or hostile messages | structural compatibility checks, decode validation, protocol session types, timeouts |
| **Third-party component / plugin** | arbitrary code inside the app | capability handlers with deny/ephemeral/quota; no ambient authority |
| **Compromised dependency** | code in the build | dependency provenance, isolated builds, SBOM, signature chain (Chapter 46) |
| **Network attacker** | observes and modifies traffic | TLS profiles, hybrid PQC, signed messages, channel binding |
| **Compromised production infrastructure** | can build and sign | the highest-value target; mitigated by key separation (signing service), reproducibility, transparency logs, and multi-party release approval |
| **Insider with data access** | legitimately reads application data | information-flow labels at sinks, audit records, least privilege, encryption at rest with separated key custody |
| **Model provider / inference partner** | sees prompts | explicit remote-inference grants, label propagation, provider retention terms as a contractual control |

## 22.4 Assumptions the model makes

These are stated as assumptions because they are *not* provided by the language:

1. **The client runtime is trusted by the user, not by the server.** A server must treat every client message as attacker-controlled regardless of what the client's own types say.
2. **TLS (or an equivalent) is terminated correctly.** The language provides `Net.scoped(tls: required)` and channel binding, but it cannot fix a mis-issued certificate.
3. **The production signing key is not on the builder.** If it is, everything in Chapter 46 is theatre.
4. **The underlying crypto library is correct.** Vetted implementations, per target.
5. **The operating system and browser enforce their own boundaries.** Capability checks inside the language do not constrain code that escapes the language (WASM with raw pointers, JS interop with DOM access).
6. **Users and operators read permission prompts.** The manifest's permission list is only a control if it is comprehensible; Chapter 46 discusses why the list must be short and stated in user terms.
7. **The device clock is roughly correct** — or, where it is not, `Clock.trusted()` is used and its limitations are declared.

## 22.5 The controls, mapped

| Threat | Language-level control | Runtime control | Operational control |
| :--- | :--- | :--- | :--- |
| Cross-site scripting via interpolated data | typed view tree; no HTML strings; `text` vs `markup` distinction with explicit sanitization | — | CSP at the edge |
| Injection into a data store | parameterized store API; no string-built queries | — | least-privilege DB credentials |
| Broken access control | capability handlers; `Authorization` checks in services; typed service boundaries | per-request capability resolution | policy review |
| Insecure deserialization | structural compatibility + refinement validation; no arbitrary object construction from input | decode limits, size caps | — |
| Secret leakage to logs/telemetry | information-flow sinks; `Debug` on `Secret` rejected | redaction in the diagnostic channel | log review |
| Building a hostile client | — (impossible to prevent) | server-side validation and authorization on every request | rate limiting, anomaly detection |
| Supply chain substitution | content-addressed imports; fingerprints in manifest | signature verification | provenance, transparency log |
| Rollback to a vulnerable version | — | manifest anti-rollback (monotonic version policy) | release policy |
| Model prompt leakage | `Secret` on prompts; remote-inference grant | local-first preference | provider contract |
| Denial of service via expensive validators | validator cost bounds (§22.6) | per-request budgets | WAF/rate limits |

## 22.6 Validator cost as a security property

A non-obvious control: **validators are attacker-reachable code**, and a validator with a backtracking regular expression, an unbounded recursive descent, or an SMT call per request is a denial-of-service vector. The specification's "supported decidable fragment" for refinements (Chapter 14) is directly relevant: every generated validator is in a fragment whose cost is bounded by input size with a small constant, and the toolchain reports each validator's cost class. Custom validators written by hand are subject to a lint that flags unbounded loops and unbounded regex. → **Closed in edition 3** (P12, §56.4): the cost model is published as an algebra, each validator declares a `cost:` budget the compiler checks against a static upper bound, and where the bound cannot be established the runtime emits a fuel counter that returns a typed `BudgetExceeded` (`K-503`) rather than running unbounded at a trust boundary.

## 22.7 What is out of scope

Stated plainly so that no reader can mistake silence for a guarantee:

- Side-channel attacks (timing, cache, power, speculative execution).
- Physical attacks on the device.
- Coercion of users or operators.
- Malicious hardware and compromised firmware.
- Attacks on the cryptographic primitives themselves.
- Legal and regulatory compliance (the language provides mechanisms; obligations are the operator's).
- Social engineering, including deceptive UI that the language permits (a button labelled "Cancel" that deletes data is well-typed).
- Compromise of the user's own credentials on a legitimate service.
- Traffic analysis that the protocol's metadata exposes.

## 22.8 Review discipline

The threat model is only alive if it is used. This book recommends three artefacts that a product built in BetterScript should maintain, each of which the toolchain can partially generate:

1. **An authority map**: for every component and service, the capability row it declares and the handlers it is given. Generated from the source; reviewed on change.
2. **A sink inventory**: every declassification, every public sink that accepts user content, every remote inference grant. Generated from the compiler's analysis; each entry requires a justification string.
3. **A boundary list**: every decode site, with its validator's cost class and its failure behavior. Generated; reviewed for completeness against the product's external interfaces.

If those three lists are accurate and short, the security posture is comprehensible. If they are long, that is a finding in itself — a long authority map is the language telling you the design has many doors.


---

# Part V — Reactivity and concurrency

---

# Chapter 23. The reactive graph and transactions

## 23.1 The model in one paragraph

A BetterScript program's dynamic state forms a **directed graph**: `state` and `store` nodes are *sources*; `derived` values are *pure functions of other nodes*; views, effects, and subscriptions are *observers*. Writes to sources are collected into **transactions**. When a transaction commits, the runtime determines which derived values and observers are affected, recomputes them in dependency order, and delivers the result as a single consistent update. Observers never see a partially applied transaction.

## 23.2 Why a graph, and not a store + selectors

The two dominant alternative designs each fail on a specific axis:

- **A single immutable state tree with a diff (Elm/Redux-style).** Correct and simple, but the cost of an update is proportional to the size of the tree (or to the sophistication of the memoization you bolt on), and *locality is lost*: the framework cannot tell that a change to `blocks[7].position` cannot affect a panel watching `blocks.len` without re-running the selector.
- **Independent mutable stores with manual subscription (event-emitter-style).** Cheap per update, but relies on the developer to keep subscriptions correct, and produces the familiar cascade of over-rendering and missed updates.

A dependency graph with *automatic* dependency tracking gets both: the runtime knows, from the actual reads performed during evaluation, exactly which nodes depend on which. Nothing is declared, nothing can be forgotten, and the update set is computed rather than guessed.

***Elaboration.*** The formal characterization is *self-adjusting computation* (Acar) specialized to a coarse, effect-ordered granularity, with the push-pull hybrid scheduling used by fine-grained frameworks (S.js, Solid). The specification adopts the semantics without committing to a scheduler implementation.

![Figure 23.1 — Sources, derived values and observers across a transaction boundary.](diagrams/reactive.svg)

**Figure 23.1 — Sources, derived values and observers across a transaction boundary.**

## 23.3 The semantics, precisely

Define the graph state before a transaction as a consistent triple ⟨sources, deriveds, observers⟩.

1. **Collection.** Writes inside a handler, effect, or explicit `transaction:` block accumulate into a pending set. Reads inside the same transaction see the *pending* values (write-after-write is visible to the writer) but derived values are **not** recomputed during collection.
2. **Commit.** The pending set is applied atomically. If any write fails a refinement or an invariant, the *transaction* fails and no writes apply (Chapter 36 discusses the replicated case).
3. **Marking.** The runtime marks every node transitively reachable from changed sources as *possibly dirty*.
4. **Evaluation.** Dirty `derived` nodes are recomputed in topological order of the dependency graph among the marked set. A node whose inputs turn out unchanged is *not* recomputed (see §23.5).
5. **Notification.** Observers (view nodes, effects, subscriptions) that read a value whose *committed value* changed are notified, in dependency order, once per transaction.
6. **Effects.** `effect:` blocks run after all notifications, in declaration order, outside the transaction.

The invariant that matters most: **glitch freedom.** No observer is ever invoked with a value computed from a mixture of pre- and post-commit inputs. This is guaranteed by evaluating derivations topologically before notifying, which is why a `derived` that reads two changed sources produces one value, not three.

## 23.4 Transactions

```bs
transaction:
    blocks.remove(old_id)
    blocks.insert(replacement)
    selected_id = Some(replacement.id)
```

A transaction is *the* unit of consistency. Its guarantees:

- **Atomicity.** All writes apply or none. If a write violates a refinement (`replacement.scale` out of range) or a store invariant (`escrow.total_locked <= treasury.balance`), the whole transaction is rejected and the state is unchanged.
- **Isolation.** No observer, derived value, or effect runs during collection. (There is no concurrency *within* a component's logic; the frontier of concurrency is the task system of Chapter 26.)
- **Single notification.** A view node that reads three changed values re-renders once.
- **Order.** Writes are applied in program order; the resulting state is a function of the initial state and the write sequence, which is what makes replay possible (Chapter 27).

Handlers are transactions implicitly: every `on` handler body is one transaction, whether or not it says so. The explicit `transaction:` form exists for code *outside* a handler — inside a function called by several events, or inside a service implementation — where grouping must be stated.

## 23.5 The equality check, and why it is load-bearing

After recomputing a derived node, the runtime compares the new value to the old. If equal, downstream nodes are **not** dirtied. This "value-based cut-off" is what turns a graph of 10,000 nodes into a handful of recomputations per frame.

The comparison is provided by the type's `Eq` instance, which is why Chapter 13's rejection of derived `Eq` on floats matters: a float-containing struct with a tolerance-based equality would make the cut-off *approximate*, and chains of approximate cut-offs produce the notorious "the UI stopped updating" bug. BetterScript's rule — floats need an explicit `@eq_approx(tol:)`, and `derived` values whose equality is approximate must be declared so — keeps the cut-off exact or explicitly approximate.

***Elaboration.*** Structural sharing makes this cheap for large immutable values: comparing two persistent maps is a pointer check when they share structure, so a `table` copy-on-write is O(1) to compare in the common case. An implementation should exploit this.

## 23.6 Scheduling and frames

The runtime schedules evaluations in two modes:

- **Microtask mode** (default): commits are applied at the end of the current task, before paint. Batched automatically.
- **Frame mode** (`on frame(dt: s)`): a continuous animation/simulation loop with a delta supplied by the platform, capped and smoothed. Frame handlers run inside a transaction, so a frame's writes commit together.

```bs
on frame(dt: s) when is_playing:
    playhead = min(playhead + dt, duration)
```

Three rules keep frames honest:

- **`dt` is capped** (default 100 ms). A tab resumed after being backgrounded does not advance the simulation by ten minutes; it advances by the cap, and the runtime reports the cap event so the application can choose to resynchronize (`if dt_was_capped: resync()`).
- **Frame handlers are budgeted.** Overrunning the frame budget is reported as a diagnostic (Chapter 50), not silently dropped.
- **`when` guards are evaluated before the body**, and a false guard costs nothing beyond the guard.

## 23.7 Concurrency across components

Components are units of ownership: a component's `state` is not directly writable from outside. Communication is by:

- **Parameters** (parent → child, one-directional).
- **Lenses** passed down (`selected: &mut Option<T>`) — a behavior's mechanism.
- **Events/intents** (child → parent), declared as typed callbacks.
- **Stores** (shared, transactional) — the mechanism for cross-cutting data.
- **Services** (remote, typed) — the mechanism for server-owned data.

There is no ambient global store. This is a real design position: the "one big app state" pattern is available (declare one store at the root and pass lenses), but it is a choice rather than the default, because the default shapes what teams do. The default shapes composition; the big store shapes coupling.

## 23.8 The update algebra, in one table

| Event | Graph action | Observers notified | Effects run |
| :--- | :--- | :--- | :--- |
| `state` write in a handler | mark, commit at end of handler | those reading the state or a dependent derived | after commit |
| `store.insert` | mark, commit | row-set readers, plus readers of the new row | after commit |
| `store.modify(k, f)` | mark, commit | readers of row `k` and of any changed derived | after commit |
| `derived` with unchanged value | cut off | none downstream | — |
| `transaction:` block | single commit | single notification round | after commit |
| `effect:` | runs after commit | — | in declaration order |
| frame tick | commit per frame | delta-carrying readers | after each frame commit |
| remote store delta (causal) | merge (Chapter 36), then commit | readers of merged rows | after commit |

---

# Chapter 24. Derived values, lenses, and incremental computation

## 24.1 What `derived` guarantees

A `derived` value has four properties, and each is enforced rather than advised:

1. **Purity.** Its body cannot perform effects (no capability calls), cannot write (`&mut` is unavailable), and cannot allocate unbounded structure (allocation is permitted; growth proportional to inputs is the implementer's concern, and the toolchain reports the allocation class of a derivation).
2. **Dependency completeness.** Its dependencies are exactly the nodes it read during its last evaluation. This is *dynamic* dependency tracking, which means a branch that stops reading a value stops depending on it:

```bs
derived summary: str =
    if show_details then "{blocks.len} blocks, {total_volume}"
    else "{blocks.len} blocks"
```

When `show_details` is false, a change to `total_volume` does **not** recompute `summary`. Static analysis would have recorded the dependency; dynamic tracking does not, and dynamic is right.

3. **Memoization.** Evaluated at most once per commit, and not at all if no dependency changed.
4. **Determinism.** For the same inputs, the same output — which is what makes replay and testing possible.

## 24.2 Derived values over collections

```bs
derived impacted: [uid<Block>] =
    match selected_id:
        case Some(root): query(|id| supports(root, id))
        case None: []
```

A derivation that queries a relation (Chapter 39) is maintained **incrementally** where the relation's maintenance strategy permits: a change to one block's anchor updates the `supports` relation locally, and the derivation recomputes only the affected reachable set. The specification is careful: *"the runtime updates affected results rather than rerunning every query blindly"*, and the compiler checks stratification so that the incremental maintenance is well-defined.

Where incremental maintenance is not available — an arbitrary closure over the whole collection, a semantic index query — the derivation recomputes fully and the cost is a function of the input size. The toolchain reports the maintenance class of each derivation (`incremental`, `full`, `sampled`) in interface documentation, so that a developer can see the cost model rather than discover it in profiling.

## 24.3 Lens-driven granularity

```bs
lens selected_block: Option<&mut Block> =
    selected_id.and_then(|id| blocks.get_mut(id))
```

A lens used in a view (`bind=&mut block.name`) establishes a subscription to *that path*. Consequences:

- A view node bound to `blocks[k].name` is not notified when `blocks[j]` changes.
- A write through the lens invalidates exactly the path's subscribers and any derived value that read the path.
- A lens that is *unstable* (resolves through a search) has a subscription to the search's inputs as well, because the resolution can change; the compiler records this and reports the additional dependency (Chapter 15, §15.4).

This is the mechanism that makes a 3D editor with 5,000 blocks usable: dragging one block invalidates one row's position and everything derived from it, not the whole scene graph.

## 24.4 Incremental computation: what is and is not promised

The specification's incremental claims are bounded, and it is worth quoting the spirit precisely, because this is an area where language marketing routinely overreaches:

- **Promised:** dependency tracking is complete (no missed invalidation) and cut-off is exact for types with exact equality.
- **Promised:** relation maintenance is incremental where the relation is stratified and within the supported fragment (Chapter 39).
- **Promised:** a lens to a declared table key resolves without a whole-collection scan.
- **Not promised:** that every derivation is incremental. A derivation over an arbitrary predicate on a large collection is O(n) and is *reported as such*.
- **Not promised:** that recomputation cost is stated per-operation in advance. Cost classes are reported; exact timings are not.

The engineering discipline this implies: treat the maintenance class of each derivation as part of its interface, and review a change from `incremental` to `full` as a performance regression with the same seriousness as a changed API.

## 24.5 Memoization boundaries and the cache-key problem

A `derived` value is memoized *by graph node*, not by argument. A pure *function* called with many arguments is not memoized by default, because argument-based memoization requires an equality and a hashing discipline that can silently be wrong (the classic "I memoized a function whose argument contains a float" bug).

The explicit facility:

```bs
@memo(bounded: 512)
fn geometry_for(shape: Shape, scale: Scale) -> Mesh:
    …
```

`@memo` requires all parameters to be `Eq + Hash` (which excludes floats and secrets by Chapter 13's rules) and takes a bound. Unbounded memoization is not offered: an unbounded cache is a memory leak with a good reputation.

## 24.6 The failure modes to design against

| Failure mode | Symptom | Prevention in the design |
| :--- | :--- | :--- |
| Over-invalidation | everything re-renders on any change | lenses, per-row subscriptions, dynamic tracking |
| Under-invalidation | stale UI | dependency tracking is automatic and complete; no manual subscription lists |
| Glitches | an observer sees mixed state | topological evaluation before notification |
| Cycles | infinite loop at commit | cycle detection at compile time for `derived`; runtime detection for `state`↔`derived` feedback with a declared iteration cap (Chapter 24, §24.7) |
| Unstable equality | UI stops updating | floats require explicit approximate equality and are flagged |
| Unbounded memo | memory growth | `@memo` requires a bound |
| Frame overrun | dropped frames | frame budget diagnostics |

## 24.7 Feedback loops

A legitimate pattern: a derived value depends on state, and an effect writes back to state.

```bs
derived constraint_energy: f32 = energy(blocks)

effect on constraint_energy when constraint_energy > threshold:
    relax()
```

This is a *loop*, and it is fine as long as it converges. The language's rules:

- A loop through an `effect:` is **explicit and asynchronous** (effects run after commit, so there is no re-entrancy into the current transaction). This makes the loop observable and cancellable.
- The runtime counts iterations per committed "settling window" and reports a non-convergence diagnostic after a declared cap (default 100), which the application may raise or handle. This is the honest version of "we prevent infinite loops": you cannot, in general; you can detect them and report them.
- A loop *without* an effect — a `derived` that depends on a `state` written inside another `derived` — is impossible by construction, since `derived` cannot write.

---

# Chapter 25. Lifecycle and cleanup

## 25.1 The lifecycle

Components and behaviors have five lifecycle points:

| Point | When | What is legal |
| :--- | :--- | :--- |
| `on init` | before first render, after parameters are bound | initialize state, start tasks, subscribe |
| `on mount` | after the node is in the tree and measurable | measure, focus, start animations, register observers |
| `on update` | after a commit that changed a dependency | imperative DOM/platform sync |
| `on unmount` | before the node is removed | release resources, flush, cancel |
| `on error` | when a descendant raises | render a fallback, report |

```bs
on init:
    load_task = start(load_project(project_id))

on unmount:
    cancel(load_task)
```

## 25.2 Scope owns resources

Every subscription, listener, task, timer, animation frame, GPU buffer, media stream, and database handle is attached to an **owning scope**. When the scope ends — a component unmounts, a behavior detaches, a task completes — everything it owns is torn down, in reverse order of creation.

Three properties follow:

- **No manual unsubscribe.** `Net.subscribe(...)` inside a component's `logic:` is registered in the component's scope; unmounting unsubscribes. The class of bug ("we forgot to remove the listener and now it fires on a detached node") is eliminated structurally.
- **Deterministic order.** Teardown is reverse-creation order, which matters when a teardown handler uses a resource created earlier.
- **Teardown failure is contained.** A panicking teardown handler does not prevent the rest from running; it is reported.

## 25.3 Behaviors attach and detach

A behavior (Chapter 29) registers its handlers when attached and unregisters when detached. The specification is explicit that handlers are *not rebuilt on every frame* — a performance requirement expressed as a semantic one, and worth taking seriously: a behavior that re-registers on each render is the most common cause of catastrophic frame times in reactive UI frameworks.

```bs
export behavior PlaneDrag(position: &mut vec3<m>, plane: Plane = Plane.XZ):
    logic:
        on drag.plane(plane)(event: DragEvent):
            position = event.world_point
```

The behavior's lifecycle: attached when its host node mounts, detached when the host unmounts or the behavior's `when` condition becomes false. Its pointer/drag listeners are captured at attach, and the `plane` parameter is read at event time (so changing it does not require re-attachment).

## 25.4 Mount ordering and measurement

`on mount` runs **after** layout, so measurements are available. In a server-rendered product (Chapter 32), `on mount` runs after hydration completes for that subtree. The two-phase relationship — `init` before paint, `mount` after layout — is the one ordering guarantee a component can rely on, and it is worth stating because frameworks differ and developers carry assumptions across.

## 25.5 Error boundaries

An `on error` handler in an ancestor catches failures from descendants:

```bs
on error(e):
    report(e)
    show_fallback("The inspector failed to render.")
```

The boundary catches: panics, failed refinements at a boundary, and rejected tasks the component awaited. It does **not** catch: errors in a service (which surface as `Result` to the caller), or errors in an effect against a denied capability (which surface as `Result` at the call site and must be handled there).

An error boundary makes the failure *visible and contained* instead of taking down the application. The language's contribution is that the boundary is a lifecycle hook rather than a wrapper component, so it composes with the rest of the lifecycle.

## 25.6 Unmount correctness in a distributed product

When a component unmounts, its outstanding remote calls must be cancelled, and the specification's structured concurrency (Chapter 26) makes that automatic. What cannot be automatic: a *server-side* operation already in flight continues. The design rule is therefore: **mutating operations sent to a service must be idempotent or explicitly tracked**, because a client's unmount does not recall a request. `std/net` provides `Request.id` and a `dedupe` policy for exactly this; the compiler requires a `dedupe:` declaration on any service operation whose effect is not idempotent, which is a small piece of ceremony with a large payoff during offline/reconnect churn.

---

# Chapter 26. Structured concurrency, async, and streams

## 26.1 Structured concurrency as a rule, not a library

The specification states: *"Asynchronous tasks are structured: a parent scope owns its child tasks, cancellation propagates, and abandoned work is not silently detached."*

The implementation of that rule:

```bs
async fn sync_project(id: uid<Project>) -> Result<SyncReport, SyncError> uses { Net, Storage }:
    let remote = start(fetch_remote(id))          # child task
    let local = start(load_local(id))             # child task

    let remote_blocks = await remote?
    let local_blocks = await local?

    merge(local_blocks, remote_blocks)
```

- `start(expr)` launches a child task in the current scope; it returns a `Task<T>`.
- `await` joins it. If the scope exits with a child still running, the child is **cancelled** and awaited to completion before the scope returns.
- Cancellation propagates downward and is cooperative: a cancelled task observes `Cancelled` at its next `await` point or at an explicit `check_cancelled()`.
- There is no `detach`. To run work that outlives its caller, the program must declare a *job* (a named, durable unit of work in a service, Chapter 41) — which is the correct place for it, since work that outlives its caller must survive a process restart and therefore needs journaling, retries, and observability.

The absence of a detach primitive is the design. Every framework that offers one discovers, within a year, that its users have created unbounded background work that runs on unmounted components; making the intent explicit (`job`) forces the durability question to be asked.

## 26.2 Cancellation and resources

Cancellation interacts with ownership (Chapter 15) and linearity (Chapter 16):

- A task holding a `Linear<T>` across an `await` must either declare an `on_cancel` handler that consumes it, or the program is rejected (Chapter 16, §16.6).
- A cancelled transaction does not commit: a handler cancelled mid-body leaves state unchanged, because commits are at handler boundaries.
- Cancellation is *not* an error value in the `Result` channel by default; it is a distinct `Cancelled` signal, so that `?` propagation does not confuse "the user navigated away" with "the network failed". A program that wants cancellation as a value calls `await_or_cancelled(t)`.

## 26.3 Streams

A stream is a sequence of values over time with back-pressure and cancellation:

```bs
let updates: Stream<BlockDelta> = Net.subscribe("/projects/{id}/changes")

for await delta in updates:
    apply(delta)
```

Stream operations: `map`, `filter`, `scan`, `merge`, `zip`, `throttle`, `debounce`, `buffer(n)`, `batch(within: 16ms)`, `take(n)`, `take_until(pred)`, `retry(policy)`, `resume_from(token)`. Each returns a stream, and each is **cancellation-aware**: closing the consumer closes the pipeline back to the source, which closes the underlying transport.

Back-pressure is explicit: a stream has a declared buffer bound, and when a consumer is slower than a producer the default policy is `block` (propagate back-pressure), with `drop_oldest` and `fail` as declared alternatives. A stream with an unbounded buffer is a memory leak with a nice API, and the specification does not provide one.

## 26.4 The async/effect interaction

Every `await` is a scheduling point and a *capability context*. Two rules:

- **Capabilities survive awaits.** A function secured with a scoped `Net` capability keeps that scope across awaits; a handler cannot be revoked mid-flight in a way that changes the meaning of an in-progress operation (revocation affects the *next* operation).
- **Effects suspend correctly.** An `effect:` block may be `async`; it runs after commit and its child tasks belong to the component's scope.

## 26.5 Timeouts, retries, and the honesty rule

```bs
let res = await Net.get(url)
    .timeout(5s)
    .retry(policy: exponential(base: 200ms, max: 5, jitter: full))
```

- **Timeouts are mandatory at boundaries.** The toolchain warns on any `Net` call without a timeout, and the diagnostic explains the failure mode (a hung request holds a task, a connection, and a user's attention). A default timeout can be declared per product in the manifest.
- **Retries must be idempotent-aware.** A retry policy on a non-idempotent operation is rejected unless the operation declares an idempotency key (Chapter 25, §25.6).
- **Offline is not success.** The runtime MUST NOT report a network operation as succeeded when the network is unavailable (invariant 7). It returns `Err(NetError.Offline)` or, for a declared queueing operation, a `Queued` result that the application must handle as *not yet done*.

## 26.6 Workers

Long-running computation moves to a worker without changing the data model:

```bs
@wasm(simd: true)
fn solve_constraints(input: [Constraint]) -> [vec3<m>]:
    …

let solution = await Worker.run(solve_constraints, constraints)
```

`Worker.run` serializes arguments across the boundary (using the same structural encoding as the wire, Chapter 37), runs on a worker, and returns the result. The typed signature is preserved, including units and refinements — which means the boundary validation happens automatically on the way back in, since a worker is a trust boundary as far as the type system is concerned (a compromised or buggy worker's output is not to be trusted).

Shared-memory workers are available where the platform supports them, with a *declared* sharing discipline: `SharedArrayBuffer`-style sharing requires an explicit `@shared` annotation on the data and is restricted to plain numeric arrays, because sharing structured objects across threads without a memory model is how data races are born.

## 26.7 Scheduling fairness

***Elaboration.*** The recommended scheduler is a work-stealing pool with three priority classes (input handling, rendering/simulation, background), an input-latency budget, and a cooperative yield point at every `await`. The specification does not mandate a scheduler; it mandates observable properties: input handlers run before background work in the same frame, and no single task can starve another within a declared quantum.

---

# Chapter 27. History, replay, and determinism

## 27.1 History

```bs
@history(limit: 500)
store documents: table<Document by id> = []
```

A store with `@history` records an operation log: for each committed transaction, the operations, their arguments, and the resulting state delta. Facilities built on it:

- **Undo/redo**: `history.undo()`, `history.redo()`, with grouping by transaction so that one user gesture is one undo step.
- **Debugging**: the log is inspectable, and a state can be reconstructed at any entry.
- **Audit**: not a substitute for the `Audit` capability (which is tamper-evident and separate), but useful for product-level "who changed what".
- **Collaboration**: the operation log is the substrate for causal replication (Chapter 36), because operations are what get merged, not states.

Memory is bounded by `limit` and by size, and the policy on overflow must be declared (`trim_oldest` vs `reject`). Silent unbounded growth is not an option: the specification's discipline that limits are declared applies as much to history as to quotas.

## 27.2 Deterministic replay

The specification's claim, precisely:

> *"Deterministic replay records relevant external inputs and effect results. Reproducibility is guaranteed only for operations whose execution environment supports deterministic behavior; floating-point GPU work and nondeterministic external services may require recorded outputs or tolerance-based comparison."*

The mechanism:

1. **Record** every external input: clock readings, entropy, network responses, storage reads, sensor samples, model outputs (as recorded, not re-inferred).
2. **Record** every effect result, so that replay does not need to re-perform it.
3. **Replay** by substituting a handler that returns recorded values, in order, verifying that the sequence matches. A divergence is reported with the exact point of divergence.
4. **Verify** at the end: the resulting state hash must match the recorded hash.

This is the same discipline as record/replay determinism in systems debugging, applied at the language level, and it is enormously valuable for the class of bug that is "it happens once a week on one user's device".

## 27.3 What replay cannot reproduce

Honesty here is essential, because a replay facility that lies is worse than none:

| Non-determinism | Reproducible? | Mechanism |
| :--- | :--- | :--- |
| Clock, entropy | yes, by recording | handler substitution |
| Network | yes, by recording responses | handler substitution |
| Storage reads | yes | handler substitution |
| CPU floats | yes, given the same target and the same flags (no fast-math reordering) | deterministic FP discipline |
| GPU compute | **conditional**: depends on hardware, driver, and workgroup scheduling for atomics and reductions | record outputs, or compare with tolerance |
| Multi-threaded interleavings | **no** in general | record observed interleaving-relevant events, or restrict replay to single-threaded scopes |
| Model inference | **no** in general (sampling, batching, hardware) | record outputs |
| Wall-clock-sensitive external services | no | record outcomes |
| Randomness seeded from OS entropy | yes, by recording the seed | `Random.seeded` in tests |

The specification's phrasing — "may require recorded outputs or tolerance-based comparison" — is the right level of caution, and Chapter 50 turns it into practice: replay-based regression tests record golden outputs where determinism cannot be guaranteed, and compare with declared tolerances elsewhere.

## 27.4 Determinism as a design property

Three language choices exist *because* of determinism:

- **No unspecified iteration order** (Chapter 18, §18.6) — a hash map's order would make replay diverge between runs on different platforms.
- **Effects run after commit, in declaration order** (Chapter 23) — concurrent effect execution would make the recorded order non-reproducible.
- **Capability handlers as the only door to the world** (Chapter 20) — you cannot record what you cannot intercept, and a global `Date.now()` cannot be intercepted.

That last point is the payoff of the whole authority model, and it is worth stating explicitly: **the ability to replay a program is a consequence of knowing all of its doors.** A language without an effect system can offer replay tools by patching globals, which works until it does not; a language with one gets replay as a library.

## 27.5 Time-travel in the editor

***Elaboration.*** Because a component's state is a graph with a history log, a development build can offer time-travel: step backward through commits, inspect every derived value at each step, and see which read caused which recomputation. The recommended implementation stores, per commit, the changed nodes and the invalidation set — enough to reconstruct without snapshotting the world. This is the single most valuable debugging feature a reactive language can offer, and it is only affordable because the runtime already records the information.


---

# Part VI — Composition, view, and style

---

# Chapter 28. Traits, implementations, and coherence

## 28.1 What a trait is for

A trait is a contract over types: a set of method signatures that a type may implement. BetterScript keeps traits deliberately narrow in scope — they exist for *generic algorithms and formatting*, not for describing rendering or interaction (those are behaviors and mixins).

```bs
trait Display:
    fn display(self: &Self) -> str

impl Display for Block:
    fn display(self: &Self) -> str:
        self.name
```

The separation in the specification's table is one of the language's better structural decisions:

| Construct | Purpose | Answers |
| :--- | :--- | :--- |
| `trait` | contract over *types* | "what can this value do?" |
| `behavior` | reusable *interaction* | "what happens when the user does X?" |
| `mixin` | reusable *presentation* | "what does it look like?" |
| `component` | a *unit of product* | "what is this feature?" |

Most languages with a single "component/class" construct conflate all four, which is why the classic React or Angular codebase contains button components that are really style mixins, hooks that are really behaviors, and HOCs that are really traits, all wearing the same costume.

## 28.2 Trait declarations

```bs
trait Comparable:
    fn compare(self: &Self, other: &Self) -> Ordering

trait Hashable:
    fn hash_into(self: &Self, h: &mut Hasher)

trait Serializable:
    fn encode(self: &Self) -> bytes
    fn decode(input: bytes) -> Result<Self, DecodeError>
```

- Methods take `self: &Self` (shared) or `self: &mut Self` (exclusive) or `self: Linear<Self>` (consuming). The receiver form is explicit, which is what makes the ownership story uniform across methods and free functions.
- A trait may declare **associated types** (`type Output`) and **default method bodies** (a method with a body may be overridden).
- A trait may declare **laws** in documentation (equivalence properties such as `compare(a,b) == compare(b,a).reverse()`), and the test toolchain can generate property tests from them (Chapter 49). Laws are documentation plus tests, never compiler-enforced — the specification does not offer proof obligations for trait laws, and pretending otherwise would be the unearned guarantee.

## 28.3 Coherence and orphan rules

Implementation coherence is enforced with the classic rule:

- An `impl Trait for Type` is legal only if the trait or the type is **local to the current package**. (The *orphan rule*.)
- Two `impl`s of the same trait for the same type are an error, regardless of where they appear.

Consequences: downstream packages cannot add an impl that changes behavior for everyone, and the trait solver can never be ambivalent. The cost is that a package cannot implement a foreign trait for a foreign type even when it "obviously" should; the mitigation is the standard one — a **newtype wrapper** (`struct MyBlock(Block)` with its own impls) or a trait declared locally with a blanket impl for the foreign trait's bound.

***Elaboration.*** The specification shows blanket impls are permitted where coherence holds. The recommendation is to use blanket impls sparingly: `impl<T: Display> Display for [T]` style abstractions are useful but they make error messages long and they interact poorly with inference. A library that needs them should document the resulting diagnostics.

## 28.4 Derived impls and their laws

Derivation (Chapter 13) produces impls for `Eq`, `Hash`, `Debug`, `Display`, `Serialize`, `Deserialize`, `Default`, `Ord`. Each has a law that the derivation satisfies *when its rejections are respected*:

- `Eq`: reflexive, symmetric, transitive. Enforced by rejecting float fields without an explicit approximate-equality declaration.
- `Hash`: `a == b ⟹ hash(a) == hash(b)`. This is the direction that matters, and it is why `Hash` requires `Eq` and why floats are excluded.
- `Ord`: total order consistent with `Eq`.
- `Serialize`/`Deserialize`: round-trip `decode(encode(x)) == x`, checked by the toolchain's generated round-trip tests for every derived type (Chapter 49).

Derived round-trip tests are cheap to generate and catch an astonishing number of bugs: a field excluded from the encoder, a unit dropped, a refinement not re-validated.

## 28.5 Generic bounds and inference

```bs
fn joined<T: Display>(items: [T], sep: str) -> str:
```

Where the specification omits a bound (as in `Selectable<T>`), the compiler infers the minimal set from use and *publishes it in the interface*. Two consequences to plan for:

- **Inferred bounds are visible.** Documentation and hover show `T: Eq + Clone`, so a reader is never surprised by a hidden requirement.
- **Inferred bounds are versioned.** A change that adds a bound is a breaking change for the module, and the toolchain's compatibility checker (Chapter 46) reports it as such.

## 28.6 What traits may not do

- **No trait objects with mutation across an effect boundary.** A `dyn Trait` value can be stored and passed, but a method call through it cannot introduce a capability the caller does not hold.
- **No specialization.** A more specific impl cannot override a blanket impl for performance. This is a real limitation; it exists because specialization's coherence story is unresolved in every language that has attempted it, and a language that must be maintainable for decades should not bet on unresolved semantics. ***Open question.*** If specialization is ever added, it must be opt-in per impl site and must not change observable behavior, only dispatch. → **Still open in edition 3** (P7, §56.2): a sealed form is specified as a *condition* rather than a feature, and it closes only when trace equivalence between the two dispatch paths becomes a build-time obligation instead of a test result.
- **No higher-kinded abstraction.** §10.7.

---

# Chapter 29. Behaviors

## 29.1 The problem behaviors solve

Interaction logic is the most-copied, least-factored code in UI development. Dragging, selecting, keyboard navigation, camera control, focus management, long-press, swipe, resize handles: each is subtle (pointer capture, cancel-on-escape, touch-action, pointer-type differences, accessibility announcements) and each is re-implemented per component.

A behavior is that logic, factored out, with an explicit interface of what it reads and what it changes:

```bs
export behavior PlaneDrag(
    position: &mut vec3<m>,
    plane: Plane = Plane.XZ
):
    logic:
        on drag.plane(plane)(event: DragEvent):
            position = event.world_point
```

```bs
export behavior Selectable<T>(id: T, selected: &mut Option<T>):
    logic:
        on click.stop:
            selected = Some(id)
```

## 29.2 The declaration contract

A behavior declares:

- **Parameters**, some of which are `&mut` to state it is allowed to change. This is the key design point: a behavior's authority over state is in its signature, exactly as a function's authority over the world is in its `uses` row.
- **A `logic:` facet** containing handlers, derived values, and local state.
- **Requirements** on its host: which events it consumes, whether it needs a spatial node, whether it needs pointer capture. (In the specification's examples these are implied by the handlers; the recommended implementation makes them explicit in the behavior's documentation and available to the compiler for static checking against the host node's capabilities.)
- **Optional `uses { … }`** for capability-requiring behaviors (`Haptics` for a toggle, `SpatialSensor` for a pose-following reticle).

## 29.3 Attachment

```bs
solid.item[…]:
    shape: block.shape
    use Selectable(id: block.id, selected: &mut selected_id)
    use PlaneDrag(position: &mut block.position)
```

`use` attaches a behavior to a node. Rules:

- Handlers register **once at attach**, not per render (Chapter 25, §25.3).
- Two behaviors attaching handlers for the same event on the same node compose in declaration order, and the compiler reports the order in hover so that "which one wins" is never a mystery.
- `click.stop` (and the other modifiers: `.prevent`, `.capture`, `.passive`, `.once`, `.self`) are declared on the handler, and the compiler warns when a behavior and its host both stop propagation — a reliable source of "the click does nothing" bugs.
- A behavior that requires a capability not present in the enclosing component is a compile error naming the missing capability and the nearest `handle` block.

## 29.4 Behaviors in the 3D and spatial case

Behaviors are where the spatial and DOM worlds unify most cleanly. `PlaneDrag` is written once and works on any node with a position, whether that node is a 2D vector object, a 3D solid, or a DOM element positioned in a spatial surface. The event it consumes (`drag.plane`) is produced by the input system of the relevant medium, and the behavior does not care which.

```bs
on drag.plane(plane)(event: DragEvent):
    position = event.world_point
```

The `drag.plane` event carries a world point, so the behavior is medium-agnostic: a ray-based 2D drag and a ray-cast 3D drag both produce one. Providing this uniform event vocabulary is the input system's job, and it is the single most valuable interface in `std/spatial` (Chapter 33).

## 29.5 Behaviors versus components versus hooks

The comparison table, because this choice comes up in every review:

| Need | Use | Why |
| :--- | :--- | :--- |
| Reusable interaction on existing nodes | `behavior` | no visual structure, attaches to any host |
| Reusable visual treatment | `mixin` | no logic, no state |
| Reusable fragment of markup | `view` | parameterized tree, no state |
| A feature with its own state and lifecycle | `component` | full facets, owned scope |
| A pure reusable algorithm | `fn` | no lifecycle at all |

The specification's four constructs plus functions cover the space without overlap, which is the point: each "what do I make this?" question has exactly one answer.

---

# Chapter 30. Mixins

## 30.1 Presentation as a composable unit

```bs
export mixin ActionButton(background: color = $color.surface_high):
    pad: [$space.s2, $space.s3]
    radius: $radius.md
    bg: background
    cursor: pointer

    when :hover:
        bg: $color.accent

    when :disabled:
        opacity: 0.45
```

A mixin is a parameterized set of **style rules** that a node can compose. It has:

- Parameters with defaults (configuration, not state; a mixin cannot hold `state`).
- Property declarations applied to the host node.
- Conditional rules (`when :hover`, `when .selected`), which become *interaction* and *state variant* rules in the deterministic styling order (Chapter 34).
- Token references (`$color.surface_high`), so a theme change propagates.

## 30.2 Mixins versus CSS classes

The difference is that a mixin is a **compile-time construct with a declared parameter list**, not a string of class names resolved at runtime:

```bs
button.primary:
    use ActionButton(background: $color.accent_soft)
```

Three consequences:

- **No specificity war.** A mixin's rules participate in the ordering of Chapter 34 deterministically; there is no "which of these twenty overlapping class selectors wins" question because selectors are not the composition mechanism.
- **Parameters are typed.** `ActionButton(background: 12)` is a type error, not a silently ignored style.
- **Dead style elimination is trivial.** A mixin used by no reachable component is not emitted. With CSS classes, the bundler must guess which class names appear in template strings, which is why CSS purging is a perennial source of "the styles disappeared in production" incidents.

## 30.3 Composition and override

Mixins compose in declaration order, with later declarations taking precedence within the same specificity tier:

```bs
export mixin Danger(ActionButton):
    bg: $color.danger
    when :hover:
        bg: $color.danger_strong
```

A mixin may extend another (`Danger(ActionButton)`), which means the base's properties apply first and the extending mixin's apply after. This is inheritance by composition with an explicit order — the *only* form of inheritance in the language, restricted to presentation, and therefore safe from the fragility problems of implementation inheritance.

Override is **narrowing by re-declaration**, and the compiler warns when an extension overrides a property that a `when`-rule in the base also sets, because that combination's interaction is the one place where the ordering model can surprise (base `when :hover` vs. extension base-level `bg`). The warning suggests the explicit form.

## 30.4 Mixin parameters as design constraints

A well-designed mixin's parameter list is a design system's API:

```bs
export mixin Surface(
    elevation: 0..=4 = 1,
    tone: SurfaceTone = SurfaceTone.Default,
    interactive: bool = false
):
    …
```

Note the refinement in a parameter position: `elevation: 0..=4` constrains the call site, and an out-of-range literal is a compile error. This is Chapter 14's refinements doing work in the presentation layer, and it is how a design system enforces its own rules on product teams without documentation and code review.

## 30.5 What mixins deliberately exclude

- **No logic.** A mixin cannot have handlers or state; that is a behavior's job. The temptation to put "a little bit of logic" in a style construct is what produced the tangled component libraries of the 2010s.
- **No layout algorithms.** Layout is a property (`layout: stack(vertical)`) interpreted by the solver (Chapter 34), not a mixin.
- **No descendant selectors.** A mixin styles its host; styling children is done by the child's own mixin. This eliminates the cascade's most dangerous capability (a rule that reaches into an unrelated subtree) while keeping the useful part.

---

# Chapter 31. Components and their facets

## 31.1 The three facets

```bs
export component SpatialStudio(
    project_id: NonEmpty,
    project_name: NonEmpty = "Orbital Studio"
) uses { Identity, Net, Npu }:
    logic:
        …
    view:
        …
    style using StudioTheme:
        …
```

| Facet | Owns | Optional |
| :--- | :--- | :--- |
| `logic:` | state, stores, derived, lenses, functions, effects, handlers, child tasks | yes |
| `view:` | the semantic content and interactive structure | yes (a headless component) |
| `style:` | visual rules, tokens in scope, layout | yes |

A component's public surface is its parameter list plus its capability row. Everything else is private: internal `state` cannot be written from outside, internal functions cannot be called, and internal types are not visible. The only way in is parameters; the only way out is declared events (callbacks) or stores it writes.

## 31.2 Parameters, bindings, and events

```bs
export component InspectorPanel(
    selected: Option<&mut Block>,
    on_close: fn()
) uses { Storage }:
```

Parameter kinds:

| Kind | Meaning | Direction |
| :--- | :--- | :--- |
| `x: T` | value passed in; changes when the parent re-renders | parent → child |
| `x: &mut T` | a lens the child may read and write | two-way, explicit |
| `on_x: fn(…)` | an event the child raises | child → parent |
| `x: T = default` | optional with default | parent → child |

The `&mut` parameter is the mechanism that replaces both two-way prop binding and context stores. It is explicit in the signature (you can see from the type that the child may write), and the compiler can prove the child writes only through that path.

## 31.3 The `view:` facet is a tree of semantic nodes

```bs
view:
    main.studio label="Collaborative spatial studio":
        header.toolbar:
            h1.title "{project_name}"
            inline.status "{blocks.len} blocks"
            form.command on:submit.prevent=run_command:
                input.command_text:
                    label: "Describe a change"
                    bind: &mut command_text
                button.primary "Apply" kind=submit
```

Node syntax is `element.class[property=value] content_or_children`. Classes are *local style hooks* (matched by the component's `style:` facet), not global selectors. Properties are either presentation attributes handled by the view layer or element-specific attributes (`label`, `kind`, `bind`, `on:`).

The tree is **typed**: every element name resolves to a known interface with required and optional properties, and the compiler checks:

- Required properties are present (`input` requires an accessible name via `label` or `aria-label`).
- Property types are correct (`bind` requires a lens of a compatible type; `on:click` requires a handler of the right arity).
- Children are permitted (`button` may not contain a `button`).
- Semantic nesting is valid (`label` inside `field` inside `form`).
- Accessibility obligations are met (Chapter 32).

## 31.4 Headless and logic-only components

A component with no `view:` is legitimate and useful: a data provider, a keyboard-shortcut registry, a sync supervisor. Its `logic:` facet runs and its parameters/events are its interface.

A component with no `logic:` is also legitimate: a pure presentation unit with parameters. In that case it is nearly a `view` — the difference is that a `component` participates in the tree as a node with a name and can be styled and imported, while a `view` is a local fragment. The rule of thumb: **cross-module means component; local means view.**

## 31.5 Composition and slots

```bs
export component Card(title: str, body: Slots.Content, actions: Slots.Footer = Slots.empty):
    view:
        section.card:
            h2 "{title}"
            content: slot(body)
            footer: slot(actions)
```

Slots are typed content regions: `Slots.Content` accepts arbitrary view content; `Slots.Footer` accepts the restricted vocabulary of interactive elements (so that a footer cannot contain a `main` landmark). Typed slots are how the language prevents the "someone put a full form inside a card's footer" structural bug while keeping composition flexible.

## 31.6 The facet boundary rules

Three rules keep the facets honest:

1. **`logic:` cannot produce markup.** A function in `logic:` returns values; only `view:` builds nodes. This prevents string-built HTML, which is the single largest source of injection vulnerabilities in web applications. There is no `html()` escape hatch; where trusted markup must be embedded (a CMS body, a document), it goes through an explicit `markup(trusted_from: Source)` call that requires a sanitizer or an explicit `Trusted` capability, and the type system tracks it (`markup` is a distinct type from `str`).
2. **`style:` cannot select outside the component.** No global selectors, no `:global`, no descendant combinator reaching past a slot boundary.
3. **`view:` cannot mutate state.** Writes happen in handlers declared in `logic:`; a view node can call a handler but cannot assign to state directly. `bind=&mut` is the exception, and it is a *declared* two-way binding mediated by the runtime.

These three rules are the difference between a unified language and a language that merely hosts several sub-languages in one file.

---

# Chapter 32. The view facet and the semantic web interface

## 32.1 The element vocabulary

The specification enumerates the vocabulary. Organised by role:

| Role | Elements |
| :--- | :--- |
| Document structure | `main`, `header`, `nav`, `section`, `article`, `aside`, `footer`, `fieldset` |
| Text | `h1`–`h6`, `p`, `text`, `inline`, `code`, `output`, `label`, `abbr`, `time` |
| Layout | `box`, `row`, `column`, `grid`, `list`, `table` |
| Controls | `button`, `link`, `form`, `field`, `input`, `textarea`, `select`, `option`, `checkbox`, `radio`, `switch`, `slider`, `combobox`, `dialog` |
| Media | `image`, `audio`, `video`, `canvas`, `iframe` |
| Spatial | `volume`, `solid`, `model`, `mesh`, `particles`, `camera`, `light`, `sky`, `surface` |
| Graphics | `rect`, `circle`, `path`, `polygon`, `group`, `line`, `curve`, `wave` |

Each maps to platform semantics where the platform has them: `main` → `<main>`, `nav` → `<nav>`, `button` → `<button>`, `input` → `<input>` with a typed mode, `dialog` → `<dialog>`. The mapping is the compiler's responsibility, and the specification's requirement is explicit: *"The browser output should retain native keyboard behavior, focus management, accessible names, semantics, and browser interoperability."*

## 32.2 Why semantic output rather than a canvas

A rendering model that paints everything into a canvas or a single div tree can look identical and be unusable: no screen-reader access, no browser find, no native scrolling inertia, no form autofill, no translation, no caret, no system text scaling, no reader mode, no link previews, no printing. The specification's stance — *use native platform features where they are strongest rather than replacing them* — is a commitment to a much larger set of implicit environmental support than a custom renderer can reproduce.

The cost is real: a semantic tree constrains layout possibilities, and some visual designs are genuinely easier with unrestricted positioning. The mitigation is the `free` layout (Chapter 34) and the graphics vocabulary, which allow arbitrary visual composition *inside* a node while the surrounding structure stays semantic.

## 32.3 Accessibility: what the compiler checks

Accessibility is a domain where "checked at compile time" can eliminate a large fraction of real failures, because most failures are structural rather than aesthetic.

**Checked (errors):**

| Rule | Diagnostic |
| :--- | :--- |
| Every interactive element has an accessible name | `A-101` |
| Every `input` has an associated `label` (or explicit `aria-label`) | `A-102` |
| Every `image` has `alt` (possibly `alt=""` for decorative, which must be explicit) | `A-103` |
| Heading levels are not skipped within a section | `A-104` |
| No interactive element nested inside another interactive element | `A-105` |
| Every `form` field set has a `fieldset`/`legend` or an explicit group label | `A-106` |
| Focus order follows document order unless `@focus_order` is declared | `A-107` |
| Every `dialog` declares whether it is modal and where focus goes on open/close | `A-108` |
| A `surface` in a 3D scene exposes its content to the accessibility tree | `A-109` |
| Colour-bearing text/background pairs meet the declared contrast target (where statically known) | `A-110` |
| No `markup` content is injected from an untrusted source without sanitization | `A-111` |

**Checked (warnings):**

| Rule | Diagnostic |
| :--- | :--- |
| A region lacks a landmark role | `A-201` |
| Text smaller than the declared minimum scale | `A-202` |
| Motion-bearing `when` rules lack a `prefers-reduced-motion` variant | `A-203` |
| A control's state is conveyed only by colour | `A-204` |
| Animation longer than the declared budget without a reduced-motion path | `A-205` |

**Not checkable:** whether the label is *meaningful*, whether the interaction design is comprehensible, whether the content is well-written, whether the reading order matches the visual order in a complex layout. The specification says this outright — *"developers remain responsible for meaningful labels, useful interaction design, and correct content"* — and it is the right line to draw.

## 32.4 Focus and keyboard

- Focus order is document order by default. `@focus_order` allows an explicit order for spatial layouts, and its use is a warning (because explicit focus order is a maintenance liability).
- Every interactive element is reachable by keyboard and activatable by Enter/Space as appropriate to its role — properties of the element vocabulary, not something the developer implements.
- `dialog` captures focus while open and restores it on close, with a declared `initial_focus`.
- `field` propagates validation error state to its control's `aria-describedby`, automatically (Chapter 14's validator paths feed this directly).
- Keyboard shortcuts are declared with `on key(…)` and are *registered*, not implemented by hand, which is what makes them discoverable (`std/web` can enumerate them for a help panel) and conflict-checkable (the compiler warns on duplicate shortcuts in the same scope).

## 32.5 Rendering backend selection for 2D graphics

The renderer chooses among SVG, Canvas 2D, and WebGPU based on content and capability:

| Content | Default backend | Rationale |
| :--- | :--- | :--- |
| Few static/semantic shapes, needs DOM accessibility per shape | SVG | native semantics, hit-testing, CSS-consistent |
| Many primitives, per-frame mutation | Canvas 2D or WebGPU | no per-node DOM cost |
| Thousands of primitives with shaders | WebGPU | parallel rasterization |
| Mixed | hybrid: SVG for structure, Canvas/WebGPU for the dense layer | — |

`@render(prefer: svg|canvas|webgpu)` overrides where behavior differs. The specification allows the developer to specify a preference "when backend choice affects behavior", which is honest: the backends differ in anti-aliasing, text metrics, blend modes, and filter support, and a design that depends on those differences needs to say so.

## 32.6 Keyed reconciliation, state preservation, and focus

The `key=` clause on a view loop (Chapter 8, §8.4) is what makes lists behave:

```bs
for block in blocks.ordered_by(|b| b.name) key=block.id:
    solid.item[…]
```

With keys, moving a block in the list moves its node (preserving focus, animation state, and any attached behavior), rather than reusing the node at that index with different data — which is what causes the classic "I typed in a field and the text jumped to another row" bug.

The compiler requires `key=` on any loop whose body contains a focusable element or a stateful behavior, and errors otherwise (`V-301`). This is one of the highest-value checks in the whole language: it converts a subtle, runtime-only, hard-to-reproduce bug into a compile error with a one-line fix.

## 32.7 Server rendering and streaming

Inside a server-produced product, a client artifact can be *rendered* on the server to semantic HTML and streamed:

```bs
export product SpatialStudioProduct:
    client:
        entry: SpatialStudio
        platforms: [browser, desktop]
        offline: cached
```

Rendering modes for web targets:

| Mode | Behavior |
| :--- | :--- |
| `render: client` | empty shell; all rendering on the client |
| `render: server` | full HTML on the server per request |
| `render: stream` | HTML streamed as data becomes available (suspense boundaries flush early) |
| `render: static` | pre-rendered at production time for all reachable routes |

Hydration is **selective and component-scoped**: a component becomes interactive when its code and data are available, and static subtrees never hydrate. This is enforced by the compiler's partition (Chapter 41): a component whose `logic:` is empty hydrates to nothing.

Two hard rules follow from the product model:

- **Server-rendered output must be deterministic** (Chapter 18, §18.6): no unspecified iteration order, no clock reads during render, no randomness. The compiler rejects `Clock`/`Random` effects in a render path targeted at server rendering, which is the compile-time version of the hydration-mismatch bug.
- **A streaming response is not a success signal.** If the client cannot hydrate, it must fall back to the server-rendered HTML and report; the runtime MUST NOT treat a partial stream as complete (the same honesty rule as offline network operations).

## 32.8 Routing and forms

```bs
route "/projects/{id: uid<Project>}" to ProjectView
route "/projects/{id}/blocks/{block: uid<Block>}" to BlockView
```

Routes are typed: parameters are decoded, validated against their types (including `uid` prefixes and refinements), and passed as typed arguments. A malformed URL is a typed 404 or 400, not a crash.

Forms reuse the same domain types and refinements as server logic, *and* validate at the boundary:

```bs
form.command on:submit.prevent=run_command:
    input.command_text:
        label: "Describe a change"
        bind: &mut command_text
```

- **Client-side validation is UX.** It gives immediate feedback using the same `Validator<T>` values (Chapter 14).
- **Server-side validation is security.** The same validators run again on decode, because the client is untrusted (Chapter 22). The compiler's contribution is that *the same declaration* drives both, so they cannot disagree — which is the drift problem of Chapter 1 answered concretely.
- **Progressive enhancement.** A form declares its `action` and `method` (derived from the route and the handler), so it submits and works without JavaScript where the handler can be server-executed. The compiler reports when a form's handler requires client-only capabilities, because that is the case where progressive enhancement silently degrades.

---

# Chapter 33. Graphics, spatial scenes, and signed distance fields

## 33.1 One tree, several media

The `view:` facet uses a unified tree that contains both document nodes and spatial nodes. This is unusual and deliberate: most systems force a boundary between "the DOM" and "the canvas", and the boundary becomes an impedance mismatch (positioning a tooltip over a 3D object requires manual projection and a manual event bridge, and is done wrong in almost every implementation).

```bs
box.workspace:
    volume.viewport label="3D workspace":
        use OrbitRig(distance: 8m)
        use StudioLights(intensity: 2.0)
        sdf.assembly:
            union(blend: blend_radius):
                for block in blocks key=block.id:
                    solid.item[selected=(selected_id == Some(block.id))]:
                        shape: block.shape
                        position: block.position
                        scale: block.scale
    aside.inspector label="Block properties":
        match selected_block:
            case Some(block): …
            case None: …
```

The layout engine treats `volume` as a box that participates in layout; the spatial renderer treats it as a viewport into a scene. A `surface` placed on a solid inside that volume can contain ordinary semantic content, and that content participates in the *document's* focus order and accessibility tree (Chapter 33, §33.5).

## 33.2 The spatial node vocabulary

| Node | Meaning | Notes |
| :--- | :--- | :--- |
| `volume` | a spatial region; the viewport for a scene | participates in layout |
| `solid` | a renderable object with a shape, transform, material | the workhorse |
| `model` | an imported mesh/asset | with declared units and origin |
| `mesh` | procedurally specified geometry | |
| `particles` | a particle system | GPU-backed |
| `camera` | a camera | controllable by rigs |
| `light` | a light source | types: directional, point, spot, area |
| `sky` | environment/background | |
| `surface` | a 2D interface attached to a 3D object | the a11y bridge |
| `sdf` | a signed-distance-field assembly | §33.4 |

## 33.3 Rigs and input

`OrbitRig`, `PlaneDrag`, `Selectable`, `StudioLights` are `std/spatial` behaviors. A **rig** is a behavior that owns camera motion and input mapping:

```bs
use OrbitRig(distance: 8m)
```

Rigs declare their input vocabulary (mouse/touch/keyboard/gamepad/XR controllers) and their accessibility affordances (keyboard orbit, because a pointer-only camera is unusable for keyboard users — the rig declares this and the compiler's accessibility check `A-109`'s sibling `A-112` verifies a keyboard path exists).

## 33.4 Signed distance fields and constructive geometry

```bs
sdf.assembly:
    union(blend: 0.25m):
        for block in blocks key=block.id:
            solid.item:
                shape: block.shape
                position: block.position
                scale: block.scale
```

An SDF assembly describes geometry as a *field* rather than as a mesh. The advantages:

- **Smooth blending** between shapes (the `blend` parameter) without mesh boolean operations.
- **Ray marching** for rendering, so no tessellation is required and detail is resolution-independent.
- **One description for rendering, picking, and collision** — the specification makes this point explicitly, and it is the reason SDFs are in the language rather than in a library: the same field can answer "what colour is this pixel", "what did the user click", and "did these two objects collide", and those three answers cannot disagree.

The honest limits, which the specification states:

- Exactness depends on the field definition and the numerical method: a ray-marched surface at 64 steps has visible banding at grazing angles; a blend of two boxes is not exactly a box.
- Precision is bounded by the float format; an SDF with a large `blend` radius and small features needs `f64` or a domain-decomposition scheme.
- Sharp features are the hard case for SDFs; a `union` with zero blend still rounds edges at the sampling resolution.

The runtime MUST expose these limits "where they affect results" — in practice: expose the sampling parameters, report the max error bound where computable, and never claim an exact intersection test when ray marching was used. This is invariant 11 applied to graphics, and it is the difference between a renderer that can be used for a design tool (where a user will notice a 2 mm error) and one that cannot.

## 33.5 Surfaces: accessibility in space

```bs
surface on solid.item:
    field label="Name":
        input bind=&mut block.name
```

A `surface` places ordinary 2D content onto a 3D object. The critical clause: *"preserving focus order and screen-reader access rather than turning all controls into inaccessible textures."*

The mechanism:

- The surface's content enters the **document's accessibility tree** as a region associated with the spatial object, with a positional description.
- Focus order includes the surface's controls at the position the surface occupies in the view tree, not at an arbitrary global position.
- Screen readers announce the surface and its controls; activation works without a pointing device.
- Surface content scales with distance: below a threshold, the content is exposed as a *summary* region rather than as individual controls (because a 40-control panel at 0.3 m of apparent size is not usable, and pretending otherwise produces an unusable accessibility tree).

This is the only credible answer to "3D interfaces are inaccessible", and it is worth saying plainly that it still requires design effort: an accessible `surface` is a better path than a canvas of controls, not a guarantee of accessibility.

## 33.6 Physics and simulation

`std/spatial` provides rigid-body dynamics, collision detection, and constraint solving. Integration with the reactive graph follows a specific pattern:

```bs
state bodies: [Body] = []
derived positions: [vec3<m>] = simulate(bodies, dt)

on frame(dt: s):
    world.step(dt)              # fixed-timestep accumulator inside the solver
    sync_to_store()
```

The rules that matter:

- **Fixed timestep with an accumulator.** A variable `dt` into a physics solver produces inconsistent results and non-reproducible behaviour; the solver takes a fixed step and the frame handler feeds it real time.
- **Simulation state is not in the reactive graph by default.** Body transforms that change every frame in a store is 60 transactions per second of graph churn; the recommended pattern keeps hot simulation state in the solver and syncs observable state at a declared rate (`@sync(mode: presence(rate: 30hz))` is the same idea for replication).
- **Determinism is declared, not assumed.** A physics solver is deterministic given fixed timestep, fixed iteration order, and no float fast-math; the runtime provides that combination on the CPU, and GPU-solved physics is not bit-reproducible. Chapter 27, §27.3 governs.

---

# Chapter 34. The style facet

## 34.1 Tokens as a module

```bs
export tokens StudioTheme:
    color:
        canvas: oklch(14% 0.012 255)
        surface: oklch(20% 0.015 255)
        ink: oklch(96% 0.005 255)
        accent: oklch(65% 0.19 260)

    material:
        steel: pbr(roughness: 0.28, metalness: 0.92)
```

Tokens live in `.bst` modules and are typed:

| Group | Type | Notes |
| :--- | :--- | :--- |
| `color` | `color` (with declared space) | oklch/oklab/srgb/p3 |
| `space` | length (`px`/`rem`) | spacing scale |
| `radius` | length | |
| `shadow` | `Shadow` | offsets, blur, spread, color, layers |
| `border` | `Border` | width, style, color |
| `type` | `TypeStyle` | family, size, weight, line-height, tracking |
| `material` | `Material` | PBR for spatial; surface treatment for 2D |
| `motion` | `MotionCurve` | duration, easing, and reduced-motion alternative |
| `breakpoint` | length | |

Tokens are typed, which means:

- `bg: $color.accent` type-checks; `bg: $space.s3` does not.
- Contrast can be computed when both sides are static (Chapter 34, §34.6).
- A material token can be used by a 2D surface treatment and by a 3D material, so the theme applies across media.
- A `motion` token carries its reduced-motion variant, so the accessibility rule (`A-203`) is satisfied by construction rather than by remembering.

## 34.2 The deterministic order

The specification defines a five-step resolution order, and everything in this chapter depends on it:

1. **Base rules and inherited design tokens.**
2. **Composed mixins.**
3. **Environment conditions**: viewport size, input modality, color scheme (light/dark), contrast preference, immersive mode.
4. **Component state variants**: `.selected`, `.active`, `.disabled`, `.invalid`, `.dragging`.
5. **Interaction states**: `:hover`, `:focus-visible`, `:pressed`, `:active`.

Later steps win where they conflict. That is the entire model. There is no specificity calculation, no source-order dependence, no `!important`, and no descendant selector that could reach across a component.

Why this is the right model: the *reason* CSS's cascade is hard is not that it has an order, but that its order is a function of selector specificity and source position — two things that change as a codebase grows, in ways that a developer cannot see locally. A fixed five-tier order is a *total* order that any developer can predict from first principles, and it means "why is this red?" has a one-line answer: the highest-numbered tier that sets `bg`.

## 34.3 Environment conditions

```bs
style using StudioTheme:
    .workspace:
        layout: grid(cols: [1fr, 280px])
        grow: 1

    @env(width < 720px):
        .workspace:
            layout: stack(vertical)

    @env(input: touch):
        .toolbar:
            min_height: 48px

    @env(color_scheme: dark):
        .inspector:
            bg: $color.surface_dark

    @env(reduced_motion: true):
        .item:
            transition: none
```

Environment conditions are declared with `@env(...)` and are part of tier 3. They compile to the platform's mechanisms (`@media`, container queries, and capability detection) where those exist, so the result degrades natively: a browser without container-query support gets the base rules and the viewport rules.

The reversible-conditions discipline: an environment block applies only where its predicate holds, and there is no implicit "else" — a design that needs different behavior at two breakpoints declares two conditions. This avoids the mobile-last cascade problem where a base rule written for desktop silently leaks into narrow viewports.

## 34.4 Layout solvers

| Solver | Purpose | Underlying mechanism |
| :--- | :--- | :--- |
| `stack(vertical\|horizontal, gap, align, justify)` | one-dimensional flow | flexbox |
| `grid(cols, rows, gap, areas)` | two-dimensional tracks | CSS grid |
| `flow(wrap)` | wrapping content | flex-wrap |
| `pin(top, right, bottom, left)` | anchored positioning | absolute positioning within a containing block |
| `orbit(center, radius, start_angle)` | radial/spatial arrangement | computed transforms |
| `free` | explicit positioning | absolute, developer-owned |
| `overlay` | stacking layers | z-index-managed stacking contexts |

Layout is declared as a *property*, not as a set of CSS declarations:

```bs
.workspace:
    layout: grid(cols: [1fr, 280px])
    grow: 1
```

Properties are solver-specific and checked: `cols` on a `stack` is an error, `gap` on `pin` is an error, `1fr` outside a `grid` is an error (Chapter 12's context-dependent units). The check is what makes the declaration a *declaration* rather than a suggestion.

`overlay` deserves a note: z-index management is a notorious source of bugs, and the solver handles it by managing stacking contexts per overlay layer, so that a dialog is above all overlays by construction and a tooltip is above a dialog by declaring `layer: tooltip`. The developer declares *semantic layering*, not numbers.

## 34.5 Responsive behaviour without duplicate implementations

The specification's requirement — *"Responsive rules can adapt to available space and input capabilities without requiring separate application implementations"* — is met by three mechanisms:

- **Container-relative units** (`%`, `fr`, `vw`, `vh`, container queries) so that components adapt to their container rather than to the viewport.
- **Environment conditions** in style (tier 3) rather than a separate mobile component tree.
- **Input-modality conditions** so that a touch device gets larger hit targets and a keyboard path, without a second view.

The failure mode this prevents: the `MobileApp`/`DesktopApp` fork, where two implementations drift and the fixed bug in one never reaches the other. The language cannot prevent a team from writing two components, but it removes the *need*.

## 34.6 Contrast, color, and accessibility checking

Where both colors are statically known, the compiler computes contrast and compares to the declared target (WCAG 2.2 AA by default: 4.5:1 for normal text, 3:1 for large text and UI components):

```bs
style using StudioTheme:
    .status_badge:
        bg: $color.accent
        color: $color.canvas      # checked: computed contrast 7.1:1 ✓
```

Dynamic combinations (a color from data, a theme selected at runtime) cannot be checked statically; the runtime provides `contrast(a, b) -> f32` and the development build asserts the target for dynamically themed content, reporting violations in the console and in the accessibility test suite. The specification's phrasing — *"Dynamic combinations still need runtime or design-time validation"* — is exactly this split, and it is the right one: a compiler that claimed to check dynamic contrast would be lying.

## 34.7 Materials and the 2D/3D bridge

`material` tokens describe PBR properties for spatial objects and the corresponding surface treatment for 2D:

```bs
.item:
    material: $material.steel
    when .selected:
        color: $color.accent
```

One declaration serves the 3D solid's material and, where the same node has a 2D presence (in a list, an inspector preview), the 2D treatment that represents it. This is a small but real instance of the language's thesis: a design system that spans media should be one description, not two.

## 34.8 What the style facet refuses

- **No `!important`.** There is no escape from the five-tier order; if a rule cannot be expressed, the design is wrong or the token is missing.
- **No descendant selectors.** A component styles itself and its named slots' allowed properties.
- **No global CSS.** Third-party styles cannot leak in; if a product embeds untrusted content, it does so in an `iframe` or a sanitized `markup` region.
- **No runtime style strings.** Styles are declarative and compiled; there is no `style="…"` string API. This removes the injection surface (`style` attribute injection is a real vulnerability class) as well as the unpredictability.


---

# Part VII — Data and distribution

---

# Chapter 35. Local-first stores and durability

## 35.1 Local by default

A `store` is local unless it opts into more:

```bs
store blocks: table<Block by id> = []
```

"No more" means: in memory, owned by the component's scope, gone on unmount. This is the right default because a store that is silent about persistence should not persist — persistence is a privacy decision (data now exists after the tab closes), a compatibility decision (a schema now must be migrated), and a life-cycle decision (a store now must be cleared). Making it opt-in forces all three to be considered.

Durability is opted into explicitly:

```bs
@durable(scope: project)
store documents: table<Document by id> = []
```

| Attribute | Effect |
| :--- | :--- |
| `@durable(scope: session\|project\|device\|account)` | persists across the scoped lifetime |
| `@durable(scope: project, encryption: at_rest)` | encrypted under a key held by the platform or a capability |
| `@history(limit: n)` | records an operation log (Chapter 27) |
| `@sync(…)` | replicates (Chapter 36) |
| `@quota(size: n)` | bounded storage with an explicit overflow policy |

The `scope` parameter is the interesting design: it declares *what lifetime the data is allowed to have*, which is the question a privacy review actually asks. `session` disappears with the tab; `device` survives and is per-device; `account` follows the user across devices (and therefore implies replication). A store whose scope is `account` without `@sync` is an error, because the claim and the mechanism disagree.

## 35.2 What the runtime guarantees

- **Durable commits.** A committed transaction is written before it is reported as committed. The write is atomic at the record level; the runtime uses the platform's strongest available primitive (IndexedDB transactions, a file with fsync, or an append-only log).
- **Recovery.** After a process interruption, the store recovers to the last durable commit and reports whether recovery involved discarding an incomplete write. It must not silently discard committed data, and it must not silently *keep* uncommitted data as if it were committed.
- **Typed serialization.** Values are stored in the canonical form of Chapter 13, with the type's structural fingerprint alongside, so that a version mismatch is detectable at read time (Chapter 37).
- **Explicit failure.** Storage failures are `Result` values, not exceptions swallowed by the runtime. `Err(StorageError.QuotaExceeded)`, `Err(StorageError.Unavailable)` (private browsing, denied permission), `Err(StorageError.Corrupt { recoverable: bool })`.

That last point has a consequence for how stores are used: any code path that writes durably must handle failure, and therefore the *product* must decide what happens when local storage is unavailable. In a browser, this is common: private browsing modes, quota pressure, and eviction all produce failures. A runtime that pretended otherwise would produce products that silently lose data — which is the worst possible outcome.

## 35.3 Migrations without schema labels

The specification is firm: application source does not carry manually numbered schema versions. Instead:

1. The compiler derives each stored type's structural fingerprint (Chapter 37).
2. The store records the fingerprint of the shape it was written under.
3. On read, if the recorded fingerprint differs, the runtime checks whether the change is **structurally compatible** (additive, no removed required fields, compatible types).
4. If compatible, the value is read with defaults applied for new fields, preserving unknown fields for round-trip.
5. If incompatible, the runtime looks for a declared **conversion**:

```bs
migrate Document from 1 to 2:
    fn upgrade(old: DocumentV1) -> Document:
        Document(
            id: old.id,
            title: old.title,
            blocks: old.content.to_blocks(),   # body changed shape
            updated_at: old.modified
        )
```

6. If no conversion exists, the read **fails closed** with a typed error, and the product must handle it (present a recovery UI, request a newer client artifact, or refuse to activate — Chapter 4, §4.5).

The `migrate … from n to m` syntax is the one place where development-time version numbers appear, and note what they are: *local identifiers within one declaration*, not a global schema registry. The authoritative identity remains the fingerprint. A version attribute on the type itself — `@version(2)`, or the same idea renamed — is rejected, because it is a second identity that the compiler cannot check and a peer can forge; the decision, its costs and its rejected alternatives are recorded in Appendix L, D17.

## 35.4 Durability is not backup

A point worth making explicitly because products get this wrong: `@durable` means "survives a process restart on this device". It does not mean "recoverable if the device is lost", and it does not mean "durable on the server". Those are different guarantees requiring different mechanisms:

| Guarantee | Mechanism |
| :--- | :--- |
| Survives reload | `@durable(scope: session)` or better |
| Survives process crash | `@durable(scope: device)`, atomic commits |
| Survives device loss | `@sync` to a server, or account-scoped storage backed by application infrastructure |
| Survives account loss | Operational backup, outside the language |
| Recoverable at a point in time | `@history` plus server-side snapshots |

A product's data-protection claims should be stated in these terms, and Chapter 46's manifest can carry a `durability:` declaration that the client shows to the user where relevant ("this project is stored locally only" is a meaningful thing to tell someone before they close the laptop).

## 35.5 Storage backends and cost

| Backend | Typical guarantee | Cost |
| :--- | :--- | :--- |
| In-memory | none | cheapest |
| Browser storage (key-value) | survives reload, quota-limited, evacuable | small writes are cheap, large scans are not |
| Browser database (IndexedDB-style) | transactional, larger quota, still evacuable | object-store overhead |
| Origin Private File System | file-like, larger, still subject to eviction | streaming reads/writes |
| Desktop file/sqlite | durable under OS guarantees | real I/O |
| Server database | durable under replication policy | network |

The language does not pick; the product's `platforms:` and the store's `@durable` scope determine the mapping, and the runtime reports the achieved guarantee (not the requested one) through `store.durability()`. A component can therefore adapt: "your work is saved locally" vs. "your work is synced" are different UI states, and the difference must be visible to the user rather than assumed.

---

# Chapter 36. Consistency models, replication, and CRDTs

## 36.1 The three declared modes

```bs
@sync(room: "studio:{project_id}", consistency: causal)
store blocks: table<Block by id> = []

@sync(room: "studio:{project_id}", consistency: strong)
store escrow: table<Bond by id> = []
    invariant: escrow.total_locked <= treasury.balance

@sync(room: "studio:{project_id}", mode: presence(rate: 30hz))
state pointer: vec3<m> = [0m, 0m, 0m]
```

| Mode | Guarantees | Implementation | Appropriate for |
| :--- | :--- | :--- | :--- |
| `eventual` | all replicas converge, if they stop writing; no ordering guarantees | last-writer-wins per field with a total-order tiebreak, or an op-based CRDT | presence, cursors, rapidly changing non-critical values |
| `causal` | convergence **plus** causal order: no replica sees effect before cause | op-based CRDTs with causal delivery (version vectors / dotted version vectors) | collaborative documents, structural editors |
| `strong` | linearizable operations at an arbiter: a single agreed total order | a coordinating server or consensus group; operations serialized | money, scarce resources, invariant-bearing data |
| `presence` | ephemeral, rate-limited, not durable, no convergence obligation | transport-only broadcast with a rate cap and a TTL | pointer positions, selection indicators, typing states |

The specification's warning is essential and this book repeats it in its own words: **a consistency choice is not a magic guarantee.** Declaring `strong` obliges the runtime to use a protocol that provides a single agreed order — which means a round trip to an arbiter, which means latency, and which means unavailability when the arbiter is unreachable. Declaring `causal` obliges the runtime to maintain causal delivery — which means metadata, and a cost on every message. The declaration is a *contract on the runtime*, and the runtime must fail loudly rather than degrade silently when it cannot honour it.

## 36.2 What `eventual` really means

The precise statement, because "eventually consistent" is often used to mean "we hope so":

- **Strong eventual consistency (SEC)**: any two replicas that have received the same set of updates have identical state, regardless of order or duplication. This is achievable with CRDTs and is what `eventual` and `causal` provide.
- **Eventual delivery**: every update reaches every replica, given the network eventually delivers. This is a liveness property and depends on the transport (retry, persistence of the outbox).
- **What it does not provide**: no guarantee about *when*, no guarantee that a read reflects any particular write, and no guarantee about conflicting writes to the same logical field beyond the merge policy.

The merge policy for `eventual` on a plain `table<Block by id>` is last-writer-wins per *field*, using a hybrid logical clock for the total order and the replica identifier as the deterministic tiebreak. That is a policy, and it loses information: two users editing different fields of the same row both win (good); two users editing the same field means one edit is lost (accepted, and documented). The specification's rule — *"arbitrary application objects are not automatically safe to merge; developers must choose or define a valid conflict policy"* — is precisely this. LWW is a policy, not a truth.

## 36.3 `causal` and CRDT collections

For collaborative editing, `causal` mode uses the standard library's CRDT collections:

| Collection | Type | Merge semantics | Use for |
| :--- | :--- | :--- | :--- |
| `table<T by id>` | map | per-field LWW *or* per-field MV-register (declared) | records with independent fields |
| `RgaText` | sequence | RGA (replicated growable array) | text editing with intent preservation |
| `LogList<T>` | append-only sequence | append + tombstone | comments, events, audit-like lists |
| `Counter` | PN-counter | increments/decrements commute | like counts, inventory deltas (non-negative if guarded) |
| `Set<T>` | OR-set (observed-remove) | add wins only if not observed-removed | tags, membership |
| `Map<K, V>` | recursive map | per-key CRDT | nested documents |
| `Graph` | add-only DAG with tombstones | — | dependency graphs, anchors |

Each has a **defined merge** — that is the entire point — and each carries per-operation metadata (a dotted version vector) whose size is the honest cost of the guarantee. A CRDT's metadata grows with the number of concurrent editors and the number of pending operations; the runtime compacts it against a stable checkpoint, and the compaction policy is declared (`@sync(compaction: 1000ops)`).

The choice of register per field is a real decision the language makes explicit:

```bs
@sync(room: "studio:{id}", consistency: causal, register: multi_value)
store blocks: table<Block by id> = []
```

A **multi-value register** preserves concurrent writes and surfaces the conflict to the application (`block.name.conflicts()` returns the concurrent values) instead of silently picking one. For a name field in a design tool, that is the right choice: showing "two people renamed this" is better than losing one. For a position field, LWW is right: nobody cares that two people dragged slightly differently. Making the choice per store (and ideally per field) is the difference between a collaborative product that feels trustworthy and one that randomly reverts edits.

## 36.4 `strong`: what it costs and what it buys

A `strong` store requires an arbiter: a service that serializes operations into a total order. In BetterScript terms:

```bs
@sync(room: "escrow:{id}", consistency: strong, arbiter: EscrowService)
store escrow: table<Bond by id> = []
    invariant: escrow.total_locked <= treasury.balance
```

The arbiter is a `service` (Chapter 41) that:

1. Receives operations.
2. Checks the store's declared `invariant` against the current state *and* the proposed operation.
3. Appends the operation to a durable, ordered log (per-room).
4. Broadcasts the ordered operations.
5. Rejects operations that would violate the invariant, with a typed error.

The invariant is the key language feature. It is not a comment: it is checked by the compiler for well-formedness (it must reference only the store and declared read-only dependencies), compiled into the arbiter's check, and *re-verified on the client* before an optimistic local application so that the client does not briefly display an illegal state.

What `strong` costs:

- **Latency**: every write is a round trip. The client may apply optimistically and roll back on rejection, and the rollback is a *declared* behavior (`optimistic: true`), not a surprise.
- **Availability**: if the arbiter is unreachable, writes fail (with a typed `Unavailable`, never a silent success — invariant 7).
- **Partition behaviour**: `strong` stores are not available during a partition of their arbiter, by definition. A product that requires offline editing of such a store is asking for the impossible, and the compiler flags a client target whose `offline: cached` policy includes a `strong` store: it can serve *reads* from cache but must refuse writes with a clear message.

## 36.5 Rooms, membership, and presence

```bs
@sync(room: "studio:{project_id}", consistency: causal)
```

A **room** is a named replication domain. Membership is authorized by the application (a capability: joining a room requires a token the service issues after an authorization check). Presence is a separate channel with distinct properties:

```bs
@sync(room: "studio:{project_id}", mode: presence(rate: 30hz))
state pointer: vec3<m> = [0m, 0m, 0m]
```

- Presence is **ephemeral**: not durable, not replayed for a late joiner beyond the current value.
- Presence is **rate-limited**: 30 Hz declared, enforced by the transport; higher rates are dropped rather than queued.
- Presence is **public by default** in the room: an information-flow sink (Chapter 17), so a `Secret` cannot be a presence value.
- Presence **expires**: a client that disappears has its presence dropped after a declared TTL (default 10 s), so a crashed peer does not leave a ghost cursor.

The separation between a replicated store and presence is important: they have different lifetimes, different costs, and different failure semantics, and a language that made cursors into replicated data would make every cursor a durable write.

## 36.6 Convergence testing

***Elaboration.*** The toolchain should generate convergence tests for every `@sync` store: apply random operation sequences to three replicas in three different orders, deliver them with random duplication and delay, and assert that the final states are identical (and, for `strong`, that the total order matches the arbiter's). This is cheap to generate, it is the only way to find merge bugs before users do, and it should run in CI on every change to a replicated type. Chapter 49 develops the technique.

## 36.7 The honesty ledger

Because this is where products most often misrepresent what they guarantee, a table the specification implies and this book states:

| Claim | Requires | If not provided |
| :--- | :--- | :--- |
| "Your edits are safe offline" | durable local store + eventual/causal sync | edits lost on eviction |
| "Everyone sees the same document" | causal or strong + eventual delivery | divergence on partition |
| "No double-booking" | strong + arbiter + invariant | races, oversell |
| "Nothing is lost" | durable + history + server sync | loss on device failure |
| "Live cursors" | presence channel | — |
| "Undo works everywhere" | history on all mutated stores + causal undo (not local undo) | undo that resurrects others' changes |

The last row deserves a note: **undo in a collaborative setting is not local undo.** Undoing your own operation must not revert a change someone else made afterwards. The correct semantics is *selective undo* of your operations, inverted and re-applied, which requires causal metadata and is provided by the CRDT layer — and a product that implements undo as "revert to the previous state" will produce the notorious "undo deleted my colleague's work" bug. The language provides the correct primitive; the product must use it.

---

# Chapter 37. Structural data compatibility

## 37.1 The problem

Two peers in different versions must exchange data. One is a server updated last week; the other is a client three weeks stale because its user has been offline. They must agree on:

- Which fields exist and which are optional.
- Which types are compatible (an `i32` widened to `i64`? a `str` refined to `NonEmpty`?).
- What to do with fields one side does not know.
- Whether the exchange is safe at all.

The classic answers are version numbers and hand-written schemas, and both drift. BetterScript's answer is that **the type is the schema**, and compatibility is derived from the structural description of the types.

## 37.2 The structural description

For each type used across a boundary, the compiler derives a description like:

```text
Block {
  anchor:  Option(uid(Block))    [absent-ok, preserve]
  id:      uid(Block)            [required]
  name:    str                   [required, refined(NonEmpty), unitless]
  position:vec3(Quantity(m))     [required]
  scale:   Quantity(m)           [required, refined(0.2..=3.0), default(1.0m)]
  shape:   Shape{Cube|Sphere|Cylinder(radius: Quantity(m), height: Quantity(m))}
}
```

Its hash is the **fingerprint**. Notes on the design:

- Field order is normalized (code-point order), so moving a field is not a change.
- Refinements are *part* of the description. Adding a refinement is therefore not a compatible change (an old peer might send a value that violates it) unless the refinement is marked `@boundary_checked` (validated on receipt, so the receiver can enforce it regardless of the sender's version).
- Units are part of the description; changing `m` to `cm` is a change, because a peer reading `m` from a `cm` payload is exactly the Mars-Orbiter failure.
- Labels are part of the description (Chapter 17): a `Secret<T>` field cannot be read by a peer whose channel does not permit the label.
- Defaults are part of the description, which is how an absent field is filled.

## 37.3 Compatibility classes

Compatibility is a function of the *pair* of descriptions, computed at connect time:

| Change | Compatible? | Rule |
| :--- | :--- | :--- |
| Add an optional field with a default | **yes**, automatic | old readers ignore; new readers default |
| Add a required field without a default | **no** | old writers cannot produce it |
| Remove a field marked `@preserve_unknown` | **yes** | the value is carried through untouched |
| Remove a field without `@preserve_unknown` | **yes**, if no reader requires it | writers omit it; readers must have a default |
| Widen a numeric type (`i32` → `i64`) | **yes** | values fit |
| Narrow a numeric type | **no** | overflow |
| Change a unit | **no** | ambiguous semantics |
| Add a refinement (`@boundary_checked`) | **yes** | receiver validates |
| Add a refinement (not boundary-checked) | **no** | peer may violate |
| Add an enum case to a closed enum | **no** | exhaustiveness break |
| Add an enum case to an `open` enum | **yes** | unknown case handled explicitly |
| Rename a field | **no** | unless a `@alias(old_name)` is declared |
| Change a field's type to a convertible type with a declared `convert` | **yes** | converter applied on receipt |
| Tighten a label (`Internal` → `Secret`) | **yes** (restrictive) | receivers must handle the label |
| Loosen a label (`Secret` → `Internal`) | **no** | would release data silently |
| Change a `uid<T>` type parameter | **no** | identity domain changed |

The rules are conservative on purpose. The specification's stance — *"Incompatible changes fail closed unless the developer supplies an explicit conversion function"* — means the default is refusal, and the developer opts into compatibility with an explicit declaration. That is the correct default: a false compatible-verdict is a data-corruption incident, while a false incompatible-verdict is a deploy that requires a conversion function.

## 37.4 Negotiation

At a connection (client↔server, peer↔peer, client↔durable-store):

```text
1. Both sides present their type fingerprints for the contracts in use.
2. If fingerprints match exactly → proceed, zero overhead.
3. If not → exchange structural descriptions.
4. Compute the compatibility class for each contract.
5. If all compatible → proceed, applying defaults/preservation/converters.
6. If any incompatible and a converter is declared → apply the converter (with a
   declared direction: the older side converts, or the newer side, per the
   declared policy).
7. If any incompatible and no converter → refuse the connection with a typed
   error naming the contracts and the specific offending change.

```

![Figure 37.1 — Connection-time negotiation, whose default verdict is refusal.](diagrams/compat.svg)

**Figure 37.1 — Connection-time negotiation, whose default verdict is refusal.**

Step 7 is the one that must never be softened. A client connecting to a server it cannot talk to should say so, and the product should offer the user an update path — not silently degrade.

## 37.5 Unknown fields

```bs
@preserve_unknown
store documents: table<Document by id> = []
```

Preservation matters for two scenarios:

- **Rollouts**: an older client reading a newer record must not drop the fields it does not understand, or the next save from that client will destroy the newer version's data. This is the "old client corrupts new data" incident, and it is entirely preventable.
- **Multi-writer**: different components may write different subsets of a record.

`@preserve_unknown` makes the carrier hold unknown fields and write them back. The budget matters (unknown fields consume storage and bandwidth), so the declaration takes an optional `limit:` and the runtime reports when the limit evicts something — an honest failure rather than silent loss. The alternative policy, `@drop_unknown`, is available and is appropriate for ephemeral or fully-controlled data.

## 37.6 The wire format

The default encoding is a canonical, self-describing binary format:

- Field names (not positions) in a header table, with an index for compactness.
- Values in canonical form (Chapter 13).
- Type fingerprint in the message envelope, so a mismatch is detectable before decoding.
- Streaming-friendly framing, with declared per-frame size limits.
- Optional textual variant (JSON-shaped) for interoperability with non-BetterScript systems, with the same structural description available as JSON Schema for external consumers.

The specification does not mandate a byte format, and it should not: formats will change. What it does mandate is that the *description* is derived from the type and that compatibility is computable from descriptions — which makes the byte format replaceable without touching application code. That is the durable decision, and it is the right place to put the portability boundary.

## 37.7 Notifications and migrations in products

The specification adds a lifecycle that most compatibility documents omit: **what happens to peers when a change is incompatible and clients already exist.**

- A production build computes, for each contract, the set of fingerprints it can speak.
- The manifest carries that set.
- The distribution service can refuse to serve an artifact to a client that cannot speak to the current server, and can instead serve a compatibility build (the previous artifact) until the client updates — this is `updates: atomic` plus a server-side compatibility window.
- A service declares the window it keeps: `compat: [current, previous]`, meaning it will speak the previous contract for a declared period. The toolchain checks that this is satisfiable given the declared converters.

Without this, an incompatible change becomes "everyone must update at once", which is a fiction for any product with offline clients.

---

# Chapter 38. Session types and global protocols

## 38.1 The problem

Distributed protocols fail in a characteristic way: each participant implements a local state machine, and the state machines disagree. The client thinks it is in step 3; the server thinks step 2 has not completed. The failure is not in either program — each is internally consistent — but in the *relationship*, which no single program's types describe.

Session types fix this by describing the relationship as one object and projecting it to per-participant views.

```bs
session Approval(architect: did, regulator: did):
    architect -> regulator:
        Submit(design_hash: hash<Design>, proof: ZkProof)

    choice at regulator:
        case Approve:
            regulator -> architect:
                Certified(design_hash: hash<Design>)
        case Reject:
            regulator -> architect:
                Denied(reasons: NonEmpty)
```

## 38.2 The declaration and what it means

- `session Name(participants…)` declares a **global protocol**: a single description of the interaction among named roles.
- `A -> B: Message(payload)` declares a send from `A` to `B` with a typed payload.
- `choice at P:` declares a branch decided by participant `P`; every other participant must handle every case.
- Recursion (`loop … `) and sequencing are available; the specification's examples are linear, and the full grammar is in Appendix A.

The compiler checks the global protocol for **safety properties**:

| Property | Meaning |
| :--- | :--- |
| Well-formedness | every role appears, messages are typeable, branches are exhaustive |
| Choice determinacy | exactly one role decides each `choice`; other roles' behaviour is determined by the received message |
| Linearity of interaction | each message is received exactly once by exactly one participant |
| Deadlock freedom (for the supported fragment) | the projection is a valid local protocol with no circular waiting |
| Resource ownership | a message carrying a `Linear<T>` transfers it; the sender cannot use it afterwards |

And then **projects** the global protocol to each role's endpoint API: for `architect`, a typed API with `send_submit(…)` and `recv()` returning either `Certified` or `Denied`; for `regulator`, the mirror. Application code uses those APIs, and the compiler enforces the sequence:

```bs
on recv Approval.Certified(certificate):
    approval = Some(certificate.design_hash)
```

A participant that tries to `recv` before `send`, or that forgets a branch, or that handles a message meant for another role, gets a compile error at the call site.

## 38.3 What is proved, and what is not

The specification is careful, and this is the single most important paragraph in this chapter to read uncharitably:

> *"The compiler can establish protocol safety properties such as valid message order, matching send and receive types, and correct branch handling. Application-level liveness still depends on participants, network availability, timeouts, and the protocol's assumptions."*

So:

- **Proved:** message ordering within the protocol, type agreement, branch completeness, ownership transfer.
- **Not proved:** that the other party is honest, that messages arrive, that a party does not stall forever, that the protocol's *business* assumptions hold (that the regulator is independent, that the design hash refers to the design that was submitted), that a malicious participant cannot send extra messages (which is a runtime check: unknown messages are rejected and logged).
- **Not proved:** that the protocol is *fair*. A protocol where one party can always stall is well-typed and useless.

Deadlock freedom deserves a specific honesty note: session-type deadlock freedom results hold for specific calculi with specific restrictions (no recursion through choices that can deadlock, no asymmetric dependencies with unbounded buffers). The specification's "for the supported fragment" phrasing is correct, and an implementation must document its fragment. A protocol outside the fragment gets a warning, not silence. → **Closed in edition 3** (P11, §57.4): the fragment is named and versioned (`regular-tree-v1`), compatibility is bounded-model-checked to a depth the manifest declares, each session carries a `conforming` or `unchecked` verdict, and a `strict` product refuses the unchecked ones (`S-604`).

## 38.4 Sessions and the rest of the language

- **Sessions carry resources.** `Submit` carries a `ZkProof`; a bid message carries `Linear<Bond>` (Chapter 16). The projection makes the ownership transfer compile-checked on both sides.
- **Sessions carry labels.** A message payload's label must be permitted by the channel and by the recipient's context (Chapter 17); the compiler checks it at the projection.
- **Sessions are versioned like data.** A protocol's structure has a fingerprint; two peers with different protocol versions cannot start a session, and the refusal is the same typed error as §37.4.
- **Sessions compose with services.** A `service` operation may open a session; the manifest declares the protocol so that clients can be checked at load time.
- **Sessions do not replace idempotency.** A protocol's retransmission is the transport's business; a session step that is retried must be idempotent, and `std/net` provides request identifiers for this.

## 38.5 A worked projection

For the `Approval` session, the generated endpoint types are:

```bs
# architect's view
enum ApprovalArchitect:
    step0: send Submit(design_hash, proof) -> ApprovalArchitectWait
enum ApprovalArchitectWait:
    Certified(hash<Design>)
    Denied(NonEmpty)

# regulator's view
enum ApprovalRegulator:
    step0: recv Submit(design_hash, proof) -> ApprovalRegulatorDecide
enum ApprovalRegulatorDecide:
    send Certified(hash<Design>) -> Done
    send Denied(NonEmpty) -> Done
```

The point of the projection is that *neither side can express an illegal sequence*. The architect's API has no `recv` before `send`; the regulator's API cannot send `Certified` without receiving. This is the same guarantee a typestate gives within one program (Chapter 16, §16.5), lifted to a relationship.

---

# Chapter 39. Declarative relations

## 39.1 Relations

```bs
rel anchored_on(parent: uid<Block>, child: uid<Block>):
    blocks[child].anchor == Some(parent)

rel supports(parent, child) :- anchored_on(parent, child)
rel supports(parent, leaf) :-
    supports(parent, child), anchored_on(child, leaf)

derived impacted: [uid<Block>] =
    match selected_id:
        case Some(root): query(|id| supports(root, id))
        case None: []
```

A `rel` declares a relation over application data, in a Datalog-like form:

- **Extensional relations** (rules whose body is a condition over stores) derive their tuples from the current data. `anchored_on` is extensional: it is computed from `blocks`.
- **Intensional relations** (rules with `:-` bodies) are defined recursively from other relations. `supports` is transitive closure over `anchored_on`.
- **Queries** (`query(|id| supports(root, id))`) evaluate a relation for a binding, producing a set.

## 39.2 Why relations, and not loops

The alternative is to write the traversal by hand:

```bs
fn impacted(root: uid<Block>) -> [uid<Block>]:
    let mut seen = Set<uid<Block>>()
    let mut stack = [root]
    while let Some(cur) = stack.pop():
        for child in blocks.values().filter(|b| b.anchor == Some(cur)):
            if seen.insert(child.id): stack.push(child.id)
    seen.to_list()
```

This is correct on the first day and wrong on the five hundredth, because:

- It is recomputed wholesale on every change (O(n) per edit instead of incremental).
- It is re-implemented per feature with slightly different semantics (does it include the root? does it handle cycles?).
- It cannot be optimized by the compiler, because it is an opaque loop.
- It cannot be checked for termination or stratification, because it is arbitrary code.

A relation is a *declaration* whose semantics are fixed, whose maintenance can be incremental, and whose recursion can be checked for well-definedness (stratification: no relation may depend negatively on itself through a cycle; the compiler rejects `rel p(x) :- not q(x), …` where `q` depends on `p`).

## 39.3 Incremental maintenance

The specification's requirement: *"The compiler can incrementally maintain supported relations as their inputs change… The runtime updates affected results rather than rerunning every query blindly."*

The mechanism, for the supported fragment:

1. Each extensional relation is materialized as an indexed set, maintained from store deltas (insert/remove/modify of rows and fields).
2. Each intensional rule is maintained by **semi-naive evaluation** over deltas: when a base tuple is added or removed, the delta is propagated through the rules, and only newly-derivable (or newly-invalidated) tuples are updated.
3. Recursive relations are handled with the standard delta-propagation scheme for recursive Datalog (a worklist algorithm with per-iteration deltas), which is what differential dataflow does in a more general setting.
4. Queries subscribe to the relation's delta stream, so a `derived` over a query recomputes only when the query's result actually changes (Chapter 24's cut-off applies at the relation level).

The supported fragment: **monotone or stratified-negation Datalog with equality, arithmetic comparisons, and no aggregation over unbounded recursion**. Aggregation (count, sum, min) is supported over non-recursive relations. Recursive aggregation is rejected with a clear diagnostic, because its incremental maintenance is a research problem, not a shipped feature — and a language that shipped it as if it were settled would be lying about its guarantees. → **Partly closed in edition 3** (P8, §57.3): aggregates that are monotone over a bounded join-semilattice (`min`, `max`, union, `count`, non-negative `sum`) are admitted over recursion and maintained with a DRed support index; everything else must declare `@nonmonotone` and recompute under a budget, and incremental non-monotone aggregation stays refused (`R-604`).

## 39.4 Where relations earn their keep

| Use | Relation |
| :--- | :--- |
| Ownership/containment hierarchies | transitive closure over `parent` |
| Permissions | reachable-through-group membership |
| Dependency impact | what breaks if X changes |
| Structural queries | all descendants satisfying a predicate |
| Scheduling | topological order over dependencies |
| Consistency checks | pairs violating an invariant |

The permissions case is worth a note: a permission check expressed as a relation is *auditable* in a way that an imperative check is not. `may_edit(user, doc) :- member(user, team), owns(team, doc)` can be reviewed, tested with property tests, and shown to an auditor. Its imperative equivalent is scattered across middleware and a database query, and no one can state it.

## 39.5 Cost and honesty

Relations are not free:

- **Memory**: materialized relations occupy space proportional to their size; the declaration should carry a `@max_rows(n)` bound where the domain is unbounded, with a declared overflow behaviour (reject, or degrade to on-demand evaluation with a warning).
- **Maintenance cost**: each store delta propagates through the rule graph. For a rule with a large fan-out, the per-edit cost can exceed the per-query cost of a full recomputation; the toolchain reports the maintenance class of each relation and the runtime's statistics identify hot relations.
- **Stratification limits**: the compiler rejects programs outside the fragment, and the diagnostic explains the restriction rather than merely refusing.

---

# Chapter 40. Zero-knowledge computation

## 40.1 The construct

```bs
@zk
fn prove_compliance(
    design: Secret<Design>,
    rule: ZoningRule
) -> ZkProof:
    design.height <= rule.max_height
    and design.footprint <= design.lot_area * rule.max_coverage
```

`@zk` marks a **pure** function whose result is a predicate, compiled into a circuit such that a proof can be produced showing "there exist inputs satisfying this predicate" (or "this public statement is true") without revealing the private inputs.

## 40.2 What the compiler does

1. **Restrict to the supported subset.** Only operations with a circuit encoding are permitted: integer and fixed-point arithmetic, comparisons, boolean logic, hashing (in the circuit), Merkle path verification, and a declared set of range and membership checks. Everything else — floating-point arithmetic, strings beyond declared-length byte arrays, dynamic allocation, unbounded loops, nondeterministic operations, capability calls — is **rejected with a clear diagnostic**, never approximated.
2. **Lower to a circuit** in the backend's constraint system (R1CS/PLONK-ish, depending on the backend).
3. **Generate prover and verifier APIs** with typed public/private parameter lists: `Secret<T>` parameters are private witnesses; other parameters are public inputs.
4. **Report the circuit's cost** (constraint count, proving time estimate, proof size) so that a developer can see whether the predicate is practical.

## 40.3 What a proof establishes, and what it does not

This is the part of the chapter to read carefully, because the temptation to overclaim is enormous.

**Established:** given a verifier that checks the proof against the circuit's verifying key, *the prover knew a private witness satisfying the declared predicate over the public inputs*. That is all, and it is already remarkable.

**Not established:**

- **That the private data is true.** The predicate is `design.height <= rule.max_height` *for the design the prover chose to commit to*. If the prover can choose a convenient design, the proof is worthless. Soundness of the *decision* requires a binding between the committed design and the real one — a signature by an authority that inspected it, a hash committed earlier in a public registry, or an attestation. The specification says exactly this: *"it does not prove that the input data was truthful before it entered the system. That requires trusted data sources, signatures, or other attestations."*
- **That the rule is the right rule.** A zoning rule is a parameter; a prover using an outdated rule produces a valid proof of an irrelevant statement. The rule's identity must be public input and bound to the proof.
- **That the verifier is honest.** A verifier that accepts any proof, or that uses a verifying key from an untrusted source, provides nothing.
- **That the computation leak-free.** The proof reveals nothing about the witness, but the *timing* of proving, the *size* of the witness, and the *network metadata* of submission can leak. Chapter 17's non-goals apply.
- **That the result is timely.** A proof of a state at time T says nothing about time T+1; freshness requires a challenge, a timestamp in the public input, or a revocation mechanism.

## 40.4 Trusted setup and the setup problem

Circuit-based proving systems typically require parameters. Depending on the backend:

- **Universal/updatable setups** (PLONK-family with a universal SRS) require one ceremony for the curve, then per-circuit keys.
- **Transparent systems** require no setup but have larger proofs or slower verification.
- **Circuit-specific setups** require a ceremony per circuit, which is operationally heavy.

The compiler's job is to *record* which setup regime the generated circuit requires and to make that a declared property of the artifact, so that the product manifest carries "this product's proofs rely on setup ceremony X with these participants". A product that depends on a compromised setup has no soundness, and the dependency must be visible.

## 40.5 Cost, and when not to use it

| Predicate complexity | Practical? |
| :--- | :--- |
| A few comparisons and additions | yes, milliseconds |
| Hundreds of range checks | yes |
| Signature verification inside the circuit | yes but expensive (thousands of constraints) |
| Hashing a large document | use a Merkle tree, prove a path — not a whole-document hash |
| Machine learning inference | possible but large; verify the *output* claim differently where possible |
| Floating-point physics | no; use fixed-point with declared scaling |

The honest advice: **use `@zk` when the disclosure is the problem**, not as a general privacy mechanism. If the verifier may be trusted with the data, a plain signed message is cheaper. If the data must stay private from the verifier, a proof is the only tool — and then the discipline of binding the private data to reality (§40.3) is where the engineering effort actually goes.

## 40.6 Interaction with the rest of the language

- **`@zk` functions are pure**, so they interact cleanly with the effect system: no capabilities, no clock, no randomness (a proof must be deterministic), and no allocation beyond declared bounds.
- **`Secret<T>` parameters** are witnesses. The function's *return* type is a `ZkProof`, which is `Public` (it is meant to be shared) — a distinction the information-flow checker enforces: you cannot accidentally return witness data in the proof's public inputs unless it is declared public.
- **The proof is a value** that can be attached to a protocol message (Chapter 38's `Submit(design_hash, proof)`), stored, or verified by a service. Verification cost is small and can run on the client.
- **The proving key is an artifact** distributed with the product; its integrity is part of the manifest (Chapter 46), because a corrupted proving key produces invalid proofs, and a corrupted *verifying* key produces a verifier that accepts anything.


---

# Part VIII — Heterogeneous computing

---

# Chapter 41. Execution targets and placement

## 41.1 The target set

| Target | Executes | Strengths | Constraints |
| :--- | :--- | :--- | :--- |
| **CPU (native/wasm32)** | application logic, coordination, general compute | universal, predictable | slower for massively parallel work |
| **WebAssembly** | portable compute, SIMD, workers | sandboxed, fast, near-native for numeric code | no direct DOM, linear memory, module size |
| **GPU (WebGPU)** | graphics, parallel numerics | throughput | no exceptions, no recursion, memory model restrictions, no pointer-chasing |
| **NPU (WebNN / platform runtimes)** | neural inference | power efficiency, speed | narrow operation set, immature, flag-gated in 2026 |
| **Edge** | routing, latency-sensitive compute, coordination | proximity | no durable large state, cold start |
| **Server** | authoritative logic, data, jobs | full authority, durability | latency, cost |

The 2026 reality that shapes this chapter: WebGPU reached broad cross-browser support in early 2026 and is the practical GPU API; WebNN reached W3C Candidate Recommendation in January 2026 but remains flag-gated or unimplemented in most browsers outside Chromium on Windows, with NPU backends in preview. A language designed in 2026 must therefore treat **NPU as an optimization with a CPU/GPU fallback**, not as a baseline. The specification's progressive-capability invariant says exactly this, and the implementation status confirms it.

## 41.2 Declaring a target

```bs
@wasm(simd: true)
fn solve_constraints(input: [Constraint]) -> [vec3<m>]:
    …

@gpu(workgroup: 256)
fn update_particles(particles: &mut [Particle]):
    …
```

Attributes on functions declare a *preference* and its parameters:

| Attribute | Parameters | Semantics |
| :--- | :--- | :--- |
| `@wasm(simd: bool, threads: bool)` | | prefer WASM; request SIMD/threads |
| `@gpu(workgroup: n, precision: f32\|f16)` | | prefer GPU; workgroup size |
| `@npu(prefer: local\|remote\|any, max_latency: duration)` | | prefer NPU/inference accelerator |
| `@cpu` | | explicit CPU (opt out of acceleration) |
| `@required` | modifies the above | the target is mandatory; failure to obtain it is a runtime `CapabilityUnavailable` |
| `@fallback(fn)` | | the function to use when the target is unavailable |

Three rules make the model safe:

1. **A preference is not a promise.** Without `@required`, the runtime may place the work on the CPU. The compiler reports the fallback that will be used.
2. **`@required` without `@fallback` is a product-level commitment.** The manifest then declares the requirement, and a client that cannot satisfy it is refused at install/first-use with a clear message — not with a runtime failure mid-interaction.
3. **`@fallback` must be type-compatible.** Same signature, same effects, and the compiler checks that the fallback does not require *more* capabilities than the preferred path (otherwise the fallback would be an authority escalation).

## 41.3 Why placement is a typing problem

The specification's product edition makes placement explicit: *client, server, and edge execution are separate placement decisions within one product.* BetterScript expresses that in the type system rather than in configuration, with three mechanisms:

**(a) Capability-based placement.** A function's `uses` row determines where it may run:

| Capability | Client | Edge | Server | Production |
| :--- | :--- | :--- | :--- | :--- |
| `Clock`, `Random` | ✓ | ✓ | ✓ | ✓ |
| `Net` | ✓ (scoped) | ✓ | ✓ | — |
| `Storage` | ✓ (scoped) | ✓ (ephemeral) | ✓ (durable) | — |
| `Identity` | ✓ (session keys) | — | ✓ | ✓ |
| `Audit` | — | — | ✓ | ✓ |
| `Gpu` | ✓ | limited | ✓ | — |
| `Npu` | ✓ | ✓ | ✓ | — |
| `Files` | desktop only | — | ✓ | ✓ |
| `Process` | — | — | ✓ | ✓ |
| `Deploy` | — | — | — | ✓ |

A function requiring `Audit` cannot be placed on a client: the compiler rejects a client entry point that reaches it, with a diagnostic naming the reachability path. This is the mechanism behind Chapter 4's claim that shipping a server credential to a browser is a type error.

**(b) Service boundaries.** A `service` is server-placed by declaration, and a component's call to it is a typed remote call:

```bs
export service SpatialStudioService:
    fn load_blocks(project_id: str) -> Result<[Block], ApiError>
        uses { Identity, Storage }
```

The compiler generates the client-side stub (with the same signature minus the server-only effects), the server-side handler, the wire contract, and the authorization hook. The generated stub is where boundary validation happens on the way back (Chapter 14, §14.3), automatically.

**(c) Product declarations.** `product.client.platforms`, `product.server.services`, `product.delivery.*` describe the deliverable; the compiler partitions code to satisfy them and reports any definition reachable from a target where its capabilities are unavailable.

## 41.4 The partition algorithm

***Elaboration.*** A defensible partition algorithm, in order:

1. **Root set**: `product.client.entry` and each declared worker → client roots; `product.server.services` and each job → server roots.
2. **Reachability**: compute the closure of each root over the call graph, treating protocol dispatch tables and manifest-declared operations as additional roots.
3. **Constraint propagation**: for each definition, compute its capability row (transitively). If a definition reachable from a client root requires a server-only capability, it is an **error**, reported with the shortest path from the root.
4. **Duplication decisions**: a definition reachable from both client and server (a pure validation function, a shared type) is *duplicated* into both artifacts, unless it is effectful or stateful, in which case it must live in exactly one place and be reached remotely.
5. **Split points**: a component whose `logic:` is server-placed and whose `view:` is client-placed becomes a *server-rendered component with client hydration* where supported, or a remote-state component otherwise.
6. **Minimization**: dead code eliminated per artifact (Chapter 6, §6.5).
7. **Manifest generation**: permissions per artifact, contract fingerprints, entry points, asset hashes.

![Figure 41.1 — Partitioning one source project into client, worker, edge and server artifacts.](diagrams/placement.svg)

**Figure 41.1 — Partitioning one source project into client, worker, edge and server artifacts.**

Step 4 deserves emphasis: **duplication is the right default for pure code**. A validator that exists on both sides is not a violation of Chapter 1's "two descriptions" critique, because both copies are *generated from one declaration* and checked for identical fingerprints. The alternative — validating only on the server — produces latency and a worse UX; validating only on the client produces a vulnerability. Duplicating the *derived* validator is the only correct answer, and it is only safe because the validator is derived rather than written twice.

## 41.5 WebAssembly: the portable compute target

- **Module granularity.** One WASM module per client artifact plus lazily-loaded modules for features reachable only from `loading: on_demand` boundaries.
- **Memory.** Linear memory with a declared initial size and a growth policy; no shared memory without `@shared` (Chapter 26, §26.6).
- **SIMD** is used when `@wasm(simd: true)` and the runtime reports support; the fallback is scalar code, which must exist and must be tested (Chapter 49).
- **WASI-style capabilities** on server/edge targets map onto BetterScript capabilities directly: `Storage` → preopened directories scoped to the capability; `Net` → a socket capability scoped to hosts; `Clock`/`Random` → the runtime's implementations, so replay remains possible.
- **Size budget.** The specification's "a simple product should not download spatial physics" is a build requirement: the module for a simple product should be small (tens of KB), achieved by per-feature modules and reachability pruning. Chapter 50 gives numeric budgets.

## 41.6 GPU: what can and cannot be expressed

A `@gpu` function's body is restricted to what the GPU can execute:

| Feature | Permitted on GPU |
| :--- | :--- |
| Arithmetic on numeric types and vectors | yes |
| Control flow | yes (uniform and divergent), with loop bound declarations |
| Atomics | yes, declared, with memory-order annotations |
| Function calls | yes, but no recursion; inlined by the compiler |
| Allocation | no; buffers are declared and bound |
| Exceptions, `Result` | no; errors are declared flags |
| Hash maps, `[T]` dynamic lists | no; use fixed-shape arrays |
| Strings | no (bytes with declared length) |
| Closures with capture | no |
| `Linear<T>`, `Secret<T>` | no (no meaningful meaning on a GPU) |

The compiler rejects a `@gpu` body that uses an unsupported construct with a diagnostic naming the construct and its nearest supported alternative — this is the same discipline as `@zk` (Chapter 40): **reject, never approximate.** Silent approximation of a computation on a different execution model is the worst possible behavior for a language, because the result is subtly wrong in ways that only appear on some hardware.

Determinism: GPU compute is not bit-reproducible across vendors, drivers, and workgroup schedules (Chapter 27, §27.3). The runtime exposes a `@gpu(deterministic: true)` variant that restricts the body to operations with a defined order (no atomics without declared ordering, no floating-point reductions without a declared tree), which makes results reproducible on the same device class. Products that need cross-device reproducibility must not use GPU paths for the non-reproducible part.

## 41.7 NPU and the fallback chain

```bs
@npu(prefer: local, max_latency: 40ms)
fn understand_command(request: str, context: [Block]) -> Result<SpatialIntent, InferenceError>
    uses { Npu }
```

The runtime resolves the request through a chain:

```text
1. Local NPU via a supported platform runtime   (fastest, most private)
2. Local GPU via WebGPU compute                 (broad, private)
3. Local CPU via WASM                           (universal, private, slowest)
4. Remote inference via an explicitly granted service (if permitted)
```

Each step is a declared capability: step 4 requires a `Net` grant *and* an explicit remote-inference permission because it is a declassification (Chapter 43, §43.6). The `prefer: local` parameter forbids step 4; `prefer: any` permits it if granted; `prefer: remote` inverts the chain. The runtime reports which step was used, and the application can surface it ("processed on your device") — a claim the runtime can substantiate rather than one the product asserts.

## 41.8 The device capability report

At startup the client runtime computes a **capability report**:

```text
cpu: 8 logical cores, simd128 ✓, threads ✓
gpu: webgpu ✓ (adapter: integrated), f16 ✓, max_workgroup 256
npu: webnn ✗ (not exposed), platform ML ✓ (Core ML, 12ms median for 40MB model)
storage: durable ✓, quota 1.2GB, persisted ✓
sensors: camera ✓, microphone ✓, spatial ✗
network: online, 4g, rtt 40ms
```

The report drives: backend selection, feature availability (`std/spatial` disables XR entry points), and **fallback decisions made visible to the user**. A product that degrades should say so; a language that provides the report makes saying so one line.

---

# Chapter 42. Differentiable programming

## 42.1 The construct

```bs
@diff
fn placement_energy(position: vec3<m>, obstacle: vec3<m>) -> f32:
    let snap = sin(position.x / 1m * pi)^2
             + sin(position.z / 1m * pi)^2
    let distance = norm_sq(position - obstacle) + 0.01m^2
    let repel = 1m^2 / distance
    snap + repel

on frame(dt: s) when is_relaxing:
    let gain: m^2/s^2 = 2.5m^2/s^2
    let acceleration = -grad(placement_energy)(position, obstacle_position) * gain
    velocity += acceleration * dt
    position += velocity * dt
```

`@diff` marks a pure function as differentiable; the compiler derives `grad` (and `jacobian`, `hessian` where supported). The call `grad(placement_energy)(args)` produces a function from inputs to gradients.

## 42.2 How it works, and the two modes

Automatic differentiation in two modes:

- **Forward mode** propagates dual numbers: each value carries a tangent. Cost is proportional to the number of *inputs*; ideal for functions with few inputs and many outputs.
- **Reverse mode** records a tape of the computation and propagates adjoints backward. Cost is proportional to the number of *outputs*; ideal for scalar loss functions with many inputs — which is the common case for optimization.

The compiler chooses the mode from the function's arity and the use site (`grad` of a scalar-valued function with many `vec`/array inputs → reverse mode). ***Elaboration.*** For array-valued inputs, the implementation must decide between a tape per element (simple, memory-heavy) and a vectorized tape (complex, efficient); the recommended default is a vectorized reverse-mode tape with checkpointing for long computations, since memory is the binding constraint in the browser.

## 42.3 Units and differentiation

This is where BetterScript's design pays off in a way that no framework offers: **gradients have units**.

If `f: vec3<m> -> f32` (dimensionless energy), then `grad(f)` is `vec3<m^-1>`, because a gradient is a derivative with respect to a length. The chain rule preserves dimensions:

```bs
let acceleration: vec3<m/s^2> = -grad(placement_energy)(position, obstacle) * gain
# grad has units m^-1 · (f32) ; gain has units m^2/s^2 → m/s^2  ✓
```

The example in the specification types the gain as `m^2/s^2` precisely so that the product has the right dimension, and the compiler checks it. A dimension mismatch in a gradient — using a gain of `m/s^2`, say — is a compile error, which in numerical work eliminates a class of "it oscillates and then explodes" bugs that are otherwise found by staring at graphs.

## 42.4 Restrictions

Differentiation is available **only for operations with defined derivative rules**:

| Operation | Differentiable | Note |
| :--- | :--- | :--- |
| `+`, `-`, `*`, `/`, `^` | yes | |
| `sin`, `cos`, `tan`, `exp`, `log`, `sqrt` | yes | domain restrictions reported |
| `abs`, `min`, `max`, `clamp` | yes, with subgradient at the kink | the chosen subgradient is documented |
| `floor`, `round`, `sign` | **zero gradient** | discontinuous; see below |
| comparisons, branching on values | **conditional**: derivative flows through the taken branch | `if x > 0 then x else 0` is differentiable a.e. |
| integer arithmetic | no | discrete |
| `match` on an enum carrying data | per-branch | discontinuous at the branch switch |
| hashing, string ops, capability calls | no | rejected |

**Discontinuous operations require explicit treatment**, and the language's version of "explicit" is that the function is *rejected* for `grad` unless the developer wraps the discontinuous part:

```bs
@diff(smooth: false)
fn snapping(p: vec3<m>) -> f32:
    (p.x / 1m).round() * 1m        # zero gradient: rejected under @diff
```

`@diff(smooth: false)` declares "I know this is not smooth; give me the gradient where it exists", and the toolchain emits a warning at every `grad` call site plus a runtime diagnostic when a gradient is taken exactly at a discontinuity. This is honest: a silent zero gradient where a discrete choice was made is one of the deepest bugs in differentiable pipelines, and pretending smoothness is worse than declaring its absence.

## 42.5 Use cases

| Use | Shape |
| :--- | :--- |
| Layout relaxation (the snake/repel example) | potential energy + gradient descent |
| Inverse kinematics | residual minimization over joint angles |
| Camera fitting | optimize pose to match a projection |
| Curve/surface fitting | least squares |
| Force-directed graphs | spring energies |
| Parameter tuning | optimize model or design parameters |
| Physics-timestep stability | implicit integration needs a Jacobian |

The specification's framing — *"This supports optimization, inverse kinematics, physical layout, force-directed graphs, and smooth interaction"* — is exactly the practical set, and the interesting thing about all of them is that they are *continuous interaction* problems rather than offline training. That matters for design: the derivatives must be cheap enough to compute at 60 Hz, which pushes toward forward mode for small parameter counts and toward analytic simplifications for the rest. The language helps by allowing `@diff` on the same function used for evaluation, so the analytic and the differentiated paths cannot drift.

## 42.6 Determinism and cost

- **Determinism**: AD is deterministic given deterministic arithmetic and a fixed evaluation order; reverse-mode with parallel accumulation is not (floating-point addition is not associative). The runtime's default is sequential accumulation for reproducibility, with a declared `parallel_eval` option for speed.
- **Cost**: reverse mode costs roughly 2–5× the primal evaluation plus memory for the tape. The toolchain reports each `@diff` function's estimated tape size, and the developer sets a bound (`@diff(max_tape: 8mb)`), because a tape that exceeds memory in a browser tab is a crash, not a slowdown.

---

# Chapter 43. Neural inference and structured AI

## 43.1 AI as a typed capability

The specification's position is the strongest available statement of a design philosophy: *"AI is represented as a typed capability, not as an unstructured string utility."*

What that means concretely:

- **Inference is an effect.** It requires `Npu` (or `Net` for remote), appears in `uses` rows, can be denied by a handler, and can be mocked in tests.
- **Inference has a declared placement and budget.** `@npu(prefer: local, max_latency: 40ms)`.
- **Inference returns a typed structure, not a string.** The return type constrains decoding (see §43.2).
- **Inference's output is untrusted input.** It is `Result<T, InferenceError>` and every downstream use is subject to the same validation, authorization, and confirmation as a form submission.

```bs
enum SpatialIntent:
    Create(shape: Shape, name: NonEmpty, position: vec3<m>, scale: Scale)
    Move(target: uid<Block>, offset: vec3<m>)
    Delete(target: uid<Block>)
    NoAction

@npu(prefer: local, max_latency: 40ms)
fn understand_command(request: str, context: [Block])
    -> Result<SpatialIntent, InferenceError> uses { Npu }
```

## 43.2 Constrained decoding

The compiler uses the return type to generate a **grammar-constrained decoder**. The mechanism:

1. The return type's structural description (Chapter 37) is compiled into a grammar: allowed variants, allowed fields, each field's type constraints.
2. The grammar is applied during generation (constrained decoding), so malformed structures are not merely rejected after the fact — they cannot be produced.
3. Refinements in the type are enforced in the grammar where expressible (`NonEmpty` → at least one character; `Scale` → a numeric range), and validated after decode otherwise.
4. The result is decoded into the typed value and validated at the boundary (Chapter 14).

What this buys: the class of failure where an LLM returns `{"action": "create", "shape": "cube", "size": "large"}` when the schema wanted `scale: 1.5` is eliminated at the generation step, not caught by a `try/catch` that logs and gives up. In practice this is the difference between a feature that works 95% of the time and one that works 99.9% of the time on *structural* issues.

What it does not buy — and this is the crucial sentence from the specification:

> *"It does not guarantee that the model understood the user's intent correctly. The result remains untrusted input: consequential actions require validation, authorization, and, where appropriate, user confirmation."*

A well-typed `Delete(target: uid<Block>)` is a well-typed instruction to delete a block. Whether the user meant to delete that block is not a type question. The language's contribution is that the *consequential* part is forced through an authorization and confirmation path:

```bs
fn apply_intent(intent: StudioIntent) uses { Identity }:
    match intent:
        case StudioIntent.Delete(target):
            if intent.is_consequential and not confirmed(target):
                require_confirmation(DeleteRequest(target))
            else:
                blocks.remove(target)
```

***Elaboration.*** The recommended pattern, and one the toolchain can check for, is an `@consequential` marker on intents whose effect is destructive or expensive; a handler that applies a `@consequential` intent without a confirmation step or an explicit `@autonomous` grant is a warning. Without such a rule, "the AI deleted my project" incidents are a matter of time.

## 43.3 Local versus remote inference

| | Local | Remote |
| :--- | :--- | :--- |
| Privacy | content stays on device | content leaves; requires a grant |
| Latency | no network; can be high for large models | network RTT + queue |
| Cost | device compute and battery | per-token or per-call cost |
| Capability | model quality limited by device | larger models |
| Determinism | more (same device, same weights) | less (batching, sampling, version drift) |
| Availability | offline-capable | requires network |

The specification requires local preference to be expressible, and the runtime reports which was used. A product can therefore make a substantiable claim ("runs on your device") and can offer a privacy-respecting default while allowing an opt-in to a larger remote model.

For remote inference, the request is a **declassification** (Chapter 17): the prompt's label must be permitted by the grant, and the grant is declared:

```bs
handle CommandBar():
    with Npu.grant(remote: provider_did, max_classification: Internal, retention: none)
```

`retention: none` is a declared requirement the product can verify only contractually — which is precisely why it is declared rather than assumed. The audit record says "we asked for no retention", and the provider's terms are the actual control.

## 43.4 Prompts, context, and the information-flow rules

Applying Chapter 17's rules to AI:

- **The prompt's label is the join of its parts.** A prompt containing a `Secret<Design>` is `Secret`.
- **A model's output inherits the prompt's label.** If the prompt was `Internal`, the output is at most `Internal` — even though the output is text that *looks* public. This is not paranoia: models can memorize and reproduce training data, and can reproduce prompt content in completions.
- **Context windows are sinks.** Adding a block's contents to `context: [Block]` for a local model is fine; for a remote model it is a declassification of every block in the array. The type system tracks this because `context` is an argument of a `Secret`-labelled parameter where the policy says so.
- **Logs and traces of prompts are sinks.** The `Debug` rejection for `Secret` (Chapter 13) applies; a prompt trace is redacted by the runtime unless the grant permits.
- **Embeddings are data.** An embedding is not anonymized; it can be inverted to a meaningful degree and can be used for membership inference. The specification's taxonomy does not special-case embeddings, and the correct reading is that an embedding inherits the label of its input.

## 43.5 Streaming and structured output

- **Streaming output** is `Stream<Token>` for display, and the *structured* result is produced by the constrained decoder at the end. Streaming a partially-decoded structure is permitted with a `Partial` marker so that the type system never sees a half-built value as complete.
- **Cancellation** is mandatory: a user typing over a request must be able to cancel it, and `start`/`cancel` are the mechanism (Chapter 26). An inference task that cannot be cancelled holds an accelerator, and accelerators are scarce.
- **Back-pressure** applies: a token stream to a UI with a bounded buffer, `batch(within: 16ms)` for rendering.
- **Timeouts** are declared: `max_latency: 40ms` is a hint to the runtime's selection, and `timeout` at the call site is the hard bound.

## 43.6 Testing inference

Inference is untestable unless it is a capability, which is why the effect system matters here too:

```bs
handle CommandBar():
    with Npu.stub(SpatialIntent.Move(target: some_id, offset: [1m, 0m, 0m]))
```

- **Stub handlers** make UI tests deterministic.
- **Recorded inference** (Chapter 27) makes a real interaction replayable.
- **Structural tests** can assert the *decoder* rather than the model: given a type, sample the grammar and check that every sample decodes and validates. This tests the thing the language actually guarantees.
- **Evaluation suites** for intent accuracy are a product concern, not a language one, and the specification is right not to pretend otherwise — but the toolchain can generate a harness that runs a labelled set through the real function and reports accuracy, latency, and fallback rate.

## 43.7 What the specification refuses to claim

Restated so no reader can miss it:

- No claim that the model is correct, aligned, or safe.
- No claim that constrained decoding produces *sensible* output, only well-typed output.
- No claim that a local model preserves privacy against a compromised device.
- No claim that a remote provider's retention terms are honoured.
- No claim that prompt injection is prevented; it is *contained* by capability scoping (the model cannot call `Storage` because it is not a program) and by treating all output as untrusted input.

That last point is worth making explicitly, because it is BetterScript's structural advantage over agent frameworks: **an inference result in BetterScript is data, not code with tools.** The model produces a `SpatialIntent`; the program decides what to do with it under its own declared authority. There is no ambient tool-use surface for an injected prompt to reach, because there is no ambient authority anywhere in the language (Chapter 19). Containment by construction beats filtering by pattern.


---

# Part IX — Toolchain, runtime, and production

---

# Chapter 44. The compiler

## 44.1 The pipeline

```text
source (.bs, .bst)
   │
   ├─ 1  lex + layout parse      → concrete syntax tree (CST)
   ├─ 2  desugar + normalize     → canonical AST (inline→block, ? → match, if-let → match, view sugar)
   ├─ 3  module graph + names    → resolved AST, interface hashes
   ├─ 4  type inference (HM + bidirectional)
   ├─ 5  unit inference          → dimension vectors
   ├─ 6  refinement elaboration  → proof obligations + generated validators
   ├─ 7  ownership / borrow check (NLL, polonius-style) + linearity
   ├─ 8  effect inference + capability checking + info-flow labelling
   ├─ 9  reactivity analysis     → graph nodes, dependency edges, cycle detection
   ├─ 10 relation stratification → rule graph, maintenance plan
   ├─ 11 protocol check          → session well-formedness + projection
   ├─ 12 lowering to IR          → typed, effect-annotated, placement-annotated
   ├─ 13 autodiff / @zk / @gpu lowering
   ├─ 14 optimization            → inlining, DCE, monomorphization, code splitting
   ├─ 15 partition                → client / server / worker / edge
   ├─ 16 codegen                  → JS/WASM/WGSL/SQL/HTML/artifacts
   └─ 17 manifest + fingerprints  → signed by the production system (ch. 46)
```

The specification calls these "logical responsibilities, not a fixed public pass count", and this book preserves that framing: an implementation may fuse passes, iterate, or reorder them, provided observable semantics are preserved. What is *not* negotiable:

- **Order dependencies.** Units must be inferred before refinement checks that mention units; refinements before borrow checking that relies on a refined type's size; effects before partitioning; protocols before codegen.
- **Diagnostic fidelity.** Every check must report source spans that survive desugaring (Chapter 10, §10.5).
- **Determinism.** The same source, same flags, same dependency versions must produce byte-identical artifacts (Chapter 46, §46.5). This rules out hash-map iteration in any pass that affects output.

![Figure 44.1 — The compiler pipeline as the specification's four logical phases, inside the production system.](diagrams/pipeline.svg)

**Figure 44.1 — The compiler pipeline as the specification's four logical phases, inside the production system.**

## 44.2 Interchange: what each stage produces

An IR designed for these analyses is not a simple AST. The recommended shape:

- **Typed core IR**: a tree of expressions where every node carries its type, its inferred unit, its refinements, and (for calls) its effect row.
- **CFG with borrow regions**: basic blocks with explicit, ordered regions, so that borrow checking can be formulated as a dataflow problem with a well-defined lattice (the NLL/polonius formulation).
- **Graph IR** for the reactive layer: nodes with typed ports, dependency edges, and transaction boundaries — this is what makes cycle detection a graph property rather than a heuristic.
- **Rule IR** for relations: a stratified Datalog program with a delta-propagation plan.
- **Session IR**: a global protocol plus projections, which is what protocol checking operates on.
- **Placement annotations**: every definition tagged with the lattice of targets it may occupy.

The reason to enumerate these: a compiler of this ambition will spend most of its engineering effort on the *IR design*, not on any single analysis. Passing an AST through seventeen ad-hoc visitors produces a codebase that cannot be extended, which is exactly the failure that has stopped several language projects that started with better ideas than BetterScript's.

## 44.3 Type inference: the practical shape

- **Inference variables with union-find** for HM unification, bounded depth.
- **Bidirectional checking** for anything with an expected type (Chapter 10, §10.2).
- **Constraint solving deferred** to the end of a function body, so that later information (a `return` type, a later use) can improve messages.
- **Type error recovery**: on failure, the compiler assigns an error type `⊥` that unifies with everything and produces *no further errors* in the same expression, so that one mistake yields one message. This is the single most important compiler-engineering decision for usability, and it is invisible when done right.
- **Interface elision**: inferred bounds and effects are computed at interface boundaries and published (Chapter 28, §28.5).

## 44.4 Borrow checking in practice

Non-lexical lifetimes are computed over the borrow-region CFG:

1. For each borrow, compute the set of program points at which the borrow may be used later ("loan liveness").
2. For each program point, check that no two conflicting loans are simultaneously live.
3. On conflict, find the *shortest* path from the first loan's origin to the conflicting use, and report that path — not both locations in isolation.

***Elaboration.*** The two most valuable borrow-checker improvements, both verified by Rust's evolution: **suggest where to add a `clone` or restructure into a transaction** (a diagnostic with a suggested patch), and **explain the conflict in terms of the reactive graph** rather than in terms of pointers ("this lens overlaps that lens because both index the same table without a key constraint"). The second is specific to BetterScript and is what makes a borrow checker tolerable for UI code, which is written by people who did not sign up for lifetime reasoning.

## 44.5 Optimization priorities

Given the target (browser and server), the optimizations that matter most, in order of value:

1. **Dead code elimination across artifacts** — directly reduces bytes to the client (Chapter 6).
2. **Per-node granularity in the reactive layer** — decides whether a 5,000-object editor runs at 60 fps (Chapter 24).
3. **Monomorphization of hot generics + dictionary passing for cold ones** — code size vs. speed.
4. **SIMD vectorization of numeric loops** for `@wasm(simd: true)` bodies.
5. **Validator generation with minimal code** — a validator per refined type, shared where possible; a naive implementation generates megabytes of duplicate code for a large domain model.
6. **Constant folding over units and literals** — free, since units are erased.
7. **Shader fusion** for chains of SDF/2D operations, where the backend supports it.

What is deliberately *not* a priority early: aggressive cross-module inlining, whole-program devirtualization, and profile-guided optimization. They matter at scale and are not worth the complexity until the language has users; a compiler that ships an excellent diagnostic story and a mediocre optimizer will beat the reverse every time.

## 44.6 Incremental compilation

- **Module granularity** with interface hashing (Chapter 6, §6.3).
- **Query-based engine**: every analysis is a query keyed by (input, dependency hashes); results are memoized. This is the red-green/ salsa architecture, and it is what makes an IDE feel instant.
- **Solver obligation caching** keyed by the obligation's canonical form (Chapter 14).
- **Artifact caching** for codegen keyed by IR hash.
- **Correctness requirement**: an incremental build must produce byte-identical output to a clean build. This is testable and must be tested in CI, because an incremental-build divergence is the worst kind of bug: invisible locally, catastrophic in production.

## 44.7 Compiler performance targets

***Elaboration.*** Reasonable targets for a mature implementation on a mid-range laptop:

| Metric | Target |
| :--- | :--- |
| Parse + desugar | > 100k lines/s |
| Type check (clean) | > 30k lines/s |
| Type check (incremental, one file) | &lt; 100 ms |
| Full production build (100k lines, 4 targets) | &lt; 3 min |
| IDA (interactive) response | &lt; 50 ms for hover/completion |

These numbers come from what developers tolerate in practice, not from theory: past ~100 ms, an IDE stops feeling interactive; past ~3 minutes, a production build stops being run per-commit.

---

# Chapter 45. Runtime architecture and artifact formats

## 45.1 Two runtimes, one semantics

The client runtime and the server runtime share language semantics and differ in responsibilities (specification §13.2). The client runtime is a *small verifier and executor*; the server runtime is a *capability-enforcing service host*.

| Concern | Client runtime | Server runtime |
| :--- | :--- | :--- |
| Reactive graph | yes | yes (for server-rendered and service-local state) |
| DOM/platform integration | yes | no |
| Offline queue | yes | n/a |
| Artifact verification | yes (manifest, signatures) | yes (its own artifact) |
| Durable storage | scoped, evictable | full database |
| Jobs | no (`job` is server-side) | yes |
| Consensus/arbiter | no | yes (`strong` stores) |
| Audit | no (writes go to server) | yes |
| Model inference | optional (`Npu`) | optional |

A critical design point: **the client runtime is the trust boundary for the artifact, not for the data.** It verifies what it runs; it never vouches for what it sends. Everything the server receives is validated as attacker-controlled (Chapter 22).

## 45.2 What a client runtime must do

1. Fetch and parse the manifest.
2. Verify the signature chain against pinned trust anchors, and verify every content hash.
3. Check platform/capability compatibility against the device report (Chapter 41, §41.8).
4. Check contract compatibility against local durable data (Chapter 37).
5. Stage the artifact and activate atomically; keep the previous artifact for rollback.
6. Provide the base services: reactive scheduler, DOM/render integration, capability implementations, storage, workers, media, spatial, and the module loader.
7. Refuse to load a module whose hash is not in the manifest, even if it is fetched from a trusted origin. (Manifest-anchored loading defeats CDN substitution.)

## 45.3 Small, modular, lazy

The specification's requirement — *"a simple product should not download spatial physics, neural inference, or distributed consensus code that it does not use"* — becomes concrete:

| Module | Byte budget (target, compressed) |
| :--- | :--- |
| Core runtime (scheduler, graph, capabilities, DOM adapter) | 25–40 KB |
| Manifest/verification | 3 KB |
| Router + forms | 8 KB |
| 2D graphics (SVG/Canvas) | 15 KB |
| 3D/SDF renderer | 120 KB |
| Physics | 60 KB |
| CRDT/sync | 45 KB |
| Inference client + decoder | 30 KB |
| Total floor for a "hello world" product | **&lt; 45 KB** |

The floor is the number that matters: it is what a marketing site pays. A product that needs the full set pays ~330 KB, which is comparable to a modest framework today — and unlike a framework, the product does not pay for features the compiler proved unreachable.

## 45.4 Server runtime

- **Service host**: typed dispatch from the generated contract to the service implementation, with authorization resolved from the caller's capability token before the handler runs.
- **Transaction layer**: durable stores with the arbiter role for `strong` rooms (Chapter 36, §36.4).
- **Job runner**: durable jobs with at-least-once execution, idempotency keys, and declared retry policies (Chapter 26).
- **Capability provider**: `Storage` backed by the database, `Net` with egress policy, `Identity` with the key service, `Audit` with the append-only log, `Deploy` restricted to the production system (Chapter 46).
- **Observability**: structured logs with label-aware redaction, traces spanning client→server→dependency, metrics per service operation and per store, and the audit log as a distinct, immutable stream.

## 45.5 Diagnostic symbols and source maps

Two kinds of debugging artifact, with different audiences:

| Artifact | Contains source? | Distribution |
| :--- | :--- | :--- |
| **Source map** | yes (mapping to full source) | development only; never in a public artifact by default |
| **Symbol manifest** | type names, structural fingerprints, node ids | may ship; enables better error reports and store compatibility diagnosis without revealing source |

This split matters for a frequently misunderstood claim: *"production builds do not ship raw `.bs` source"* does not mean stack traces are useless. A crash report with a symbol manifest gives a precise function and node identity, with redacted values, and no source disclosure. The specification says source maps are "separate, access-controlled development artifacts", which is the right policy and needs the symbol manifest to make error reporting good.

## 45.6 The verification path, in detail

Client-side artifact verification is the security keystone, so it is spelled out:

```text
1. manifest = fetch(product_manifest_url)
2. verify manifest.signature with the pinned release key (per product, rotated)
   → refuse if the key is unknown, expired, or not in the product's trust set
3. verify manifest.content_hashes for every referenced blob
4. verify manifest.sequence > last_activated_sequence   (anti-rollback)
5. verify manifest.platform matches device.platform and manifest.requires ⊆ device.capabilities
6. verify manifest.contracts ∩ local_store.fingerprints is compatible (ch. 37)
7. fetch blobs (in parallel, with integrity checks per blob)
8. verify each blob hash against the manifest
9. stage; verify the staged tree hash equals manifest.tree_hash
10. activate atomically; write last_activated_sequence
```

Failure at any step: continue running the previous artifact, report the failure to the distribution service, and (for steps 6–7) offer the user an explicit recovery path. Failure must never be silent, and never a partial activation.

![Figure 45.1 — The ten-step activation path and its fail-closed fallback.](diagrams/verify.svg)

**Figure 45.1 — The ten-step activation path and its fail-closed fallback.**

Anti-rollback (step 4) deserves a note: without it, an attacker who controls the distribution channel can serve an older, signed-but-vulnerable artifact. With it, the client has a monotonic floor. The cost is that a legitimate rollback (Chapter 46) must be signed as a *new* release with a higher sequence, which is the correct semantics anyway.

## 45.7 Interop boundaries inside the runtime

The runtime has three internal boundaries that must be treated as untrusted:

- **WASM modules** compiled from other languages (via the interop path of Chapter 51): they get memory views, so their output is validated on return.
- **Third-party component artifacts**: loaded with a capability handler, and their DOM access restricted to their own subtree.
- **The JS interop bridge**: a function that crosses into arbitrary JS must be marked `@trusted_js` with a justification, and its return value is validated as a boundary (Chapter 14).

Each boundary is a place where the language's guarantees stop, and the toolchain reports the *count* of such crossings per product — a number that should be small, and whose growth is a review trigger.

---

# Chapter 46. Production, delivery, and supply-chain integrity

## 46.1 The production system as a policy enforcement point

Chapter 4 described the roles. This chapter specifies the controls. The production system's absolute requirements:

1. **Key separation.** Signing keys live in a signing service (HSM or KMS-backed) accessible only to the release step, never to the build workers, never in environment variables of a build container.
2. **Isolated, reproducible builds.** Each build runs in a hermetic environment: pinned toolchain, pinned dependencies by content hash, no network egress except the registry's read path, and a recorded environment digest. Two builds from the same inputs must yield identical artifacts.
3. **Dependency provenance.** Every dependency is resolved to a content hash, its own provenance is recorded, and its licence and vulnerability status are checked. Direct *and* transitive.
4. **Taint analysis for confidentiality.** Beyond reachability pruning (Chapter 41), the production system runs a taint pass that fails the build if any server-only capability's data or any `Secret` value is reachable from a client artifact's output path. This is the second, independent check that a secret cannot ship.
5. **Policy gates.** Tests, type checks, capability/boundary review artefacts (Chapter 22, §22.8), a diff of the authority map against the previous release, and a diff of the permission set — the last of which must be reviewed if it grows.
6. **Provenance attestation.** A signed statement describing what was built, from what sources, by which builder, with which dependencies (an in-toto-style predicate), published alongside the artifact and retained.
7. **Immutable publication.** Artifacts are content-addressed and never mutated; a new build is a new artifact.
8. **Staged rollout with rollback.** Percentage-based activation with automatic error-budget checks, and rollback implemented as a new signed release with a higher sequence (Chapter 45, §45.6).

## 46.2 The permission set as a user-facing contract

The manifest's permission list is a control only if it is comprehensible. Rules:

- **Derived, not declared.** Permissions are computed from the product's capability use, not written by hand. A hand-written permission list drifts from behaviour (Chapter 1's problem).
- **Stated in user terms.** `Camera`, `Microphone`, `Location`-equivalents, `Storage (50 MB)`, `Network to api.example.com`, `On-device inference`, `Remote inference to <provider>`. Not internal capability names.
- **Bounded.** The number of permissions is a design metric. A product requesting nine of the fifteen capabilities should be examined; a product requesting permissions irrelevant to its visible behaviour is a finding.
- **Growing permissions is a review event**, not a merge.

## 46.3 Reproducibility, practically

Reproducible builds fail in practice for a small set of reasons. The mitigations:

| Source of non-reproducibility | Mitigation |
| :--- | :--- |
| Timestamps in artifacts | build metadata separated from content; a content hash excludes metadata |
| Hash-map iteration order | no iteration order may affect output (Chapter 44, §44.1) |
| Path names | normalized paths in debug info; content addressed by relative path |
| Compiler version drift | pinned toolchain digest recorded in provenance |
| Dependency resolution drift | lockfile by content hash, verified at resolve time |
| Parallel codegen ordering | deterministic scheduling or post-hoc canonical ordering |
| Floating-point differences | no host-dependent FP in the compiler's constant folding |

The payoff is not only trust: a reproducible build makes a *rebuild-and-compare* verification possible, which is what allows an independent party to check that a published artifact corresponds to published source. That is the strongest available integrity claim, and it is worth the discipline.

## 46.4 Signing, keys, and trust anchors

- **Release key per product**, rotated on a schedule and on any suspicion.
- **Trust anchors pinned in the client runtime**, updated only via a signed rotation that itself requires the old key or a recovery path. (A rotation scheme that trusts an unsigned update is a single point of failure; a scheme that requires only the old key fails when the old key is lost. The honest design has both: a threshold of old key + offline recovery key for rotation.)
- **Multi-party approval** for production releases: a release requires N-of-M approvals from named principals, recorded in the provenance predicate. This is the control that makes a compromised build environment insufficient to ship code.
- **Transparency**: an append-only public log of releases and their hashes, so that a user (or a researcher) can detect a release they were not told about.

## 46.5 Post-release: staged rollout, rollback, incident response

| Phase | Mechanism |
| :--- | :--- |
| Canary | 1% of clients, error-budget gate on crash rate, latency, and failed operations |
| Staged | 10% → 50% → 100%, with automatic halt on regression |
| Rollback | a new signed release with the previous artifact's content and a higher sequence |
| Kill switch | a signed policy bit that disables a feature server-side without a client update — the only mechanism fast enough for a security incident |
| Revocation | capability revocation (Chapter 20, §20.3) and, for catastrophic cases, manifest revocation with a mandatory-update policy |

The kill switch deserves emphasis: **a product that can only be fixed by shipping a new artifact has a minimum incident response time measured in hours.** A server-side feature gate reduces that to seconds for the affected functionality. The language supports this because a service can refuse an operation with a typed error, and the client handles it — the same mechanism as any other refusal.

## 46.6 Supply chain attacks, specifically

The threat (Chapter 22) deserves a concrete mapping, because "supply chain" is used loosely:

| Attack | Control |
| :--- | :--- |
| Typosquatted dependency | registry name verification, `std/` reserved, lockfile review, dependency allowlist for sensitive products |
| Compromised dependency version | content-hash pinning; a new version is a reviewed change; provenance checked |
| Malicious postinstall/script execution | BetterScript has no install-time code execution in dependencies (no arbitrary build scripts in the language's own package model) |
| Build environment compromise | isolated builds + N-of-M release approval + key separation |
| Artifact substitution in transit | signed manifests + content hashes + manifest-anchored loading |
| Rollback to vulnerable version | anti-rollback sequence floor |
| Malicious insider at the vendor | transparency log + reproducibility + independent rebuild |
| Compromised model weights (Ch. 43) | weights are artifacts with hashes in the manifest, and their provenance is recorded like code |

## 46.7 Deployment policies

```bs
export product SpatialStudioProduct:
    client:
        entry: SpatialStudio
        platforms: [browser, desktop]
        offline: cached
    server:
        services: [SpatialStudioService]
        placement: managed
    delivery:
        integrity: signed
        loading: on_demand
        updates: atomic
```

The delivery fields and their meanings:

| Field | Values | Meaning |
| :--- | :--- | :--- |
| `integrity` | `signed` (required in production), `none` (development only) | verification obligation |
| `loading` | `eager`, `on_demand`, `streamed` | module loading strategy |
| `updates` | `atomic`, `manual` | whether updates activate automatically |
| `rollout` | `canary(pct)`, `staged(steps)`, `all` | release policy (***Elaboration***; not in the specification's example, but implied by "staged rollout") |
| `offline` | `none`, `cached`, `full` | offline capability |

The compiler checks these against the artifact's capabilities: `offline: full` with a `strong` store is a contradiction (Chapter 36, §36.4) and is rejected.

---

# Chapter 47. Diagnostics, tooling, and developer experience

## 47.1 What a diagnostic must contain

The specification requires that errors identify the location, explain the violated rule, and show a practical correction. The house style, which this book treats as normative for a conforming toolchain:

```text
error T-214: unit mismatch in `+`
  ┌─ studio/Placement.bs:41:19
  │
41│     let offset = position + elapsed
  │                  ────┬───   ───┬───
  │                      │         ╰── this has type `s` (time)
  │                      ╰── this has type `vec3<m>` (length)
  │
  = rule: `+` requires both operands to have the same dimension
  = note: `position` is a length; `elapsed` is a duration
  help: multiply by a speed to get a length, e.g. `elapsed * speed`
  see: manual §12.3 "What is checked"
```

Five obligations:

1. **Precise spans**, with labels that name *what each span is*, not just where it is.
2. **The rule**, stated in one line, so a reader learns the language from its errors.
3. **The relevant context** the developer is not looking at (units, labels, effects, bounds).
4. **A correction**, ideally as an applicable patch in the IDE.
5. **A stable identifier** (`T-214`) so that documentation can link to it, tests can assert on it, and support can ask for it.

The diagnostic identifiers are catalogued in Appendix F, and every one has a documentation entry. This is not bureaucracy: it is what makes an error message searchable, which is how developers actually solve problems.

## 47.2 Diagnostic classes

| Class | Meaning | Severity |
| :--- | :--- | :--- |
| `P-###` | parse/layout | error |
| `N-###` | name resolution | error |
| `T-###` | types, units, refinements | error |
| `O-###` | ownership, borrowing, linearity | error |
| `E-###` | effects, capabilities | error |
| `F-###` | information flow | error |
| `R-###` | reactivity, lifecycle | error/warning |
| `S-###` | sessions, protocols | error |
| `V-###` | view, accessibility | error/warning |
| `L-###` | lens, cost class | warning |
| `A-###` | accessibility (view) | error/warning |
| `X-###` | product, placement, manifest | error |
| `K-###` | performance budget, size | warning |

The last two are unusual in a compiler and matter for this language: placement contradictions (`X-###`) and size budgets (`K-###`) are first-class diagnostics because the product model makes them correctness questions rather than operational trivia.

## 47.3 Language server capabilities

| Capability | Implementation note |
| :--- | :--- |
| Hover with types, units, refinements, effects, inferred bounds | must show *everything* the compiler knows; the effect row is not optional |
| Go to definition / find references | across modules; references through lenses and views are included |
| Completion with type-directed filtering | and unit-aware literal completion (`1.5` in a `Scale` position offers valid values) |
| Inlay hints | inferred effect rows, validator sites (where a proof became a check), maintenance class of derivations, cost class of lenses |
| Code actions | applicable fixes from diagnostics; extract `view`; extract `component`; introduce refinement; wrap in transaction |
| Rename | semantic, including in views, styles, and structural fingerprints (with a compatibility warning) |
| Signature help | including `uses` rows and unit-annotated parameters |
| Semantic highlighting | distinguishes types, units, tokens, refs |
| Document outline | by facet: logic, view, style |
| Diagnostics | incremental, on type; all classes |
| Debug info | breakpoints in `.bs`, variable inspection with labels redacted, time-travel through commits (Chapter 27, §27.5) |

## 47.4 The formatter, the linter, and the fixer

- **Formatter**: canonical, idempotent, no configuration. Configuration is what makes formatting contentious; a single canonical form ends the argument.
- **Linter**: rules beyond the type system, each with a documented rationale and a stable id. Examples: an unused `let mut`, a `Secret` interpolated in a template (caught by the type system, linted for a nicer message), a `Net` call without a timeout, an unbounded memo, a `derived` whose maintenance class is `full` inside a render path, a mixin overriding a base `when` rule, a `key=` missing on a stateful loop (already an error) or present on a non-view loop (an error).
- **Fixer**: applies safe fixes in bulk (formatting, import ordering, deprecated API migration). A fix is *safe* only if it cannot change semantics; anything else is offered per-site.

## 47.5 Testing and documentation tooling

- `bs test`: unit, component, integration, property, and convergence tests (Chapter 49).
- `bs doc`: generates reference docs from the module interfaces, including units, refinements, effect rows, capability requirements, and cost classes. Documentation generated from the interface cannot drift from it.
- `bs audit`: generates the authority map, sink inventory, and boundary list of Chapter 22, §22.8.
- `bs inspect`: dumps the manifest, contract fingerprints, module sizes, partition decisions, and the reason for each definition's placement.
- `bs replay`: replays a recorded session (Chapter 27).
- `bs bench`: microbenchmarks with statistical comparison against a baseline, and the frame-budget report of Chapter 50.

## 47.6 Developer experience as a language feature

The specification's invariant 1 is about readability, but developer experience is broader, and two of its aspects are language-design decisions rather than tooling:

- **Fast feedback.** The local compiler must type-check a change in well under a second and render a preview in under 100 ms. A language whose iteration loop is slow will be abandoned regardless of its guarantees, which is why Chapter 44's incremental requirements are part of the design and not an optimization phase.
- **No configuration.** Formatting, lint sets, type checking strictness, and module resolution are not configurable knobs. Each knob is a way for two projects to be subtly incompatible, and a language whose semantics depend on a config file does not have semantics. (Environment *policy* — security profiles, unit registries, feature flags — is configuration, and that is different from language semantics.)

## 47.7 Onboarding path

A recommended reading order for a new team, which doubles as a test of whether the documentation is good:

1. The case study (Chapter 52) — see the whole shape.
2. Chapters 5–9 — write something.
3. Chapters 14, 19–20 — learn the two disciplines that make the language different (validation and authority).
4. Chapters 23–25 — the reactive model, which is where most habits from other frameworks are wrong.
5. Chapters 28–34 — composition, view, style.
6. Chapters 35–38 — only when the product needs distribution.
7. Chapter 22, with the team — the threat model conversation.

If a team cannot get from step 1 to step 3 in a day, the language's documentation or its diagnostics are failing, not the team. That is a testable proposition and should be measured.


---

# Part X — Practice

---

# Chapter 48. The standard library

## 48.1 Design rules

The standard library is specified in outline by the specification (eleven modules in the web edition, thirteen in the product edition). Its design rules, which matter more than its contents:

1. **Typed capabilities, not ambient globals.** Every module that touches the world does so through a capability (Chapter 19). `std/net` cannot be used without a `Net` handler; its API is not `fetch(url)`.
2. **No hidden effects.** A function's `uses` row is complete. If it allocates, the documentation says so; if it can fail, it returns `Result`.
3. **Units everywhere they apply.** `std/math`, `std/time`, `std/spatial` use the unit system, and a function that takes a bare `f32` where a length is meant is a bug in the library.
4. **No global mutable state.** No singletons, no registries, no configuration globals. Configuration is passed as values.
5. **Stable, small surface.** A small API with good defaults beats a large one. Deprecation is a multi-release process with a migration fix.
6. **Portability is declared.** Each function documents the targets where it is available and its fallback (Chapter 41).

## 48.2 Module map

| Module | Provides | Notes |
| :--- | :--- | :--- |
| `std/collections` | lists, maps, sets, tables, indexes, queues, priority queues, concurrent structures, CRDT collections | Chapter 11, 18, 36 |
| `std/math` | numeric ops, units, linear algebra, statistics, geometry, random distributions, fixed-point | units are the differentiator |
| `std/time` | clocks, instants, durations, calendars, time zones, timers, scheduling | `datetime` ≠ `duration` ≠ `s` |
| `std/net` | HTTP, WebSocket, WebRTC, streaming, typed requests, retries, offline queue | always through `Net` |
| `std/web` | navigation, URLs, routes, forms, focus, platform events, accessibility utilities | Chapter 32 |
| `std/storage` | memory, browser storage, durable local databases, files, remote persistence | scope-aware |
| `std/security` | identity, keys, profiles, capabilities, audit, secrets | Chapter 21 |
| `std/media` | images, audio, video, camera, microphone, media streams, codecs | capability-gated |
| `std/spatial` | geometry, scene graphs, rigs, interaction, WebXR, physics, SDF | Chapter 33 |
| `std/ai` | model discovery, structured inference, embeddings, token streams, providers | Chapter 43 |
| `std/test` | assertions, property tests, fixtures, capability mocks, convergence harness | Chapter 49 |
| `std/product` | manifests, build metadata, artifact integrity, client capability declarations, distribution contracts | product edition |
| `std/deploy` | services, environment configuration, health checks, rollout policies, observability | product edition |

## 48.3 Notes on the less obvious modules

**`std/time`.** The three-way distinction (`datetime`, `duration`, `s`) is the most valuable part. Also: `Clock.trusted()` for the case where a monotonic guarantee matters (elapsed time, rate limiting) versus `Clock.wall()` for display; and calendar arithmetic that is explicit about the difference between "plus 30 days" and "plus one month" — a distinction that produces legal and billing bugs when conflated.

**`std/net`.** Typed requests (`Net.get("/projects/{id}")` with the path template checked against the URL's route), streaming responses, resumable downloads, an offline queue with declared semantics (`queue(durable: true, max_age: 7d, dedupe: id)`), and a mock/record/replay capability handler (Chapter 20, §20.5).

**`std/storage`.** A unified interface over backends with *reported* guarantees (Chapter 35, §35.5). The most important API is not the getter but `storage.durability()`, which returns what is actually guaranteed, so a product can tell the user the truth.

**`std/test`.** Included in the standard library rather than bolted on, because property tests, capability mocks, and convergence tests are not "extras" in a language with refinements, capabilities, and CRDTs — they are how the guarantees are exercised (Chapter 49).

**`std/product` / `std/deploy`.** New in the product edition. `std/product` is used by generated code and by tooling (manifest construction, integrity checks); application code rarely calls it. `std/deploy` provides the typed interface to production operations — health checks, rollout, feature gates — and is available only in production-placed code (`Deploy` capability, Chapter 41, §41.3).

## 48.4 What the standard library deliberately lacks

- **A UI component library.** The view facet's vocabulary is the "component library"; a widget library is a product decision (and a design-system decision, Chapter 30).
- **A state management library.** The reactive graph is the state manager.
- **A validation library.** Refinements are the validator.
- **A routing library.** Routes are a language construct.
- **An i18n framework.** ***Open question.** The specification does not address internationalization beyond `str` being Unicode. A real product needs message catalogues with plural rules, locale-aware formatting and collation, and bidirectional layout support. This book treats it as a gap that must be filled by `std/web` in a revision, and notes that the *type-level* approach — a message catalogue as a typed record whose fields are format functions — would fit the language's style far better than string-keyed lookups. → **Closed in edition 3** (P9, Chapter 58): catalogues are typed declarations, plural categories are checked against CLDR for every declared locale, placeholders are typed, `str` loses its default ordering in favour of an explicit `Collation`, and untrusted text is bidi-isolated by the compiler.
- **An ORM.** The store is the persistence model; SQL appears only in the server backend's implementation.

---

# Chapter 49. Testing and verification strategy

## 49.1 What the language makes testable, and what it makes test-shaped

A language with refinements, capabilities, and explicit effects changes what testing is *for*. The division of labour:

| Concern | Handled by | Test role |
| :--- | :--- | :--- |
| Type errors, unit errors | compiler | — (can't happen) |
| Refinement violations at boundaries | generated validators | test that validators accept/reject the right values |
| Authority misuse | effect/capability checking | test the *handlers*, not the call sites |
| Reactive glitches | transaction semantics | test invariants over commits, not intermediate states |
| Merge divergence | CRDT semantics | test convergence with adversarial delivery |
| Business logic | — | **test this** |
| UI behaviour | accessibility checks in compiler | test interaction flows and states |
| Integration with reality | — | test the boundaries, with mocks |

The point of the table: a team that spends its effort in the right rows gets far more confidence per test than a team that writes tests for things the compiler already proves.

## 49.2 Test declarations

```bs
test "area is dimensional":
    let a = area(2m, 3m)
    expect a == 6m^2

test "refinement rejects out of range":
    expect_validation_error:
        let bad: Scale = 9m

test "insert is reactive":
    let probe = Test.probe()
    probe.watch(|| blocks.len)
    blocks.insert(Block(id: uid.new<Block>(), name: "x"))
    expect probe.was_notified(count: 1)
```

Test kinds:

| Kind | Purpose |
| :--- | :--- |
| `test` | unit/integration test, runs in a scope with declared handlers |
| `property` | property test with generated inputs (from refinements) |
| `component test` | mounts a component in a headless runtime, asserts on the semantic tree |
| `browser test` | runs in a real browser for platform integration |
| `convergence` | multi-replica CRDT test with adversarial delivery |
| `snapshot` | structural golden test (with canonical serialization) |
| `bench` | performance benchmark with statistical comparison |

## 49.3 Property tests from refinements

Refinements give property-test generators for free: a `Scale` samples `[0.2m, 3.0m]`, a `NonEmpty` samples non-empty strings, a `Coverage` samples `[0, 1]`. Boundary values (the endpoints, the empty string, zero) are sampled with higher weight by default, because boundaries are where bugs live.

```bs
property "clamping is idempotent":
    for all (x: m, lo: Scale, hi: Scale) when lo <= hi:
        expect clamp(clamp(x, lo, hi), lo, hi) == clamp(x, lo, hi)

property "encode/decode round trip":
    for all (b: Block):
        expect decode(encode(b)) == Ok(b)
```

The second property is generated automatically for every `@derive(Serialize, Deserialize)` type (Chapter 28, §28.4) and runs by default. It is the cheapest high-value test in the language: it catches a stripped field, a dropped unit, a lost refinement, and a broken canonicalization in one assertion.

## 49.4 Capability-based testing

Because capabilities are values, tests are hermetic by construction:

```bs
test "load handles a network failure":
    handle:
        with Net.mock(routes: [("/projects/1", status: 503)])
        with Clock.fixed(at: 2026-12-02T00:00:00Z)
        with Random.seeded(seed: 1)
        let res = load_project(project_1)
        expect res == Err(LoadError.Unavailable)
```

There is no `nock`, no `msw`, no monkey-patching: the handler *is* the substitution mechanism. And because handlers compose and can be honest about failure modes, tests can exercise the paths that frameworks usually cannot: offline, quota-exceeded, denial of a capability, a slow dependency, a cancelled task.

The rule that makes this complete: **a test that reaches the real world must say so.** A test with no handler gets a default handler that denies everything, so an accidental network call in a unit test fails loudly rather than silently using CI's network.

## 49.5 Testing the hard parts

| Hard part | Technique |
| :--- | :--- |
| Reactive invalidation | probe-based assertions on notification counts (over- and under-invalidation are both bugs) |
| Transactions | assert invariants after commits; assert no observer saw an intermediate state |
| CRDT convergence | three replicas, random orders, duplication, delay; assert final-state equality |
| Protocols | a driver that plays each role against the generated endpoint API, including illegal sequences (which must fail to compile — a `compile_fail` test) |
| GPU/WASM fallback | run the same input through both paths, compare with a declared tolerance |
| Determinism | replay a recorded session and assert state-hash equality |
| Refinement proofs | assert that the expected sites are *proofs* not *validators* (a proof count regression is a quality signal) |
| Performance | bench with a budget; fail the build on a declared regression threshold |

The protocol `compile_fail` technique is worth calling out: because session types make illegal sequences untypeable, the test for "the architect cannot receive before sending" is a test that asserts the *compiler* rejects it. Language-level guarantees need tests of their own guarantee, or they silently regress.

## 49.6 Verification beyond testing

- **Exhaustiveness** is a proof, not a test (Chapter 8).
- **Refinement proofs** are SMT discharges; the build reports the proof/validator ratio, which is a measure of how much of the domain model is statically established.
- **Protocol safety** is a proof over a model; the runtime still validates messages.
- **Type-preservation** is a property of the compiler, tested by a conformance suite (Chapter 53, §53.6).
- **Formal verification** of application code is *not* offered by the language. ***Open question.*** A path exists — refinements are already SMT obligations, so a `@verify` attribute that requires all obligations to be discharged (no validators permitted in the annotated scope) is a short step. It would be valuable for security-critical modules and is not in the specification. → **Closed in edition 3** (P10, §56.3): `@verify(strict)` makes an obligation that would become a validator an error, `@verify(exempt)` requires a manifest entry with a named auditor, and the artifact records `proven`, `validated` or `assumed` per exported function so a consumer can check the evidence rather than the prose.

---

# Chapter 50. Performance engineering

## 50.1 The budgets

Performance in a compiled-to-browser language is a *product* property with hard thresholds. The budgets this book recommends as a product's declared targets:

| Metric | Budget | Rationale |
| :--- | :--- | :--- |
| First contentful paint | &lt; 1.0 s on a mid-range phone, 4G | user perception threshold |
| Interaction to next paint | &lt; 200 ms (p75) | responsiveness floor |
| Frame time | &lt; 16.7 ms at 60 Hz; &lt; 8 ms for XR | platform |
| Client artifact (initial) | &lt; 50 KB compressed for a content product; &lt; 200 KB for an app | pay-per-feature |
| Memory | &lt; 150 MB on mobile for a spatial app | device limit |
| Cold start (desktop) | &lt; 1 s | expectation |
| Server p99 operation latency | declared per service | product-specific |

These belong in the manifest as `budgets:` where the product chooses to declare them, and the build fails when a budget is exceeded. A budget that is not enforced is a wish.

## 50.2 Where the time goes, and the language's leverage

| Cost | Cause | Language leverage |
| :--- | :--- | :--- |
| Excess rendering | over-invalidation | lenses, per-row subscription, cut-off (Chapter 24) |
| Serialization cost at boundaries | structure copying | ownership + zero-copy where the target allows; shared memory with `@shared` |
| Startup | large initial artifact | reachability pruning, lazy modules (Chapters 41, 45) |
| Long tasks | synchronous work in handlers | `start`/`await`, workers (Chapter 26) |
| GC pauses | allocation churn in frames | ownership-aware allocation; arena allocation for per-frame data |
| Validator overhead | per-boundary checks | proofs where possible; validators only at real boundaries (Chapter 14) |
| Graph churn | writes every frame to replicated stores | keep hot state out of stores (Chapter 33, §33.6) |

The last row is the most common performance mistake in a reactive language, and it is worth stating as a rule: **hot, per-frame data belongs in a local simulation, not in a store.** A store is for observable, persistent, possibly-replicated state. Sixty writes per second to a replicated store is not a performance problem; it is a design error that the toolchain can flag (`K-301`: high-frequency store writes in a frame handler).

## 50.3 Measurement

The runtime's metrics, exposed to the developer:

- **Commit timeline**: per commit, the nodes marked, evaluated, and notified; the cut-off rate; the longest evaluation.
- **Frame report**: per frame, the time in handlers, layout, paint, GPU submit; overruns with attribution.
- **Allocation profile** by ownership site.
- **Boundary cost**: per boundary, validator time and decode time.
- **Derivation cost classes**: measured vs. declared (`incremental`/`full`/`sampled`), with a flag when they disagree — an important signal that a relation or a query is not being maintained as expected.

That last item is a genuinely novel instrument: the compiler's declared cost model is checked against measured behaviour, so a performance regression is attributed to a *language-level* cause ("this derivation became `full` because the predicate left the supported fragment") rather than to a line of code.

## 50.4 The optimization order

Advice, in the order that actually pays:

1. **Fix the design.** Per-frame store writes, over-invalidation, unbounded lists without virtualization, synchronous work in input handlers.
2. **Fix the boundaries.** Serialize once, not per-field; validate at the edge, not in a loop; avoid re-decoding the same payload.
3. **Reduce the artifact.** Lazy-load what is not on the critical path.
4. **Move compute to the right target.** Numeric loops to WASM/SIMD, parallel work to GPU, inference to NPU.
5. **Only then micro-optimize.** Generic monomorphization, inlining, data layout.

The ratio is roughly 100:10:1 for the value of the first three versus the last, and the last two are the ones that consume most performance-engineering effort in practice.

## 50.5 GPU and the cost of a bad dispatch

A `@gpu` function's performance is dominated by data movement:

- **Upload/download per frame is the enemy.** Keep buffers resident; upload deltas.
- **Workgroup size** matters (a `workgroup: 256` declared in the source is a hint; the runtime may adjust to the device's preferred size, reporting the adjustment).
- **Divergence** in a warp is a cliff; branch on *uniform* values where possible.
- **Readback stalls** the pipeline; read back at the end of a frame, or asynchronously.
- **Shader compilation** at startup can take 10–100 ms per pipeline; precompile what the first frame needs, and lazily compile the rest — with the honest consequence that a first-use hitch is possible and should be budgeted.

## 50.6 Server and edge performance

- **Cold start** dominates edge deployments: keep the artifact small, avoid large dependency graphs at startup, and warm critical paths.
- **Database round trips** dominate service latency: batch, cache with declared invalidation, and paginate — all of which the typed service API makes explicit (a service operation's cost profile is part of its documentation).
- **The arbiter is a serialization point** for `strong` stores (Chapter 36): its throughput is a product-level constraint, and the design should keep strong stores few and small. A product with a strong store for every entity has built a single-node database with extra steps.
- **Validator cost on the server** is attacker-facing (Chapter 22, §22.6): per-request budgets, body size limits, and decode depth limits are required, not optional.

---

# Chapter 51. Web interop, migration, and coexistence

## 51.1 The interop principle

The specification says BetterScript should *use* native platform features rather than replace them. The corollary for interop is: **the platform is a capability, and the boundary is explicit.**

```bs
@trusted_js("legacy analytics adapter; reviewed 2026-11-14")
fn track_event(name: str, props: [str: Public]) -> () uses { Net }:
    extern_js("analytics.track")

@wasm_import(module: "vendor_solver", abi: canonical)
fn solve_external(input: bytes) -> Result<bytes, SolverError>
```

Three interop directions, each with its own boundary rules:

| Direction | Mechanism | Validation |
| :--- | :--- | :--- |
| Calling out to JS | `extern_js` inside `@trusted_js` functions | arguments serialized canonically; no capability inherited |
| Calling out to WASM | `@wasm_import` with a declared ABI | arguments marshalled; results validated on return |
| Being called from JS | generated binding with a typed signature | arguments validated (external caller is untrusted) |
| DOM access | the view facet; direct DOM through `@trusted_js` only | the view facet's guarantees do not extend into hand-written DOM code |

The `@trusted_js` marker is deliberately ugly and deliberately requires a justification string. Interop is where the language's guarantees stop, and every such site must be findable by grep and countable by `bs audit`.

## 51.2 Embedding BetterScript in an existing product

A plausible adoption path, and one the product model supports well:

1. **Island**: compile one component (a complex editor, a data-dense dashboard) and mount it in an existing app. The artifact is a client package with a declared entry point and a capability handler supplied by the host.
2. **Boundary**: the island talks to the host through a typed interface (properties in, events out; or a service contract).
3. **Expansion**: more islands; shared types emerge; a `product` declaration appears.
4. **Migration**: the host shell becomes a BetterScript route tree, and the legacy app is progressively replaced.

The reverse-embedding direction also matters: a BetterScript product embedding existing JS libraries (a charting library, a rich-text editor) — which is what `@trusted_js` and `@wasm_import` are for. A product that must use them heavily is a product whose performance and security story has holes; `bs audit` reports the count, and it should be a reviewed number.

## 51.3 Migrating an existing codebase's data

The painful part of any language migration is not code; it is stored data and live protocols. BetterScript's tools:

- **Structural import**: read an existing schema (SQL DDL, JSON Schema, protobuf) and generate BetterScript types with fingerprints, so that existing data has a structural description from day one.
- **Dual-write and read-shadow**: during migration, write both formats and read the old one, with a comparison harness that reports drift — the standard strangler-fig technique, made safer by canonical serialization.
- **Explicit converters**: `migrate X from n to m` for local stores (Chapter 35, §35.3); service-level converters for wire contracts (Chapter 37, §37.3).
- **A compatibility window**: the service declares which contract fingerprints it speaks (Chapter 37, §37.7), so clients can be migrated over time rather than atomically.

## 51.4 Coexistence with other languages, honestly

| BetterScript needs | Realistic answer |
| :--- | :--- |
| A native library | `@wasm_import` (preferred) or a service |
| A browser API not yet wrapped | `@trusted_js` with a justification, plus a standard-library proposal |
| A database | the server runtime's storage layer; raw SQL only inside a service implementation |
| A machine-learning model | ONNX-style weights via `std/ai`; no need to interop at the language level |
| An existing auth system | `Identity` handler backed by the existing IdP; capabilities derived from its tokens |
| A CDN / edge platform | `Net`/`Storage` handlers; the product model treats the edge as a placement |

The absence of a "call arbitrary Python" story is deliberate and should not be worked around: the whole value proposition is a closed, checkable world. A product that needs arbitrary foreign code should run it as a *service* — a boundary with a typed contract — rather than embedding it, because an embedded boundary is a place where the checkable world becomes unchecked and the audit surface grows invisibly.

## 51.5 Migration from BetterScript's own editions

An entertaining but real problem: a product built under the web edition's assumptions (client-side compilation) migrating to the product edition (server-produced). The mechanical differences:

| Web edition | Product edition |
| :--- | :--- |
| client compiles source | production builds artifacts |
| no `product` declaration | `product` required |
| no partition | partition by capability and entry |
| no manifest | manifest + signing + verification |
| secrets "not shipped" by convention | enforced by taint + partitioning + manifest |

The code changes are small (a `product` declaration, `service` declarations for anything server-side, and capability annotations where implicit). The *organizational* changes are large: a build service, key management, a release process, and an incident-response path (Chapter 46). That asymmetry is the honest lesson of the second edition: the language change is trivial; the trust-model change is the work.

---

# Chapter 52. Case study: Spatial Studio, end to end

## 52.1 The program

The specification's integrated example is the best single document in it, because it demonstrates the thesis rather than asserting it. This chapter walks through it in the order a developer would build it, annotating what each construct is doing and why.

```bs
import StudioTheme from "./StudioTheme.bst"
import { OrbitRig, StudioLights, PlaneDrag, Selectable } from "std/spatial"

type Scale = m where 0.2m <= self <= 3.0m
type NonEmpty = str where self.len > 0

enum Shape:
    Cube
    Sphere

struct Block:
    id: uid<Block>
    name: NonEmpty
    shape: Shape = Shape.Cube
    position: vec3<m> = [0m, 0m, 0m]
    scale: Scale = 1m
    anchor: Option<uid<Block>> = None
```

**Line by line.** `Scale` and `NonEmpty` are refinements: the domain model's rules, declared once. `Shape` is a closed enum, so every `match` over it must be exhaustive — adding `Cylinder` later will break every match, *at compile time*, which is the desired behaviour for a closed set of geometric primitives. `Block` carries a typed identifier, a refined name, a defaulted shape, a dimensioned position, a constrained scale, and an optional anchor (identity, not name — Chapter 18, §18.2).

Note what is *absent*: no constructor function, no validation code, no schema, no default-merging logic, no identifier-generation utility. All of it is derived.

## 52.2 The service boundary

```bs
enum ApiError:
    Unauthorized
    NotFound
    StorageFailure

enum InferenceError:
    Unavailable
    InvalidOutput

export service SpatialStudioService:
    fn load_blocks(project_id: str) -> Result<[Block], ApiError>
        uses { Identity, Storage }

    fn save_blocks(project_id: str, blocks: [Block]) -> Result<(), ApiError>
        uses { Identity, Storage }
```

The service declares server-owned operations. Its `uses` row (`Identity`, `Storage`) makes it *unplaceable* on a client (Chapter 41, §41.3), so the partition is derived, not configured. The client gets a typed stub with the same signature minus the server effects; the wire contract is generated from `[Block]`; and the boundary validation of every `Block` (including `NonEmpty`, `Scale`, and the units) happens on arrival, automatically.

## 52.3 The AI boundary

```bs
enum StudioIntent:
    Create(shape: Shape, name: NonEmpty, position: vec3<m>, scale: Scale)
    Move(target: uid<Block>, offset: vec3<m>)
    Delete(target: uid<Block>)
    NoAction

@npu(prefer: local, max_latency: 40ms)
fn parse_intent(text: str, context: [Block])
    -> Result<StudioIntent, InferenceError>
    uses { Npu }
```

The intent is a *typed* structure, not a string to be parsed. The decoder is constrained by the type (Chapter 43, §43.2), so `scale` cannot be `"large"` and `position` cannot be a string. `prefer: local` keeps the user's design on the device unless a grant says otherwise. The `Result` makes failure ordinary, and `max_latency: 40ms` is a placement hint that lets the runtime fall back rather than exceed the interaction budget.

Crucially: this function is *pure* apart from `Npu`. It cannot touch the store, cannot read the clock, cannot log. That is why it can be tested with a stub, replayed from a recording, or moved to a different backend without touching the caller.

## 52.4 The component's logic facet

```bs
export component SpatialStudio(
    project_id: NonEmpty,
    project_name: NonEmpty = "Orbital Studio"
) uses { Identity, Net, Npu }:
    logic:
        @sync(room: "studio:{project_id}", consistency: causal)
        store blocks: table<Block by id> = []

        state selected_id: Option<uid<Block>> = None
        state command_text: str = ""
        state smooth_blend: bool = true

        derived blend_radius: m = if smooth_blend then 0.25m else 0m

        lens selected_block: Option<&mut Block> =
            selected_id.and_then(|id| blocks.get_mut(id))
```

- The store is `causal`-replicated per project: collaborators converge, and the merge policy is declared.
- `selected_id` is local state: selection is *per user*, not shared. Putting it in the store would make everyone's selection jump to the last person's click — a classic mistake the reactive model makes visible (local state vs. replicated state is an explicit choice).
- `blend_radius` is derived and dimensioned; `smooth_blend` is a boolean whose only job is to make the derivation readable.
- The lens is the bridge to the inspector, giving per-field granularity (Chapter 24, §24.3).

```bs
        fn add_block(shape: Shape) uses { Identity }:
            let id = uid.new<Block>()
            let block = Block(id: id, name: "New Block", shape: shape)
            blocks.insert(block)
            selected_id = Some(id)
```

Note the effect row: adding a block needs `Identity` (for the identifier) and nothing else. Not `Storage` (the store's durability is the runtime's job), not `Net` (replication is a store property, not a function effect). The signature is an accurate statement of what the function does to the world.

```bs
        fn run_command() -> Result<(), InferenceError> uses { Npu, Identity }:
            let intent = parse_intent(command_text, blocks.values())?
            apply_intent(intent)
            command_text = ""
            Ok(())
```

`?` propagates inference failure to the caller, which is the view's submit handler — so a failed command surfaces at the form, not in a console log. The writes (`apply_intent` and `command_text = ""`) commit together as one transaction.

```bs
        on key(backspace | delete):
            delete_selected()
```

A keyboard subscription with an alternative pattern, registered by the framework (so it is discoverable and conflict-checked), not by a hand-rolled listener.

## 52.5 The view facet

```bs
    view:
        main.studio label="Collaborative spatial studio":
            header.toolbar:
                h1.title "{project_name}"
                inline.status "{blocks.len} blocks"

                form.command on:submit.prevent=run_command:
                    input.command_text:
                        label: "Describe a change"
                        placeholder: "Add a sphere beside the selected block"
                        bind: &mut command_text
                    button.primary "Apply" kind=submit
```

- `main` with a `label` gives a landmark with an accessible name (`A-101`, `A-201`).
- The interpolations are text nodes; a `Secret` could not be interpolated here (Chapter 17).
- The form's `on:submit.prevent` is a declared handler; the input has a `label` (required, `A-102`); `bind: &mut command_text` is a two-way binding to a lens.
- `button.primary "Apply" kind=submit` is the inline form; it desugars to the block form (Chapter 9, §9.4).

```bs
            box.workspace:
                volume.viewport label="3D workspace":
                    use OrbitRig(distance: 8m)
                    use StudioLights(intensity: 2.0)

                    sdf.assembly:
                        union(blend: blend_radius):
                            for block in blocks key=block.id:
                                solid.item[selected=(selected_id == Some(block.id))]:
                                    shape: block.shape
                                    position: block.position
                                    scale: block.scale
                                    use Selectable(
                                        id: block.id,
                                        selected: &mut selected_id
                                    )
                                    use PlaneDrag(
                                        position: &mut block.position
                                    )
```

- The `volume` is an accessible, labelled region; the rig provides camera control *including a keyboard path* (Chapter 33, §33.3).
- The SDF assembly's `blend: blend_radius` reads the derived value: toggling `smooth_blend` changes one number, and the field re-assembles.
- The keyed loop (`key=block.id`) preserves per-object state, focus, and behaviors across reorderings (`V-301` requires it for stateful bodies).
- `[selected=…]` is a *state variant* hook that the `style:` facet matches (`.selected`), keeping the visual decision in the style facet and the state decision in the view.
- `use Selectable(...)` and `use PlaneDrag(...)` attach behaviors with `&mut` lenses: the behaviors' write authority is in their signatures, and the borrow checker proves the two behavior instances do not alias illegally.

```bs
                aside.inspector label="Block properties":
                    match selected_block:
                        case Some(block):
                            field label="Name":
                                input bind=&mut block.name
                            field label="Scale":
                                slider bind=&mut block.scale
                        case None:
                            p "Select a block to inspect it."
```

The `match` on an optional lens: exhaustive, so the empty state is handled. The `slider` bound to a `Scale` derives its `min` and `max` from the refinement (Chapter 14, §14.5) — the constraint is not repeated. `input bind=&mut block.name` writing `NonEmpty` means the field cannot be committed empty, and the validator's error path is automatically attached to the field via `aria-describedby` (Chapter 32, §32.4).

## 52.6 The style facet

```bs
    style using StudioTheme:
        .studio:
            layout: stack(vertical)
            size: [100vw, 100vh]
            bg: $color.canvas
            color: $color.ink

        .workspace:
            layout: grid(cols: [1fr, 280px])
            grow: 1

        .item:
            material: $material.steel
            when .selected:
                color: $color.accent
```

Five-tier ordering (Chapter 34, §34.2): base rules, tokens in scope, environment (none here), state variants (`.selected`), interaction states. `1fr` and `100vw` are context-appropriate units, checked. The `.item` material token is shared between the 3D material and any 2D representation (Chapter 34, §34.7).

What is *absent* from the style facet: any reference to a global class, any descendant selector, any `!important`, any inline string. The component is a closed visual unit.

## 52.7 The product declaration

```bs
export product SpatialStudioProduct:
    client:
        entry: SpatialStudio
        platforms: [browser, desktop]
        offline: cached
    server:
        services: [SpatialStudioService]
        placement: managed
    delivery:
        integrity: signed
        loading: on_demand
        updates: atomic
```

This is the deliverable. From it, the compiler and production system derive: the client artifact (view, logic, style, wasm/shaders for the spatial renderer, lazily loaded), the server artifact (the service, its storage bindings, the `strong`-consistency arbiter if any store needed it), the shared contracts (`Block`, `StudioIntent`, `ApiError` fingerprints), the manifest (permissions: `Identity`, `Net`, `Npu`, `Storage`; platforms; offline policy; signing requirements), and the verification data.

## 52.8 What the example proves, and what it does not

**Proves:** one source can express a typed data model, a replicated collaborative store, local UI state, a spatial scene with procedural geometry, two interaction behaviors, a form with validated binding, an AI boundary with constrained decoding, a design-token-driven style layer, and a deliverable with a security posture — with no glue, no schema, no serializer, no state manager, and no permission table.

**Does not prove:** that this is always the right approach. A three-page marketing site should not use SDF assemblies (it will not: the partition and the reachability pruning keep them out of the artifact). A CRUD admin panel should not use the spatial renderer. The language's claim is *subsethood* — the deep parts are available, not mandatory — and the example's value is showing that the deep parts and the shallow parts share one set of rules.

**Also does not prove:** that the implementation exists. This is a design document, and Chapter 53 says so.

## 52.9 What a developer would find hard

An honest list, because a case study that is all upside is marketing:

- **The reactive model's discipline** (local vs. shared state, hot state out of stores) takes a week to internalize for someone coming from React.
- **The capability plumbing** becomes invisible quickly but is disorienting at first: "why can't I just fetch?" — because you did not ask for the network.
- **Refinement boundaries** produce validators where a developer expected a free pass, and the *count* is a new kind of code review.
- **Ownership** in a UI context is mostly easy (handles, not pointers) except at the moment where a behavior and a store want to mutate the same row, which requires a transaction or `modify`.
- **The product model** is trivial to write and hard to operate: keys, signing, rollout.

Those five items are the real learning curve, and they are the five things a team should be taught first.

---

# Chapter 53. Semantics, soundness, and open problems

## 53.1 What is claimed, formally

The specification is a design document, not a formal semantics. But its claims can be stated precisely enough to be testable, and this book states them so that an implementation can be held to them:

**S1 (Type soundness).** If a program type-checks, then its evaluation does not get stuck on a type error: no operation receives a value of the wrong type, no field access is applied to a non-record, no `match` reaches an unmatched value (except in an `open` enum with an explicit `default`), and no arithmetic combines incompatible dimensions.

**S2 (Boundary soundness).** No value of a refined type exists at run time that was neither proved at compile time nor validated at a boundary. Corollary: external data cannot enter a refined type without a check.

**S3 (Ownership soundness).** No value is used after being moved; no two live `&mut` borrows alias; every `Linear<T>` is consumed exactly once on every path.

**S4 (Effect soundness).** A function's actual capability use is a subset of its declared `uses` row plus the rows of functions it calls, transitively. Corollary: a component cannot access `Net` without a `Net` handler.

**S5 (Information-flow soundness).** No value labelled `L` flows to a sink requiring a label not above `L`, except through a declassification that produced an audit record. (Confidentiality only; no side channels — Chapter 17, §17.5.)

**S6 (Protocol safety).** A role's endpoint API admits only message sequences permitted by the global protocol; branch handling is exhaustive; ownership of resources transferred in messages is transferred exactly once.

**S7 (Placement soundness).** No definition whose transitive capability requirements exceed a target's available capabilities is included in that target's artifact. Corollary: a server-only secret cannot be shipped to a client (with the production taint check as an independent second control).

**S8 (Artifact integrity).** A client activates only bytes whose hashes appear in a manifest signed by a trusted key, with a monotonically non-decreasing sequence.

**S9 (Reactive consistency).** Observers are never invoked with values derived from a mixture of pre- and post-commit state; derived values are recomputed if and only if a dependency's committed value changed (for types with exact equality).

**S10 (Merge convergence).** Two replicas of a CRDT-typed store that have applied the same set of operations have equal state, regardless of order or duplication (strong eventual consistency), for the standard CRDT types.

Each of these is *checkable* by a conformance suite (Chapter 53, §53.6), and several are checkable by construction (S2, S8, S9 are properties of generated code).

**This is the ledger as editions 1 and 2 state it.** The third edition revises it: S5, S7, S8 and S9 are strengthened, S6 is narrowed to a declared protocol fragment, and two guarantees are added (S11 cost soundness, S12 verification attribution). §59.3 gives the revision in full and §59.5 records which invariants were touched. A reader keeping score against an implementation should use the revised ledger, and treat the paragraphs above as the baseline both editions share.

## 53.2 What is deliberately not claimed

- **Total correctness.** S1–S10 say nothing about whether the program does what the user wants.
- **Security.** Authority is explicit and boundaries are checked; the program can still be a bad program (Chapter 22, §22.7).
- **Liveness.** Sessions, tasks, and network operations can stall (Chapter 38, §38.3).
- **Availability.** `strong` stores are unavailable during partitions, by definition.
- **Performance.** Cost classes are reported; timings are not promised.
- **Determinism under acceleration.** GPU and remote inference are not bit-reproducible (Chapter 27, §27.3).
- **Real-world truth.** A proof about a program says nothing about the world the program models (Chapter 40, §40.3).

The pattern in both lists is the same discipline the language asks of its users: **separate what is established from what is assumed, and name both.**

## 53.3 The open questions, collected

Numbered so they can be tracked and closed.

1. **Sub-client placement.** How do `derived` values behave when their `logic:` facet is split between edge and client? (Chapter 2, §2.3) → **P1**, §57.1
2. **Product manifest version negotiation.** The mechanism for code+contract compatibility across releases is described but not specified. (Chapter 2, §2.3) → **P2**, §57.2
3. **Relational refinements.** Can the fragment be extended to linear field-to-field inequalities without an unacceptable solver cost? (Chapter 14, §14.6) → **P3**, §56.1
4. **Integrity labels.** Should the label lattice gain a trustworthiness dimension? (Chapter 17, §17.6) → **P4**, §55.3
5. **Capability extension.** How does an application declare a novel capability without reintroducing ambient authority? (Chapter 20, §20.6) → **P5**, §55.1
6. **DID rotation semantics.** Per-key DIDs with linkage, or per-principal DIDs with key history? (Chapter 21, §21.5) → **P6**, §55.2
7. **Specialization.** Is there a form that does not reintroduce unresolved coherence problems? (Chapter 28, §28.6) → **P7** — deferred, §56.2
8. **Recursive aggregation in relations.** Incremental maintenance for recursive aggregates is a research problem. (Chapter 39, §39.3) → **P8** — monotone fragment only, §57.3
9. **Internationalization.** Message catalogues, plural rules, locale-aware formatting and collation, bidi layout. (Chapter 48, §48.4) → **P9**, Chapter 58
10. **Formal verification ergonomics.** A `@verify` mode requiring full SMT discharge for annotated scopes. (Chapter 49, §49.6) → **P10**, §56.3
11. **Session fragment boundary.** Which protocol shapes are deadlock-free must be documented per implementation. (Chapter 38, §38.3) → **P11**, §57.4
12. **Validator cost model formalization.** Cost classes are reported; the model that produces them needs publication. (Chapter 22, §22.6) → **P12**, §56.4

An honest language document maintains this list in public and closes items with a written rationale. The failure mode to avoid is the list quietly disappearing while the questions remain.

**Part XI closes ten of these twelve, and Part XII closes the six that Part XI opens.** Items 1–6 and 9–12 are resolved there with normative text, an enforcement mechanism, a migration path, and a cost note; item 7 stays open with its closing condition written down; item 8 is accepted for monotone aggregates and refused beyond them. The register in Appendix M tracks each one, and the closure of the twelve opens six new questions (§59.4) — which is the exchange rate a maintained list should be expected to have. Items 13–18 are then closed by editions four through twelve (Part XII), which open six more (Q19–Q24, §64.5) and add a moratorium whose exit condition is the second half of Q24. Editions thirteen through twenty-two (Part XIII) close those six — by refusal, by arithmetic or by governance rule — and open three (Q25–Q27, §69.6). The list therefore stands at **twenty-seven at document version 22.0: twenty-four closed, three open**, and the three that remain are questions about institutions rather than about the language, which is the most honest possible residue.

## 53.4 The risk register

For a language at the specification stage, the risks are design risks, not implementation risks.

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Too much surface, too few users | high | fatal | the "does not" lists; a small kernel; staged editions |
| Compile times unacceptable at scale | medium | high | incremental architecture from day one (Ch. 44) |
| Diagnostics unusable for the exotic features | medium | high | error-type recovery, witness reporting, cost-class inlays |
| Refinement solver fragility | medium | medium | bounded fragment, validator fallback, proof/validator metric |
| Capability plumbing exhausts developers | medium | high | inference, conventions, and the onboarding path (Ch. 47) |
| Product model too heavy for small products | medium | medium | the floor artifact size; a dev-mode that hides signing |
| Hardware-dependence creeps in | medium | medium | fallback testing in CI; `@required` as a manifest commitment |
| Security theatre: declared but unenforced claims | high | fatal | the threat model (Ch. 22) and the guarantee ledger (Ch. 53) |

The last two rows deserve emphasis. Every language that has failed on security has failed not by having *no* security model but by having one that reviewers believed beyond its actual reach. The mitigation is structural: the guarantee ledger in §53.1 exists so that "what does this language actually promise?" has a one-page answer.

## 53.5 Governance and evolution

Recommendations for the language's own process:

- **Editions, not breaking changes.** A change that alters semantics ships in a new edition with a migration tool; source remains compatible per edition. (This book covers editions 1 and 2.)
- **A conformance suite as the spec.** Prose drifts; tests do not. Every normative statement should have a test (positive and negative), and an implementation's conformance is "passes the suite".
- **The invariant review.** Any proposal that weakens invariants 1–14 requires an explicit rationale replacing the invariant — not an exception to it.
- **Deprecation with a fix.** No removal without an automated migration and a two-release window.
- **Public open-question log.** §53.3, maintained.
- **A "cost of the feature" note.** Every accepted feature documents its effect on compile time, artifact size, and diagnostic complexity. This is the discipline that keeps a language with this much ambition from becoming unusable.

## 53.6 The conformance suite, in outline

| Layer | Tests |
| :--- | :--- |
| Lexical/layout | indentation errors, tabs, continuation lines, inline/block equivalence |
| Types | inference, unit arithmetic, refinement proof/validate split, variance, exhaustiveness witnesses |
| Ownership | move-after-move, aliasing, linearity on every exit path, lens overlap |
| Effects | row subtyping, denial, handler narrowing, placement errors |
| Flow | secret→log, secret→presence, declassify with audit, `Debug` on secret |
| Reactivity | glitch freedom, cut-off, invalidation counts, cycle detection |
| Distribution | convergence under adversarial delivery, compatibility classes, protocol illegal sequences (compile_fail) |
| View/style | accessibility rules, keyed reconciliation, deterministic style order |
| Product | partition correctness, secret taint, manifest verification, anti-rollback |
| Metatheory | type-preservation spot checks via differential execution (interpreter vs. compiled) |

The last row is the deepest: a reference interpreter and the optimizing compiler must agree on every program in the suite. That differential test is the only practical defence against optimizer-introduced unsoundness, and it is the reason to build the interpreter first.

## 53.7 Closing

BetterScript's wager is that the cost of the polyglot stack — the drift, the unearned guarantees, the invisible effects, the invisible boundaries — is large enough that a language which pays a *one-time* cost of learning a larger type system and a stricter runtime model comes out ahead, including on ordinary products.

The wager is not obviously correct. Its risks are real: expressiveness that produces unusable errors, guarantees that erode under production pressure, a product model that is only affordable for large teams. What makes the design worth taking seriously is not the ambition of its feature list but the discipline of its limits: every claim in this book has a stated adversary, a stated mechanism, and a stated failure mode. That is a rarer property in language design than any feature, and it is the property that determines whether the language is still trustworthy after ten years of changes.


---

# Appendices

---

# Appendix A. Grammar (EBNF)

This grammar is a *reference* grammar: it defines the accepted language in a form an implementer can start from. It is written in ISO/IEC 14977-style EBNF with `{}` for repetition, `[]` for optionality, and `|` for alternatives. Layout rules are handled by the `INDENT`/`DEDENT` tokens produced by the layout algorithm (A.9); they are shown explicitly here so that the grammar's shape matches the parser's.

## A.1 Lexical grammar

```ebnf
file            = [ module_decl ] , { import_decl } , { declaration } ;
module_decl     = "module" , path ;
path            = ident , { "/" , ident } ;

ident           = lower_ident | upper_ident | "_" ;
lower_ident     = lower , { lower | digit | "_" } ;
upper_ident     = upper , { upper | digit | "_" } ;
lower           = "a" | … | "z" | unicode_ll ;
upper           = "A" | … | "Z" | unicode_lu ;

comment         = "#" , { any_char - newline } , newline ;
doc_comment     = "###" , { any_char - newline } , newline ;

number          = int_lit | float_lit ;
int_lit         = dec_int | hex_int | bin_int , [ unit_suffix ] ;
hex_int         = "0x" , hex_digit , { hex_digit } ;
bin_int         = "0b" , ( "0" | "1" ) , { "0" | "1" } ;
float_lit       = dec_int , "." , dec_digit , { dec_digit } , [ exponent ] , [ unit_suffix ]
                | dec_int , exponent , [ unit_suffix ] ;
unit_suffix     = unit_atom , { ( "*" | "/" ) , unit_atom } ;     (* no whitespace *)
unit_atom       = ident , [ "^" , ( int_lit | "(" , rational , ")" ) ] ;

string          = '"' , { string_char | interpolation | escape } , '"' ;
raw_string      = 'r"' , { any_char - '"' } , '"' ;
bytes_lit       = 'b"' , { hex_byte | escape } , '"' ;
interpolation   = "{" , expr , "}" ;
escape          = "\\" , ( '"' | "\\" | "n" | "t" | "r" | "{" | "}" ) ;
char_lit        = "'" , ( any_char - "'" | escape ) , "'" ;
```

## A.2 Declarations

```ebnf
declaration     = attr_list ,
                  ( const_decl | let_decl | type_decl | struct_decl | enum_decl
                  | trait_decl | impl_decl | fn_decl | component_decl
                  | behavior_decl | mixin_decl | view_decl | session_decl
                  | rel_decl | service_decl | product_decl | tokens_decl
                  | handle_decl | test_decl | migrate_decl ) ;

attr_list       = { "@" , attr_name , [ "(" , attr_args , ")" ] , newline } ;
attr_name       = ident ;
attr_args       = attr_arg , { "," , attr_arg } ;
attr_arg        = ident , [ ":" , expr ] | expr ;

const_decl      = "const" , ident , [ ":" , type ] , "=" , expr , newline ;
let_decl        = "let" , [ "mut" ] , ident , [ ":" , type ] , "=" , expr , newline ;
type_decl       = "type" , upper_ident , [ generic_params ] , "=" , type ,
                  [ "where" , predicate ] , newline ;

struct_decl     = "struct" , upper_ident , [ generic_params ] , ":" , INDENT ,
                  { field_decl } , DEDENT ;
field_decl      = attr_list , ident , ":" , type , [ "=" , expr ] , newline ;

enum_decl       = "enum" , upper_ident , [ generic_params ] , [ "open" ] , ":" , INDENT ,
                  { variant_decl } , DEDENT ;
variant_decl    = upper_ident , [ "(" , field_list , ")" ] , newline ;

trait_decl      = "trait" , upper_ident , ":" , INDENT , { fn_sig } , DEDENT ;
impl_decl       = "impl" , upper_ident , "for" , type , ":" , INDENT , { fn_decl } , DEDENT ;

fn_decl         = [ "async" ] , "fn" , ident , [ generic_params ] ,
                  "(" , [ param_list ] , ")" , [ "->" , type ] ,
                  [ "uses" , "{" , [ cap_list ] , "}" ] ,
                  ( ":" , block | "=" , expr , newline ) ;
fn_sig          = [ "async" ] , "fn" , ident , "(" , [ param_list ] , ")" ,
                  [ "->" , type ] , [ "uses" , "{" , [ cap_list ] , "}" ] ;
param_list      = param , { "," , param } ;
param           = ident , ":" , type , [ "=" , expr ] ;

generic_params  = "<" , generic_param , { "," , generic_param } , ">" ;
generic_param   = upper_ident , [ ":" , bound_list ] ;
bound_list      = bound , { "+" , bound } ;
```

## A.3 Components, behaviors, mixins, views

```ebnf
component_decl  = "component" , upper_ident , [ "(" , param_list , ")" ] ,
                  [ "uses" , "{" , [ cap_list ] , "}" ] , ":" , INDENT ,
                  { logic_facet | view_facet | style_facet } , DEDENT ;
logic_facet     = "logic" , ":" , INDENT , { logic_item } , DEDENT ;
logic_item      = state_decl | store_decl | derived_decl | lens_decl
                | fn_decl | effect_block | on_handler | transaction_block
                | handle_decl | view_decl ;

state_decl      = attr_list , "state" , ident , ":" , type , "=" , expr , newline ;
store_decl      = attr_list , "store" , ident , ":" , type , "=" , expr , newline ,
                  [ INDENT , { store_clause } , DEDENT ] ;
store_clause    = "invariant" , ":" , expr , newline
                | "on" , "remove" , ":" , cascade_clause , newline ;
cascade_clause  = "cascade" , "(" , ident , "via" , ident , ")" ;
derived_decl    = "derived" , ident , ":" , type , "=" , ( expr , newline | block ) ;
lens_decl       = "lens" , ident , ":" , type , "=" , expr , newline ;

effect_block    = "effect" , [ "on" , ident_list ] , [ "when" , expr ] , ":" , block ;
transaction_block = "transaction" , ":" , block ;
on_handler      = "on" , hook , [ "(" , hook_args , ")" ] , [ "when" , expr ] ,
                  ( ":" , block | "=" , expr , newline ) ;
hook            = "click" | "key" | "frame" | "drag" | "init" | "mount"
                | "update" | "unmount" | "error" | "recv" | ident ;

view_facet      = "view" , ":" , INDENT , { node } , DEDENT ;
node            = element , { "." , class } , [ "[" , prop_list , "]" ] ,
                  ( string_lit [ on_binding ]
                  | "on" , ":" , hook , "=" , expr
                  | ":" , INDENT , { node_property | node | use_clause } , DEDENT ) ;
node_property   = ident , ":" , expr , newline
                | "on" , hook , [ "(" , hook_args , ")" ] , ":" , block
                | "bind" , ":" , "&mut" , expr , newline
                | "label" , "=" , string_lit
                | "kind" , "=" , ident ;
use_clause      = "use" , upper_ident , [ "(" , arg_list , ")" ] , newline ;
on_binding      = "on" , ":" , hook , "=" , expr ;

view_decl       = "view" , upper_ident , "(" , param_list , ")" , ":" , INDENT ,
                  { node } , DEDENT ;

behavior_decl   = "behavior" , upper_ident , [ generic_params ] ,
                  "(" , param_list , ")" , [ "uses" , cap_block ] , ":" , INDENT ,
                  { logic_facet } , DEDENT ;
mixin_decl      = "mixin" , upper_ident , [ "(" , param_list , ")" ] ,
                  [ "(" , upper_ident , ")" ] , ":" , INDENT ,
                  { style_rule } , DEDENT ;
```

## A.4 Style

```ebnf
style_facet     = "style" , [ "using" , upper_ident ] , ":" , INDENT ,
                  { style_rule | env_block } , DEDENT ;
env_block       = "@env" , "(" , env_cond , { "," , env_cond } , ")" , ":" , INDENT ,
                  { style_rule } , DEDENT ;
env_cond        = ident , [ ":" , value ] | ident , cmp_op , value ;
style_rule      = selector , ":" , INDENT , { property | when_rule } , DEDENT ;
selector        = "." , class , { "." , class } | ident , { "." , class } ;
when_rule       = "when" , state_cond , ":" , INDENT , { property } , DEDENT ;
state_cond      = "." , class | ":" , pseudo_class ;
property        = ident , ":" , expr , newline ;
```

## A.5 Types

```ebnf
type            = type_atom , { type_suffix } ;
type_suffix     = "?" | "[" , expr , "]" | "[" , type , "]" | "^" , expr ;
type_atom       = ident , [ generic_args ]
                | "(" , type , { "," , type } , ")"
                | "[" , type , "]"                                  (* list *)
                | "[" , type , ":" , type , "]"                      (* map *)
                | "{" , type , "}"                                   (* singleton *)
                | "&" , [ "mut" ] , type
                | "fn" , "(" , [ type_list ] , ")" , [ "->" , type ] , [ "uses" , cap_block ]
                | unit_type ;
unit_type       = unit_atom , { ( "*" | "/" ) , unit_atom } ;
generic_args    = "<" , [ generic_arg , { "," , generic_arg } ] , ">" ;
generic_arg     = type | expr ;
cap_block       = "{" , [ cap_list ] , "}" ;
cap_list        = cap_name , { "," , cap_name } ;
cap_name        = upper_ident , [ "." , ident , "(" , [ attr_args ] , ")" ] ;
```

## A.6 Expressions

```ebnf
expr            = assignment ;
assignment      = ternary , [ assign_op , expr ] ;
assign_op       = "=" | "+=" | "-=" | "*=" | "/=" | "??=" ;
ternary         = coalesce , [ "if" , expr , "else" , ternary ] ;    (* see A.8 *)
coalesce        = or_expr , [ "??" , coalesce ] ;
or_expr         = and_expr , { "or" , and_expr } ;
and_expr        = cmp_expr , { "and" , cmp_expr } ;
cmp_expr        = range_expr , [ cmp_op , range_expr ] ;             (* non-chaining *)
cmp_op          = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
range_expr      = add_expr , [ ( ".." | "..=" ) , add_expr ] ;
add_expr        = mul_expr , { ( "+" | "-" ) , mul_expr } ;
mul_expr        = unary , { ( "*" | "/" | "%" ) , unary } ;
unary           = [ "-" | "not" ] , postfix ;
postfix         = primary , { "." , ident [ "(" , [ arg_list ] , ")" ]
                            | "(" , [ arg_list ] , ")"
                            | "[" , expr , "]"
                            | "?"
                            | "!" } ;
primary         = literal | ident | "(" , expr , ")"
                | list_lit | map_lit | struct_lit | call
                | "if" , expr , "then" , expr , "else" , expr
                | "if" , "let" , pattern , "=" , expr , ":" , block ,
                  [ "else" , ( block | if_expr ) ]
                | match_expr | block | closure | transaction_block
                | "start" , "(" , expr , ")" ;

list_lit        = "[" , [ expr , { "," , expr } ] , "]" ;
map_lit         = "[" , expr , ":" , expr , { "," , expr , ":" , expr } , "]" ;
struct_lit      = upper_ident , "(" , [ field_init , { "," , field_init } ] , ")" ;
field_init      = ident , ":" , expr ;
closure         = "|" , [ param_list , ] "|" , ( expr | block )
                | "||" , ( expr | block ) ;
match_expr      = "match" , expr , ":" , INDENT , { case_arm } , DEDENT ;
case_arm        = "case" , pattern , [ "when" , expr ] , ":" , ( block | expr , newline )
                | "default" , ":" , ( block | expr , newline ) ;
block           = INDENT , { stmt } , [ expr ] , DEDENT ;
stmt            = let_decl | expr , newline | "return" , [ expr ] , newline
                | "break" , [ ident ] , newline | "continue" , newline
                | loop_stmt | for_stmt | transaction_block ;
for_stmt        = "for" , ( pattern , "in" , expr , [ "key" , "=" , expr ]
                         | "await" , pattern , "in" , expr ) , ":" , block ;
loop_stmt       = ( "while" , [ "let" , pattern , "=" ] , expr
                  | "loop" ) , ":" , block ;
```

## A.7 Patterns

```ebnf
pattern         = alt_pattern ;
alt_pattern     = atom_pattern , { "|" , atom_pattern } ;
atom_pattern    = "_"
                | literal
                | ident , [ "@" , pattern ]                         (* binding with subpattern *)
                | upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | upper_ident , "." , upper_ident , [ "(" , [ pat_field , { "," , pat_field } ] , ")" ]
                | "(" , pattern , { "," , pattern } , ")"
                | "[" , pattern , { "," , pattern } , "]"
                | expr , ( ".." | "..=" ) , expr
                | expr , ":" , type                                 (* type-test, refines *)
                | ident , "{" , [ pat_field , { "," , pat_field } ] , [ ".." ] , "}" ;
pat_field       = ident , [ ":" , pattern ] | pattern ;
```

## A.8 Ambiguity resolutions (normative)

Three surface ambiguities are resolved by fixed rules rather than by precedence:

1. **`[...]` literals** are resolved by the expected type: vector for `vec2`/`vec3`/`vec4`, list for `[T]`, map for `[K: V]`; with no expected type, list (Chapter 10, §10.6).
2. **Postfix `!`** is a logical-not marker in *pattern* position (`throw!`), not an operator; in expression position `!` is not used at all (use `not`). Reserved for a future error-propagation variant and rejected today with a clear diagnostic.
3. **`if` in expression position** requires `then`/`else` on one line; `if` with `:` and a block is a statement form. Both are legal; the inline form is desugared to the block form.

### A.8.1 The expression precedence chain (amended at v22.0)

The operator hierarchy is a **chain**, and its members are one construct for the purposes of the leading-token law (A.11):

```text
precedence_chain = coalesce → or_expr → and_expr → cmp_expr → range_expr
                 → add_expr → mul_expr → unary → postfix
```

The reason this must be stated rather than assumed: `unary` carries an optional prefix (`[ "-" | "not" ]`), so every level above it inherits `-` and `not` as possible leading tokens. Six productions therefore share two leading pairs, and a parser does not choose between them by lookahead at all — it descends the chain by precedence. **Members of one declared chain are one construct; a leading pair shared across two chains, or between a chain member and a non-member, is `L-104`.**

This paragraph exists because the first conformance run found it missing (Appendix O.7). It is an amendment to the specification under rule I4 (§69.1): the analysis disagreed with the document's text, so the document was corrected rather than the tool.

## A.9 Layout algorithm

```text
At the start of each logical line, compare its indentation to the stack top:
  greater  → emit INDENT, push
  equal    → emit nothing
  less     → emit DEDENT until equal; a mismatch that never equals is an error (P-101)
At end of file, emit a DEDENT per remaining entry.

Continuation: a logical line continues when the previous physical line ends with
  an operator, a comma, "and", "or", "??", "=", "->", ":", "uses", an open
  delimiter ("(", "[", "<"), or a trailing "\".
A line beginning with "." continues the previous line (method chains).
Blank lines are ignored for layout purposes but preserved for the formatter.
Tabs in leading whitespace are an error (P-102).
```

---


## A.10 Edition 3 productions

The third edition adds four constructs and six annotations, and it parameterises two existing forms. The productions below extend the grammar above; where an alternative is added to an existing production, it is written as `name = name₀ | …` and the earlier alternatives are unchanged.

```ebnf
(* --- declarations added to A.2 -------------------------------------- *)
declaration     = declaration₀ | catalogue_decl | capability_decl ;
rel_decl        = rel_decl₀ , [ aggregate_clause ] ;

capability_decl = "@capability" , upper_ident , ":" , INDENT , { cap_item } , DEDENT ;
cap_item        = ( "scope" , ":" , string
                  | "grant_source" , ":" , grant_source
                  | "ops" , ":" , "[" , ident_list , "]"
                  | "attenuation" , ":" , "[" , ident_list , "]"
                  | "audit" , ":" , ident_list ) , newline ;
grant_source    = "OsGrant" , "(" , attr_args , ")"
                | "OperatorGrant" , "(" , attr_args , ")"
                | "ProxyOf" , "(" , cap_name , ")" ;        (* no ambient form *)

catalogue_decl  = [ "@locales" , ":" , "[" , locale_list , "]" , newline ]
                  , "catalogue" , upper_ident , ":" , INDENT , { message_decl } , DEDENT ;
message_decl    = ident , "(" , [ param_list ] , ")" , ":"
                  , ( "plural" | "one" ) , ":" , INDENT , { plural_arm } , DEDENT ;
plural_arm      = plural_cat , "->" , string , newline ;
plural_cat      = "zero" | "one" | "two" | "few" | "many" | "other" ;
locale_list     = locale , { "," , locale } ;

aggregate_clause= "aggregate" , ident , ":" , agg_fn
                  , [ "monotone" | "@nonmonotone" ]
                  , [ "support_index" , ":" , ( "on" | "off" ) ] , newline ;
agg_fn          = "min" | "max" | "union" | "count" | "sum" ;

(* --- types added to A.5 --------------------------------------------- *)
type_atom       = type_atom₀ | "streamed" , type ;
generic_arg     = type | expr | label ;
label           = upper_ident ;                    (* Public | Internal | Secret *)
                                                   (* Untrusted | Validated | Trusted *)

(* --- bindings added to A.2 / A.3 ------------------------------------ *)
state_decl      = state_decl₀ , [ "at" , tier ] , newline ;
tier            = "client" | "edge" | "origin" ;

(* --- statements ------------------------------------------------------ *)
stmt            = stmt₀ | attest_stmt ;
attest_stmt     = "attest" , "(" , expr , "," , "as" , ":" , label
                  , [ "," , "evidence" , ":" , expr ]
                  , [ "," , "audit" , ":" , expr ] , ")" , newline ;

(* --- validators ------------------------------------------------------ *)
validator_decl  = validator_decl₀ , [ cost_clause ] ;
cost_clause     = "cost" , ":" , ( "≤" | "<=" ) , cost_expr , newline ;
cost_expr       = cost_term , { ( "+" | "*" ) , cost_term } ;
cost_term       = integer | "len" , "(" , ident , ")" | "log2" , "(" , ident , ")" ;
```

Four lexical notes:

1. `attest`, `catalogue`, `plural`, `streamed`, `aggregate` and `at` are reserved keywords as of edition 3 (Appendix B.1). `monotone` and `support_index` are contextual: they are keywords only inside an `aggregate_clause`.
2. `zero`, `one`, `two`, `few`, `many`, `other` are contextual inside a `plural_arm`; outside a catalogue they are ordinary identifiers, so `let one = 1` still parses.
3. A label argument in `generic_args` is a *type-level* argument, not a value: `str<Untrusted>` parses as a generic application whose argument resolves in the label namespace. A `type` and a `label` cannot collide, because labels are a closed set in the prelude.
4. `streamed T` is a type constructor, not an annotation: it changes what the value carries (an `as_of` time) and what operations are legal on it (§57.1).

## A.11 Productions added in editions 4–12

Nine releases, and the grammar grows by less than the prose suggests: two type constructors, three expression or statement forms, three declaration blocks, and a rule about the grammar itself. The productions below extend those in A.2, A.5, A.6 and A.10; `…` denotes the earlier alternatives.

```ebnf
(* --- edition 4: the leading-token law, as a grammar-level condition ---- *)
(* Every production carries a leading_pair annotation. Within each of the *)
(* four context classes the mapping from leading_pair to production MUST  *)
(* be injective; the table is generated from this file and checked at     *)
(* grammar build time (L-104).                                            *)
leading_pair    = token , [ token ] ;

(* --- edition 5: size index, cost expressions, limits ------------------- *)
type_expr       = type_expr₀ , [ size_index ] ;
size_index      = "<" , int , [ "," , "max" , ":" , int ] , ">" ;
                (* on a table: "<" , type , "by" , ident , "," , "max" , ":" , int , ">" *)
cost_expr       = "O" , "(" , poly , ")" ;
poly            = term , { ("+" | "-") , term } ;
term            = coef , [ "*" ] , size_ref ;
size_ref        = "size" , "(" , ident , ")" | int ;
annotation      = annotation₀ | budget_attr ;
budget_attr     = "@budget" , "(" , "size" , ":" , ident , ")" ;
limits_block    = "limits" , ":" , INDENT , { limits_item } , DEDENT ;
limits_item     = ( "default" | ident ) , ":" , int , newline ;

(* --- edition 6: canonical version in the manifest ---------------------- *)
manifest_item   = manifest_item₀ | "canon_version" , ":" , int , newline ;
                (* the canonical-form function is normative prose — rules *)
                (* K1-K6 in §61.3 — not a production.                     *)

(* --- edition 7: pinned principals in data contracts -------------------- *)
type_expr       = … | "Pinned" , "<" , type_expr , ">" ;
annotation      = … | checkpoint_attr ;
checkpoint_attr = "@checkpoint_floor" , "(" , int , ")" ;

(* --- edition 8: descriptor authority ----------------------------------- *)
annotation      = … | authority_attr ;
authority_attr  = "@authority" , "(" , "root" , ":" , upper_ident
                , "," , "max_depth" , ":" , int
                , "," , "quorum" , ":" , int , "-of-" , int
                , "," , "revocable" , ":" , bool , ")" ;

(* --- edition 9: tier declassification and disclosure records ---------- *)
declassify_expr = "declassify" , [ "at" , "tier" , "(" , tier , ")" ]
                , expr , "," , "why" , ":" , string ;
tier            = "client" | "edge" | "origin" ;
saw_stmt        = "Saw" , "(" , "at" , ":" , tier
                , "," , "by" , ":" , expr
                , "," , "why" , ":" , string , ")" , newline ;

(* --- edition 10: staleness policy -------------------------------------- *)
product_item    = product_item₀ | staleness_block | on_stale_block ;
staleness_block = "staleness" , ":" , INDENT , { stale_item } , DEDENT ;
stale_item      = evidence_class , ":" , duration , newline ;
on_stale_block  = "on_stale" , ":" , INDENT , { stale_action_item } , DEDENT ;
stale_action_item = evidence_class , ":" , stale_action , newline ;
stale_action    = "refuse" | "read_only" | "degrade" , "(" , ident , ")" ;
evidence_class  = "identity" | "revocation" | "contract" ;
annotation      = … | "@pinned_until" , "(" , date , ")" ;

(* --- edition 11 adds no productions ------------------------------------ *)
(* `package`, evidence ledger and `Saw` records are vocabulary and        *)
(* manifest structure; the shipped unit is a noun, not a construct.       *)
(* --- edition 12 adds nothing at all (R11) ------------------------------ *)
```

The asymmetry between A.10 and A.11 is the release ledger's shape restated in grammar: edition 3 added four constructs in one release, and editions 4–12 add nine across nine. A decade of change that compiles into a shorter production list than a single earlier release is what L4 is supposed to produce.

---

## A.12 Edition 13–22 productions

**None.** The second decade adds no production, no type constructor, no statement form and no declaration block; Appendix A.11 remains the complete list of everything the language gained after edition 3. The only grammar-visible change in ten releases is a *restriction*: `on_stale.identity` loses one admissible value (R16), which is a smaller grammar than the one it replaces.

The absence is the point, and it is auditable: Appendix O.1's clause G1a has `adds_surface: none` in every one of the decade's ten records.

---

# Appendix B. Keyword and symbol reference

## B.1 Reserved keywords

| Category | Keywords |
| :--- | :--- |
| Modules | `module`, `import`, `from`, `export`, `as` |
| Bindings | `const`, `let`, `mut`, `state`, `store`, `derived`, `lens`, `effect` |
| Types | `type`, `struct`, `enum`, `trait`, `impl`, `for`, `where`, `open`, `self`, `Self` |
| Composition | `component`, `behavior`, `mixin`, `view`, `use`, `logic`, `style`, `tokens`, `using` |
| Distribution | `session`, `rel`, `query`, `sync`, `product`, `service`, `client`, `server`, `delivery` |
| Functions | `fn`, `async`, `await`, `start`, `return` |
| Effects | `uses`, `handle`, `with`, `deny`, `analyze` |
| Control flow | `if`, `then`, `else`, `match`, `case`, `default`, `when`, `for`, `in`, `while`, `loop`, `break`, `continue`, `key` |
| Operators (word) | `and`, `or`, `not` |
| Modules of truth | `true`, `false`, `None`, `Some`, `Ok`, `Err` (prelude, not reserved) |
| Product | `entry`, `platforms`, `offline`, `integrity`, `loading`, `updates`, `placement` |
| Testing | `test`, `property`, `expect`, `expect_validation_error` (the last two from `std/test`) |
| Migration | `migrate`, `from`, `to` |
| Third edition (Part XI) | `catalogue`, `plural`, `attest`, `streamed`, `aggregate`, `at` |
| Third edition, contextual | `monotone`, `support_index` (inside `aggregate`); `zero`, `one`, `two`, `few`, `many`, `other` (inside a `plural` arm) |
| Editions 4–12 (Part XII) | **none.** No reserved word is added in ten editions: `Pinned`, `Size`, `package` and the staleness blocks introduce type constructors, vocabulary and declaration keys, not keywords. The leading-token law (§61.1) is what keeps this possible — a construct that needs a new keyword to be distinguishable is a construct that has not been named properly |

## B.2 Symbols

| Symbol | Meaning | Chapter |
| :--- | :--- | :--- |
| `:` | block opener; type ascription; property separator | 5, 7 |
| `=` | binding, assignment, default value | 7 |
| `->` | return type; message direction in sessions | 9, 38 |
| `&`, `&mut` | shared / exclusive borrow; two-way binding | 15 |
| `?` | error propagation | 8 |
| `??` | optional coalescing | 8 |
| `@` | attribute marker | C |
| `$` | design token reference (`$color.accent`) | 34 |
| `#` | comment | 5 |
| `###` | documentation comment | 9 |
| `\|x\|` | closure parameters | 8 |
| `\|` | pattern alternative; bitwise-or is `bor` | 8 |
| `..`, `..=` | exclusive / inclusive range | 8 |
| `^` | power (numeric), exponent (units) | 8, 12 |
| `:_:`, `:-` | relation rule separator | 39 |
| `Linear<T>`, `Secret<T>` | discipline/label wrappers | 16, 17 |
| `<...>` | generic arguments; label arguments in edition 3 (`str<Untrusted>`) | 9, 55 |
| `≤`, `<=` | cost budget bound in a validator declaration | 56 |
| `FSI` … `PDI` | bidi isolate controls: emitted by the compiler, never written by hand | 58 |

---

# Appendix C. Attribute reference

## C.1 The attribute table

Attributes are a closed set. Each has a defined effect on the type system, the runtime, or the artifact.

| Attribute | Applies to | Parameters | Effect |
| :--- | :--- | :--- | :--- |
| `@sync` | `store`, `state` | `room`, `consistency`, `mode`, `register`, `arbiter`, `compaction` | replication (Ch. 36) |
| `@history` | `store` | `limit`, `overflow` | operation log (Ch. 27) |
| `@durable` | `store` | `scope`, `encryption`, `quota` | persistence (Ch. 35) |
| `@quota` | `store`, `state` | `size`, `overflow` | bounded size (Ch. 35) |
| `@derive` | `struct`, `enum` | trait list | derived impls (Ch. 13) |
| `@derive_default` | module manifest | trait list | project-wide derivation policy (Ch. 13) |
| `@copy` | `struct` | — | permit implicit copy (Ch. 16) |
| `@eq_approx` | `struct` field / `struct` | `tol` | approximate equality for floats (Ch. 13) |
| `@linear` | `struct` | — | mark as a resource (Ch. 16) |
| `@state` | `struct` | `Next`, … | typestate transitions (Ch. 16) |
| `@preserve_unknown` | `struct`, `store` | `limit` | carry unknown fields (Ch. 37); the paired policy is `@drop_unknown`, listed below |
| `@alias` | `struct` field | old name | compatibility alias (Ch. 37) |
| `@boundary_checked` | refinement | — | receiver validates; makes refinement addition compatible (Ch. 37) |
| `@gpu` | `fn` | `workgroup`, `precision`, `deterministic` | GPU placement (Ch. 41) |
| `@wasm` | `fn` | `simd`, `threads` | WASM placement (Ch. 51) |
| `@npu` | `fn` | `prefer`, `max_latency`, `model` | inference placement (Ch. 43) |
| `@cpu` | `fn` | — | opt out of acceleration (Ch. 41) |
| `@required` | placement attrs | — | mandatory target (Ch. 41) |
| `@fallback` | `fn` | function | fallback implementation (Ch. 41) |
| `@diff` | `fn` | `smooth`, `max_tape` | differentiability (Ch. 42) |
| `@zk` | `fn` | `backend` | circuit generation (Ch. 40) |
| `@memo` | `fn` | `bounded` | memoization (Ch. 24) |
| `@render` | graphics node | `prefer` | backend preference (Ch. 32) |
| `@ordered` | collection | — | deterministic iteration (Ch. 11) |
| `@env` | style block | condition list | environment condition (Ch. 34) |
| `@focus_order` | view node | — | explicit focus order (Ch. 32) |
| `@consequential` | `enum` variant / `fn` | — | requires confirmation (Ch. 43) |
| `@trusted_js` | `fn` | justification | interop boundary (Ch. 51) |
| `@wasm_import` | `fn` | `module`, `abi` | foreign module import (Ch. 51) |
| `@shared` | data declaration | — | permit shared-memory crossing (Ch. 50) |
| `@unchecked_arith` | `fn` | — | wrapping/saturating arithmetic (Ch. 11) |
| `@max_rows` | `rel` | n, overflow | relation size bound (Ch. 39) |
| `@server`, `@client`, `@edge` | `fn`, `component`, `service` | — | explicit placement (Ch. 41) |
| `@drop_unknown` | `struct`, `store` | — | the opposite policy: unknown fields are dropped rather than carried; only permitted where the contract declares __drop, so a schema that adds a field cannot arrive silently (Ch. 37, Ch. 39) |
| `@require_integrity` | `store` | — | referential checks (Ch. 18) |
| `@autonomous` | `fn` | — | permits applying consequential intents without confirmation (Ch. 43) |
| `@verify(strict)` | module, `fn`, `impl` | — | every obligation in scope must be discharged; validators are errors (`T-509`) (Ch. 56) |
| `@verify(exempt)` | `fn` | justification | opaque call permitted in a strict scope, must be listed in the manifest (`X-442`) (Ch. 59) |
| `@pure` | `fn`, `derived` | — | no effects, no ambient state; the checkable form of Ch. 27's requirement |
| `@deterministic` | `fn`, `derived` | — | same inputs and recorded effects give the same result (Ch. 27) |
| `@tier(client)`, `@tier(edge)`, `@tier(origin)` | `derived`, `state` | tier | force or declare placement; unsound placement is `X-311` (Ch. 57) |
| `@fresh(within: duration)` | `derived`, streamed reads | window | checked against the tier's declared propagation bound (`X-318`) (Ch. 59) |
| `@capability` | descriptor module only | `scope`, `grant_source`, `ops`, `attenuation`, `audit` | introduces a capability nominal (Ch. 55) |
| `@nonmonotone` | `aggregate` | — | full recompute with a declared budget (Ch. 57) |
| `@locales` | `catalogue` | locale list | declares the locale set that completeness is checked against (Ch. 59) |
| `@plural_rule(fn)` | `catalogue` | function | explicit plural-selection override, trusted and audited (Ch. 58) |
| `@keep` | `catalogue` entry | — | silences the unused-key diagnostic (Ch. 58) |
| `@additive` | declaration | — | issued by the compiler, never written: marks a removal or change as additive-compatible (Ch. 57) |

---

## C.2 Attributes and declaration keys added in editions 4–12

Six annotations and four declaration keys, all of them closed-set members under the append-only rule.

| Attribute | Applies to | Parameters | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `@budget(size: field)` | `fn` (validators) | the size-carrying parameter | the static cost bound is computed from the declared size rather than being a constant; the fuel counter may be lower, never higher (S11) | v5.0 |
| `@checkpoint_floor(n)` | `struct`, `type`, `store` | checkpoint index | the key-event log is promised never to be truncated below `n`; a store that cannot honour it refuses the write (`X-820`) | v7.0 |
| `@authority(root, max_depth, quorum, revocable)` | `@capability` descriptor | root nominal, depth ≤ 3, m-of-n, flag | pins the descriptor chain's origin, bounds its depth, requires a quorum for root rotation (S14) | v8.0 |
| `@edge_disclosure { labels, tiers, review }` | product manifest | label list, tier list, review date | the product-level permission for a declassification outside the origin (`C-510`) | v9.0 |
| `@pinned_until(date)` | field or value | date | an individual value's pin expires on this date, independent of its class bound (S15) | v10.0 |
| `@evidence(class)` | emitted only | `proven`, `validated`, `assumed` | written by the compiler into the package's evidence ledger; never written by hand (S16, `X-840`) | v11.0 |

And the declaration keys, which are product or manifest syntax rather than attributes:

| Key | Where | Values | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `limits:` | product | `default`, per-type maxima | supplies the size index for boundary types that do not declare one | v5.0 |
| `canon_version:` | manifest | integer | the canonical form the fingerprints were computed under; comparisons across versions are refused (`C-501`) | v6.0 |
| `staleness:` | product | `identity`, `revocation`, `contract` → duration | the declared age bound per evidence class; default `0` (S15) | v10.0 |
| `on_stale:` | product | per class → `refuse` / `read_only` / `degrade(feature)` | what happens when evidence is too old; `degrade` targets are cycle-checked (`X-830`) | v10.0 |

## C.3 Policy keys added in editions 13–22

The second decade adds no attribute. What it adds is *policy*: declarations of a deployment's stance, marked `policy:` and admissible only under gate clause G1b, which requires that a key change what a build claims rather than what a program means.

| Key | Where | Values | Effect | Release |
| :--- | :--- | :--- | :--- | :--- |
| `gate:` | manifest | a gate record (O.1's five fields) | makes the release auditable; a package without one is refused (`P-119`) | v13.0 |
| `incompat_budget:` | product | percentage | the false-incompatible rate a release may carry, **measured** over the corpus (`C-504`); inapplicable below twenty pairs (`C-506`) | v14.0 |
| `contract_corpus:` | product | `own`, `std/contracts/corpus`, both | the population the rate is measured against | v14.0 |
| `retain:` | product | per class → duration | the writer's retention commitment for checkpoint proofs and revocation lists; a window shorter than a declared floor fails the build (`X-823`) | v15.0 |
| `offline_max:` | product | duration | the longest a client may run without reaching a revocation point; with `staleness.revocation` it computes the window that bounds every descriptor's `expires` (`X-815`) | v17.0 |
| `reverify:` | product | `none` (default), `boundary` | enables boundary re-verification; results keyed by canonical surface (`X-842`, `X-843`) | v19.0 |
| *(removed)* `on_stale.identity: degrade` | — | — | **withdrawn** (`T-641`): the identity class permits `refuse` and `read_only` only (R16) | v18.0 |

---

# Appendix D. Capability reference

## D.1 The closed set

| Capability | Operations (representative) | Targets | Denial error |
| :--- | :--- | :--- | :--- |
| `Clock` | `now()`, `monotonic()`, `sleep(d)`, `after(d)`, `timer(interval)` | all | `CapabilityDenied` |
| `Random` | `bytes(n)`, `range(lo, hi)`, `pick(list)`, `shuffle(list)`, `seeded(seed)` | all | `CapabilityDenied` |
| `Net` | `get`, `post`, `subscribe`, `send`, `open(session)`, `scoped(hosts)`, `deny`, `mock`, `record`, `replay`, `rate(n/s)` | client, edge, server | `CapabilityDenied` / `NetError.Offline` |
| `Storage` | `read`, `write`, `delete`, `list`, `transaction`, `durable`, `ephemeral(quota)`, `scoped(path)` | client, server | `StorageError.*` |
| `Clipboard` | `read()`, `write(text)`, `write(html)` | client | `CapabilityDenied` |
| `Camera` | `stream(constraints)`, `photo()`, `deny()` | client | `CapabilityDenied` |
| `Microphone` | `stream()`, `level()`, `deny()` | client | `CapabilityDenied` |
| `SpatialSensor` | `pose()`, `depth()`, `planes()`, `mesh()` | client (XR) | `CapabilityUnavailable` |
| `Haptics` | `pulse(pattern)`, `deny()` | client | `CapabilityDenied` |
| `Gpu` | `adapter()`, `buffer(bytes)`, `dispatch(fn)`, `required(limits)` | client, server | `CapabilityUnavailable` |
| `Npu` | `local(model)`, `remote(provider, max_classification)`, `stub(out)`, `deny()` | client, edge, server | `InferenceError.Unavailable` |
| `Identity` | `new_key()`, `sign`, `verify`, `session(principal)`, `uid.new<T>()`, `delegate` | client, server, production | `CapabilityDenied` |
| `Audit` | `append(record)`, `query`, `verify_chain()` | server, production | `CapabilityDenied` |
| `Files` | `read`, `write`, `list`, `watch`, `scoped(dir)` | desktop, server | `IoError.*` |
| `Process` | `spawn`, `exec`, `env`, `scoped(user)` | server, desktop | `CapabilityDenied` |
| `Deploy` | `publish(artifact)`, `rollout(policy)`, `rollback(seq)`, `gate(feature)` | production only | `CapabilityDenied` |

Handlers, uniformly available: `deny()`, `mock(...)`, `record(...)`, `replay(...)`, `rate(...)`, `trace(...)`, `ephemeral(...)`, `scoped(...)`, and a narrowed implementation via `attenuate(...)` / `delegate(to: did)`. Monotonic narrowing is enforced (Ch. 20, §20.2).

---

## D.2 Descriptor-defined capabilities (edition 3)

The table above is the *closed* set: every capability the language itself provides. Edition 3 adds a controlled way for a platform to introduce a resource class the language did not anticipate, without re-creating ambient authority. The mechanism is a signed descriptor:

```bs
@capability Hsio
    scope: host "vendor.example.com/hsio-v2"
    grant_source: OsGrant(entitlement: "com.vendor.hsio")
    ops: [open, configure, close]
    attenuation: [rate, ttl, recipient]
    audit: grant, deny, revoke
```

| Rule | Requirement | Enforced by |
| :--- | :--- | :--- |
| Who may declare | only a descriptor module distributed with the toolchain | `C-311` if an application declares a nominal |
| Where authority comes from | `OsGrant`, `OperatorGrant`, or `ProxyOf(existing)`, always explicit | `C-312` when absent; there is no ambient form |
| Narrowing | applications may attenuate and may declare facades | `C-313` on a widening `ProxyOf` chain |
| Trust | the descriptor digest must appear in the signed toolchain bundle | `C-314` at compile time, `X-441` at verification |
| Audit | `grant`, `deny`, `revoke` are recorded with the source | runtime, `Audit` capability |

A descriptor is the only place in the language where a new authority may be *named*, and it is deliberately the one place that requires a signature rather than a declaration. Everything an application can do with it — narrow, delegate, revoke, or wrap it in a facade — is already expressible with the handlers of Chapter 20.

---

# Appendix E. Units and dimensions

## E.1 Base dimensions

| Dimension | Canonical unit | Exponents |
| :--- | :--- | :--- |
| Length | `m` | L |
| Mass | `kg` | M |
| Time | `s` | T |
| Current | `A` | I |
| Temperature | `K` | Θ |
| Amount | `mol` | N |
| Luminosity | `cd` | J |
| Information | `byte` | B |
| Angle | `rad` | A |
| Currency | application-defined | C |

## E.2 Common units

| Quantity | Units | Factor to canonical |
| :--- | :--- | :--- |
| Length | `m` (canonical), `cm` 1/100, `mm` 1/1000, `km` 1000, `in` 127/5000, `ft` 381/1250, `yd` 1143/1250, `mi` 201168/125 | exact rationals |
| Mass | `kg`, `g` 1/1000, `mg` 1e-6, `t` 1000, `lb` 45359237/1e8, `oz` 45359237/1.6e9 | exact |
| Time | `s`, `ms` 1/1000, `µs` 1e-6, `ns` 1e-9, `min` 60, `h` 3600, `d` 86400 | exact |
| Angle | `rad`, `deg` π/180, `turn` 2π, `grad` π/200 | exact × π |
| Frequency | `hz` = 1/s, `khz`, `mhz`, `ghz` | |
| Derived | `m/s`, `m/s^2`, `m^2`, `m^3`, `kg*m/s^2` (N), `kg*m^2/s^2` (J), `kg/(m*s^2)` (Pa), `J/s` (W), `A*s` (C), `J/C` (V) | dimension algebra |
| Information | `byte`, `kb` 1000, `kib` 1024, `mb`, `mib`, `gb`, `gib` | exact |
| Currency | application-defined; `usd`, `eur`, … | no implicit cross-currency |
| Screen | `px` = 1/96 in, `rem` = 16 px (context), `vw` = 1vw, `vh`, `fr`, `%` | layout contexts only |

## E.3 Unit rules

- `+`, `-`, `%`, comparisons require the same dimension.
- `*`, `/` compose dimensions; `^n` scales exponents by `n` (rational).
- `sqrt` halves exponents; permitted even when non-integral.
- Transcendental functions require angle or dimensionless input.
- Implicit conversion only for exact factors within one dimension.
- Currency has **no** implicit conversion; conversion requires an explicit rate with a timestamp.
- Erased at runtime; the dimension lives in the type (Ch. 12, §12.7).

---

# Appendix F. Diagnostic catalog

Every diagnostic has a stable identifier of the form *family-letter*, hyphen, three digits. The letter names the class of rule, never the subsystem that happens to implement it, because implementations reorganise and identifiers must not. An identifier is retired, never reused; a renumbered rule keeps its identifier.

This catalog lists every identifier the book names. An implementation's full catalog is larger — the conformance suite (§53.6) is the normative surface, and Appendix F is its index.

| Family | Class of rule | Example |
| :--- | :--- | :--- |
| `P` | lexical structure and layout | indentation does not match a block |
| `N` | names, modules, visibility | ambiguous import |
| `T` | types, refinements, proofs | unit mismatch |
| `O` | ownership, borrowing, linearity | use after move |
| `L` | lenses and binding stability | lens cost class changed |
| `E` | effects and authority | missing capability in `uses` |
| `C` | capability descriptors (edition 3) | nominal declared outside a descriptor |
| `F` | information flow: confidentiality and integrity | secret to a public sink |
| `I` | identity and key history (edition 3) | key-event chain too long |
| `R` | reactivity and relations | cycle among `derived` values |
| `S` | sessions and protocols | protocol outside the checked fragment |
| `V` | view construction and keying | missing `key=` |
| `A` | accessibility | missing accessible name |
| `G` | catalogues, locales, collation (edition 3) | plural category missing |
| `X` | placement, manifest, artifact verification | server-only capability reachable from a client |
| `K` | cost and performance budgets | artifact over its size budget |

## F.1 Lexical, names, types, ownership

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `P-101` | indentation does not match any enclosing block | error | 5 |
| `P-102` | tab in indentation | error | 5 |
| `P-103` | declaration is not allowed in a `view:` facet | error | 31 |
| `N-201` | `import` shadows a local declaration | error | 6 |
| `N-202` | ambiguous name from two imports; alias one | error | 6 |
| `T-214` | unit mismatch in operator | error | 12 |
| `T-241` | refinement not proved and no validator possible (non-boundary) | error | 14 |
| `T-260` | non-exhaustive match; unmatched: `Shape.Cylinder(_, _)` | error | 8 |
| `T-262` | `default:` on a closed enum absorbs future variants | warning | 8 |
| `T-271` | `i64` → `f64` loses precision; convert explicitly | error | 11 |
| `T-471` | relational refinement uses an atom outside the difference-logic fragment | error | 56 |
| `T-472` | relational refinement cannot be satisfied; witness cycle reported | error | 56 |
| `T-509` | `@verify(strict)` scope: obligation would become a validator | error | 56 |
| `O-301` | linear value not consumed on this path | error | 16 |
| `O-311` | cannot derive `Eq` for a type containing `f32`; use `@eq_approx` | error | 13 |
| `O-312` | cannot derive `Debug` for a type containing `Secret<T>` | error | 17 |
| `O-320` | two overlapping mutable paths into the same table | error | 15 |
| `L-104` | lens cost class changed (O(1) → O(n)) | warning | 15 |
| `L-211` | binding to an unstable lens | error | 15 |

## F.2 Authority, capabilities, and flow

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `E-401` | missing capability `Net` in `uses` row | error | 19 |
| `E-402` | handler widens authority: child requests more than parent grants | error | 20 |
| `E-403` | capability revoked at use site | runtime | 20 |
| `E-404` | validator performs an effect; a boundary check must be pure | error | 56 |
| `C-311` | capability nominal declared outside a descriptor module | error | 55 |
| `C-312` | capability descriptor has no `grant_source` | error | 55 |
| `C-313` | `ProxyOf` chain widens its source capability | error | 55 |
| `C-314` | descriptor digest is not in the signed toolchain bundle | error | 55 |
| `F-501` | `Secret<T>` flows into a public sink (`log`) | error | 17 |
| `F-502` | declassification requires `Audit` | error | 17 |
| `F-503` | joined value loses integrity: `Validated` and `Untrusted` reach a `Validated` sink | error | 55 |
| `F-504` | wrong direction: `declassify` lowers confidentiality, `attest` raises integrity | error | 55 |
| `F-505` | integrity promotion by an unregistered sanitizer | error | 55 |
| `I-207` | key-event chain exceeds `max_events`; resolution refused | error | 55 |

## F.3 Reactivity, relations, sessions

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `R-601` | cycle among `derived` values | error | 24 |
| `R-602` | `derived` body performs an effect | error | 24 |
| `R-603` | high-frequency store writes in a frame handler | warning | 50 |
| `R-604` | recursive non-monotone aggregate requested with incremental maintenance | error | 57 |
| `R-605` | aggregate exceeded its declared budget; fell back to full recompute | warning | 57 |
| `S-604` | session outside `regular-tree-v1` in a `strict` product | error | 57 |
| `S-701` | message sent to a role the protocol does not address | error | 38 |
| `S-702` | protocol outside the deadlock-free fragment | warning | 38 |

## F.4 View, accessibility, catalogues

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `V-301` | `key=` required: loop body contains stateful content | error | 32 |
| `A-101` | interactive element lacks an accessible name | error | 32 |
| `A-102` | input lacks an associated label | error | 32 |
| `A-103` | image lacks `alt`; decorative images need `alt: ""` explicitly | error | 32 |
| `A-104` | heading levels skipped within a section | error | 32 |
| `A-105` | interactive element nested inside another interactive element | error | 32 |
| `A-106` | form field set lacks `fieldset`/`legend` or an explicit group label | error | 32 |
| `A-107` | focus order deviates from document order without `@focus_order` | warning | 32 |
| `A-108` | `dialog` does not declare modality and focus restoration | error | 32 |
| `A-109` | surface content not exposed to the accessibility tree | error | 33 |
| `A-110` | contrast below declared target (7.1:1 of 4.5:1 required) | error | 34 |
| `A-111` | `markup` from an untrusted source without sanitization | error | 32 |
| `A-112` | no keyboard path to an interactive surface | error | 33 |
| `A-201` | region lacks a landmark role | warning | 32 |
| `A-202` | text smaller than the declared minimum scale | warning | 34 |
| `A-203` | motion rule lacks a reduced-motion variant | warning | 34 |
| `A-204` | control state conveyed only by colour | error | 34 |
| `A-205` | animation longer than the declared budget without a reduced-motion path | warning | 34 |
| `G-210` | catalogue is missing a plural category the locale requires | error | 58 |
| `G-211` | catalogue placeholder type does not match the declaration | error | 58 |
| `G-212` | plural category is unreachable in every declared locale | warning | 58 |
| `G-213` | `str` ordering without an explicit `Collation` | error | 58 |

## F.5 Placement, artifacts, cost

| ID | Message | Class | Chapter |
| :--- | :--- | :--- | :--- |
| `X-311` | `@tier` placement is unsound: an input is unavailable or secret-labelled | error | 57 |
| `X-318` | `@fresh(within:)` stronger than the tier's declared propagation bound | error | 57 |
| `X-441` | capability descriptor not in the signed toolchain bundle | verify | 55 |
| `X-442` | verification exemption present in code but absent from the manifest | verify | 56 |
| `X-801` | definition needs server-only capability `Storage(durable)` but is client-reachable | error | 41 |
| `X-802` | `offline: full` with a `strong`-consistency store | error | 46 |
| `X-803` | manifest permission set grew relative to the previous release | review | 46 |
| `X-804` | taint: server-only data reachable from a client output path | error | 46 |
| `X-805` | no compatible artifact for the client's contract fingerprint; compat shell served | runtime | 57 |
| `X-806` | client sequence below `downgrade_floor`; activation refused | runtime | 57 |
| `K-301` | high-frequency store writes in a frame handler | warning | 50 |
| `K-401` | initial client artifact exceeds the declared budget | warning | 50 |
| `K-402` | derivation degraded from `incremental` to `full` | warning | 24 |
| `K-503` | validator exceeded its declared cost budget; returns `BudgetExceeded` | runtime | 56 |

## F.6 What edition 3 adds

The third-edition proposals in Part XI introduce the `C`, `G` and `I` families and extend `T`, `F`, `R`, `S`, `X` and `K`:

| Proposal | New identifiers |
| :--- | :--- |
| P1 tier-pinned epochs | `X-311`, `X-318` |
| P2 contract fingerprints | `X-805`, `X-806` |
| P3 difference-logic relations | `T-471`, `T-472` |
| P4 integrity axis | `F-503`, `F-504`, `F-505` |
| P5 capability descriptors | `C-311`, `C-312`, `C-313`, `C-314`, `X-441` |
| P6 key event logs | `I-207` |
| P8 monotone aggregates | `R-604`, `R-605` |
| P9 typed catalogues | `G-210`, `G-211`, `G-212`, `G-213` |
| P10 `@verify` and the trust ledger | `T-509`, `X-442` |
| P11 protocol fragments | `S-604` |
| P12 enforced validator cost | `E-404`, `K-503` |

Two identifier changes were made while completing this catalog, because the same rule had been given two prefixes: `L-207` → `O-320` (overlapping mutable paths) and `L-301` → `O-301` (linear value not consumed). The ownership class is `O`; `L` is reserved for lenses.

---

## F.7 What editions 4–12 add

Twenty-five diagnostics in ten editions, all inside existing families (P, T, L, C, X, K) — no new family, which is the evidence that the append-only discipline held.

| Code | Message | Class | Release |
| :--- | :--- | :--- | :--- |
| `L-104` | leading token pair is ambiguous within a context class | grammar-build error | 4 |
| `L-105` | a declaration's discriminating token appears after a line break | formatter error | 4 |
| `T-617` | boundary type has no finite size | error | 5 |
| `T-618` | cost expression refers to a size not in scope | error | 5 |
| `K-504` | declared size is below the maximum observed in fixtures | warning | 5 |
| `C-501` | fingerprint comparison across `canon_version`s | error | 6 |
| `C-502` | canonical form recomputed by the receiver differs from the sender's digest | error (security) | 6 |
| `C-503` | store fingerprints not attributable to a `canon_version`; migration refused | error | 6, restated 12 |
| `X-820` | declared checkpoint floor cannot be honoured by this store | error | 7 |
| `X-821` | checkpoint floor outlives the store's history limit | error | 7 |
| `X-822` | a pin establishes a checkpoint later than the value's own issue date | warning | 7 |
| `X-810` | capability descriptor chain does not verify to a pinned root | error | 8 |
| `X-811` | capability descriptor expired | error | 8 |
| `X-812` | revocation point unreachable and the class bound is strict | error | 8 |
| `X-813` | root-rotation quorum transition is missing a signature | error | 8 |
| `C-510` | tier declassification without an `@edge_disclosure` policy | error | 9 |
| `C-511` | promotion across the trust axis without a registered sanitizer | error | 9 |
| `X-814` | `@edge_disclosure` names a label the edge's handlers cannot produce | error | 9 |
| `T-640` | a remote check cannot be attributed to an evidence class | error | 10 |
| `X-830` | an `on_stale.degrade` target depends on the stale class | error | 10 |
| `K-505` | declared staleness bound is longer than the observed refresh interval | warning | 10 |
| `X-840` | manifest claims an evidence class the ledger cannot support | error | 11 |
| `X-841` | a composition's evidence class computes lower than the manifest declares | error | 11 |
| `P-118` | package carries no evidence ledger; activation refused | runtime refusal | 11 |

---

## F.8 What editions 13–22 add

Sixteen diagnostics, no new family — the second decade's release conditions, its measurements and its governance refusals.

| Code | Message | Class | Release |
| :--- | :--- | :--- | :--- |
| `P-119` | package carries no gate record | error | 13 |
| `C-504` | false-incompatible rate exceeds the declared budget | error | 14 |
| `C-506` | contract corpus too small to yield a rate | error | 14 |
| `X-823` | retention window is shorter than a declared checkpoint floor | error | 15 |
| `X-824` | a pinned value is written by a package with no retention commitment | error | 15 |
| `C-505` | decoder can yield a partial value (conformance) | conformance failure | 16 |
| `X-815` | descriptor `expires` lies outside `revocation bound + offline_max` | error | 17 |
| `X-816` | activation cannot establish the revocation window from signed material | error | 17 |
| `K-506` | implied reissue interval is shorter than the observed one | warning | 17 |
| `T-641` | `on_stale.identity: degrade` is not an admissible value | error | 18 |
| `T-642` | a withholding refusal has no declared notice surface | error | 18 |
| `X-842` | composition re-verification cache miss; class joined conservatively | warning | 19 |
| `X-843` | re-verification cache key is not a canonical surface | error | 19 |
| `P-120` | manifest claims a guarantee whose covering test class is not in the profile | error | 20 |
| `X-850` | conformance profile incomplete for the claims made | error | 21 |
| `X-851` | oracle and implementation disagree; the specification is at fault (I4) | error | 21 |

---

# Appendix G. Edition delta: first edition → product → third

## G.1 Additions

| Area | Added in the product edition |
| :--- | :--- |
| Principle | spec §1.7 server-produced product model; invariant 13 (server-produced delivery), invariant 14 (execution follows responsibility) |
| Language | `product` declaration; `service` declaration (spec §2.6) |
| Standard library | `std/product`, `std/deploy` (§11) |
| Compiler | partition step into client/server/worker/edge (§13.1 step 8) |
| Runtime | split into client and server responsibilities (§13.2); artifact verification, manifest, symbol manifest |
| New chapters | §12 product production, packaging, and distribution (fourteen subsections); §12.6 build integrity and production security |
| Diagnostics | `X-###` placement/manifest class |
| Example | the case study gains the service, the product declaration, and the client snippet's partition notes |

## G.2 Modifications (same text, sharpened)

| Topic | First edition | Product edition |
| :--- | :--- | :--- |
| Web platform | "the web is a first-class platform" | plus: production output is built centrally, not per device |
| Unused code elimination | "removes unused code when safe" | plus: per-target reachability and partition-safety conditions |
| Offline | service-worker caching | plus: delivered package caching, and "must not silently apply an incompatible update to local data" |
| Hydration | selective | plus: explicitly distinguished from the production build |
| Secrets | not shipped to clients | plus: enforced by taint analysis and manifest checks |
| Signing | not mentioned | required (`integrity: signed`) |
| Version negotiation | structural data compatibility | plus: code + contract compatibility and a declared server compatibility window |

## G.3 Nothing removed in the second edition

No construct, rule, invariant, or claim from the first edition is withdrawn. The product edition is a superset in the strict sense: every first-edition program that is well-typed remains well-typed, and every first-edition guarantee remains in force. The single *behavioral* change is that a client no longer compiles source by default, which is a build-model change rather than a language change — and it is the change Chapter 2 argues was necessary.


## G.4 Second edition → third edition

Edition 3 is the delta proposed in Part XI and recorded in Appendix M. Its status is *accepted for edition 3*; the normative text now lives in this appendix set rather than in prose.

| Area | Change | Class | Normative text |
| :--- | :--- | :--- | :--- |
| Placement | tier lattice `client < edge < origin`; `state … at tier`; `@tier`; epoch vectors; `@fresh`; `streamed T` | A | §57.1, A.10, C |
| Manifest | `contract_fingerprint`, `downgrade_floor`, negotiation, compat shell | M | §57.2, G.4 |
| Refinements | relational atoms in `where`, restricted to difference logic; witness diagnostics | A | §56.1, A.2, F |
| Flow | integrity as a second axis; directional `declassify`/`attest`; validation-as-promotion | M | §55.3, A.5, A.10, C, F |
| Authority | capability descriptors; `OsGrant`/`OperatorGrant`/`ProxyOf`; verifier rule | A | §55.1, D.2, A.10, F |
| Identity | key event log with pre-rotation; `Pinned<Principal>`; checkpoints; `max_events` | M | §55.2, F |
| Relations | monotone aggregates with DRed support index; `@nonmonotone` fallback | A/M | §57.3, A.10, F |
| Protocols | fragment `regular-tree-v1`; per-session verdict; strict products refuse `unchecked` | A | §57.4, F |
| i18n | typed catalogues; CLDR completeness; `Collation` required for ordering; bidi isolates | M | Chapter 58, A.10, C, F |
| Verification | `@verify` (both modes); per-function trust ledger in the artifact | A | §56.3, C, F |
| Cost | validator cost algebra, static bound, fuel counter, `BudgetExceeded` | A/M | §56.4, A.10, F |
| Guarantees | S5′, S6′ (narrowed), S7′, S8′, S9′; new S11 (cost), S12 (verification attribution) | — | §59.3 |
| Invariants | unchanged; no invariant is weakened | — | §59.5 |

Two things are *not* in this delta, deliberately: specialization (`Q7`, deferred with its closing condition in §56.2) and arithmetic beyond difference logic (`R3`, refused in §56.1).

---

## G.5 Third edition → twelfth edition

Ten releases, one ladder. The full register is Appendix N.1; this is the delta at the granularity G.4 uses.

| Area | Change | Class | Releases | Normative text |
| :--- | :--- | :--- | :--- | :--- |
| Grammar | leading-token injectivity law; discriminating tokens printed on the declaration line | A | 4 | A.11, B.1 |
| Types | `Size` index; finite boundary types; `cost:` over declared sizes; `@budget(size)`; `limits:` | A + M | 5 | A.11, C.2, F.7 |
| Identity | canonical form K1–K6; `canon_version`; cross-version comparison refused (S13) | M | 6 | A.11, C.2, F.7 |
| Contracts | `Pinned<Principal>` mandatory in stored contracts; checkpoints, proofs, floors, truncation rules | M | 7 | A.11, C.2, F.7 |
| Authority | `@authority`; descriptor chains to pinned roots; depth bound; quorum rotation; revocation points (S14) | A + M | 8 | A.11, C.2, D.2, F.7 |
| Privacy | `declassify at tier`; `Saw(at:)`; `@edge_disclosure`; no laundering across the trust axis | A | 9 | A.11, C.2, F.7 |
| Freshness | `staleness:` and `on_stale:`; `@pinned_until`; attributed `Stale` refusals (S15) | A + M | 10 | A.11, C.2, F.7 |
| Delivery | `package` replaces `artifact` as the shipped unit; evidence ledger; composition joins downward (S16); invariant 15 | A + M | 11 | A.11, C.2, N.2, N.3 |
| Governance | moratorium (R11) with a written exit condition; `bs audit --to edition 12` | N | 12 | §63.3, §64.5 |
| Ledger | guarantees 12 → 16, refusals 4 → 11, open questions 18 → 24 | — | 3–12 | §63.4 |

Nothing is removed across these ten releases, which is the third time this appendix has been able to say that (G.3, G.4, now G.5). The two behaviours that change — a boundary type must be finitely sized, and aged evidence is refused — are *migrations* with tools, not withdrawals: every program that compiled at edition 3 compiles at edition 12 once the tool writes the maxima and the zero bounds into it.

---

## G.6 Twelfth edition → twenty-second edition

| Area | Change | Class | Releases | Normative text |
| :--- | :--- | :--- | :--- | :--- |
| Governance | the gate (G1a–G1e) replaces the plain moratorium; every release carries a record | A | 13 | §65.2, O.1 |
| Canonical identity | semantic canonicalisation refused; false-incompatible rate measured against a corpus | A | 14 | §66.1, C.3, F.8 |
| Contracts | retention of checkpoint proofs becomes the writer's recorded obligation | M | 15 | §66.2, C.3 |
| Boundaries | a bounded decode is atomic; no lenient or partial decode exists | A | 16 | §66.3 |
| Authority | revocation bounded by expiry, computed at activation | A | 17 | §67.1, C.3 |
| Freshness | identity staleness loses `degrade`; refusals carry a notice obligation | M | 18 | §67.2 |
| Evidence | compositions may be re-verified at their boundary; S16 qualified | A | 19 | §67.3 |
| Conformance | ten test classes with witnesses; the 18-class negative corpus; three profiles | A | 20 | §68, O.3, O.4 |
| Oracle | the reference interpreter specified as an oracle with limited authority; independence defined (I1–I4) | A | 21 | §69.1 |
| Gate | P13 (`@witness`) refused; the moratorium holds | N | 22 | §69.2, R17 |

Nothing is added to the surface across these ten releases — no construct, no annotation, no guarantee, no diagnostic family. Two guarantees are qualified (S13, S16), two strengthened (S14, S15), six questions are closed and three opened. This is the first delta in the appendix that adds nothing and can still be called a decade.

---

# Appendix H. Glossary

| Term | Meaning |
| :--- | :--- |
| **artifact** | a built output (client package, wasm module, server bundle, manifest) |
| **attenuation** | deriving a strictly weaker capability from a stronger one |
| **behavior** | reusable interaction logic attachable to a view node |
| **boundary** | a point where data crosses a trust or type domain; forces validation |
| **capability** | a value whose possession confers authority |
| **canonical form** | the single serialized representation of a value |
| **causal consistency** | ordering that preserves happens-before across replicas |
| **CRDT** | conflict-free replicated data type with a defined merge |
| **derived** | memoized pure value computed from other reactive values |
| **declassification** | audited, scoped, time-bounded release of labelled data |
| **dimension** | exponent vector over base dimensions |
| **effect row** | the set of capabilities a function requires |
| **elaboration** | the process of turning surface syntax into typed core |
| **fingerprint** | hash of a type's structural description |
| **facet** | one of `logic:`, `view:`, `style:` within a component |
| **glitch freedom** | no observer sees a mixture of pre- and post-commit state |
| **handler** | a value that supplies capabilities to a scope |
| **lens** | a compiler-tracked path to one value |
| **linear** | must be consumed exactly once |
| **manifest** | the signed description of a product artifact |
| **mixin** | parameterized presentation rules |
| **noninterference** | property that low-labelled outputs do not depend on high-labelled inputs |
| **placement** | which target (client/server/edge) a definition executes on |
| **presence** | ephemeral, rate-limited, non-durable shared state |
| **product** | the declared deliverable: client entry, services, delivery policy |
| **projection** | deriving a role's endpoint API from a global session type |
| **reduction** | a store's operation log for undo/replay |
| **refinement** | a base type plus a predicate |
| **relation** | a Datalog-style derived set over application data |
| **replay** | deterministic re-execution from recorded external inputs |
| **room** | a named replication domain |
| **service** | server-placed typed operations, not shipped to clients |
| **session type** | a protocol description checked for safety properties |
| **store** | structured, transactional, optionally durable/replicated data |
| **stratification** | the ordering condition making recursive rules well-defined |
| **structural description** | order-normalized summary of a type's shape |
| **typestate** | a value whose type changes as it progresses |
| **transaction** | the atomic unit of reactive state change |
| **uid** | a typed 128-bit cryptographically random identifier |
| **validator** | generated runtime check for a refinement at a boundary |

---

# Appendix I. Bibliography and further reading

## I.1 Type systems and verification

- Luis Damas, Robin Milner. *Principal type-schemes for functional programs.* POPL 1982. — Algorithm W and the basis for inference.
- Benjamin Pierce. *Types and Programming Languages.* MIT Press, 2002. — Reference for the core calculus underlying Chapter 10.
- Benjamin Pierce (ed.). *Advanced Topics in Types and Programming Languages.* MIT Press, 2004.
- Patrick Rondon, Ming Kawaguchi, Ranjit Jhala. *Liquid Types.* PLDI 2008. — The refinement-type architecture of Chapter 14.
- Ranjit Jhala, Niki Vazou. *Refinement Types: A Tutorial.* 2021.
- Andrew Kennedy. *Types for Units-of-Measure: Theory and Practice.* CEFP 2009; *Relational parametricity and units of measure.* POPL 1997. — The dimensional type discipline of Chapter 12.
- Robert Harper. *Practical Foundations for Programming Languages.* 2nd ed., CUP, 2016.
- Xavier Leroy. *Formal verification of a realistic compiler.* CACM 2009. — CompCert; the standard for compiler correctness arguments (Chapter 53).
- Luc Maranget. *Warnings for pattern matching.* JFP 2007. — Usefulness checking and witness reporting (Chapter 8).

## I.2 Ownership, effects, and linearity

- Nicholas Matsakis, Felix Klock. *The Rust Borrow Checker: Non-Lexical Lifetimes.* 2017–2021; and the *Polonius* formulation.
- Philip Wadler. *Linear Types Can Change the World!* 1990.
- Jean-Yves Girard. *Linear logic.* 1987.
- Daan Leijen. *Koka: Programming with Row-Polymorphic Effect Types.* 2014; *Type Directed Compilation of Row-Typed Algebraic Effects.* POPL 2017.
- Andrej Bauer, Matija Pretnar. *An Effect System for Algebraic Effects and Handlers.* 2015.
- Sam Lindley, Conor McBride, Craig McLaughlin. *Do be do be do.* (Frank.) 2017.
- John C. Reynolds. *Separation logic: a logic for shared mutable data structures.* LICS 2002.

## I.3 Information flow and security

- Dorothy Denning. *A lattice model of secure information flow.* CACM 1976.
- Andrew Myers. *JFlow/Jif: practical mostly-static information flow control.* POPL 1999.
- Andrei Sabelfeld, Andrew Myers. *Language-based information-flow security.* IEEE JSAC 2003.
- Dennis & Van Horn. *Programming semantics for multiprogrammed computations.* CACM 1966. — Capabilities.
- Mark Miller. *Robust Composition: Towards a Unified Approach to Access Control and Concurrency Control.* PhD thesis, 2006. — Object-capability model (Chapter 20).
- Torben P. Pedersen. *Non-Interactive and Information-Theoretic Secure Verifiable Secret Sharing.* CRYPTO 1991. — The commitment scheme used in the sealed-bid example (Chapter 16).
- Carl Ellison et al. *SPKI Certificate Theory.* RFC 2693, 1999; Ronald Rivest, Butler Lampson. *SDSI — A Simple Distributed Security Infrastructure.* 1996. — The delegation-certificate lineage named in Chapter 20.
- Birgisson et al. *Macaroons: Cookies with Contextual Caveats.* NDSS 2014. — Attenuation tokens.
- Biswas, Sorniotti et al. *Biscuit: offline attenuation.* 2023.
- NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA), August 2024; NIST IR 8547 (transition guidance, draft); NSA CNSA 2.0; EU NIS Cooperation Group PQC roadmap (June 2025); UK NCSC PQC migration timelines (March 2025). — Chapter 21's algorithm-agility rationale and the 2030/2035 deadlines.
- SLSA (Supply-chain Levels for Software Artifacts); in-toto attestations; Sigstore; The Update Framework (TUF). — Chapter 46.

## I.4 Distribution and data

- Marc Shapiro et al. *Conflict-free Replicated Data Types.* SSS 2011; *A comprehensive study of CRDTs.* INRIA RR-7687, 2011.
- Paulo Almeida, Carlos Baquero, Victor Fonte. *Delta State Replicated Data Types.* 2018.
- Martin Kleppmann, Alastair Beresford. *A Conflict-Free Replicated JSON Datatype.* 2017.
- Martin Kleppmann et al. *Local-first software: you own your data, in spite of the cloud.* Onward! 2019.
- Leslie Lamport. *Time, clocks, and the ordering of events in a distributed system.* CACM 1978.
- Kulkarni et al. *Logical Physical Clocks (HLC).* 2014.
- Leslie Lamport. *The Part-Time Parliament* (Paxos), 1998; Ongaro & Ousterhout, *Raft*, 2014.
- Pat Helland. *Immutability Changes Everything*; *Data on the Outside versus Data on the Inside.* CIDR 2005.
- Avro schema resolution and protobuf field-number evolution. — Practical baselines for Chapter 37.

## I.5 Protocols and queries

- Kohei Honda, Vasco Vasconcelos, Makoto Kubo. *Language primitives and type discipline for structured communication-based programming.* ESOP 1998.
- Nobuko Yoshida, Vasco Vasconcelos (eds.). *Session types* literature; Philip Wadler. *Propositions as Sessions.* ICFP 2012.
- Marco Carbone et al. *Multiparty Asynchronous Session Types.* POPL 2008. — Global protocols and projection (Chapter 38).
- Serge Abiteboul, Richard Hull, Victor Vianu. *Foundations of Databases.* 1995. — Datalog semantics and stratification.
- Frank McSherry et al. *Differential Dataflow.* CIDR 2013. — Incremental view maintenance (Chapter 39).

## I.6 Reactivity and UI

- Umut Acar. *Self-Adjusting Computation.* PhD thesis, CMU, 2005.
- Acar, Blelloch, Harper. *Adaptive functional programming.* POPL 2002.
- Adam Haile / *S.js*; Ryan Carniato / *Solid*; Rich Harris / *Svelte*; Evan You / *Vue reactivity* — engineering references for push-pull fine-grained reactivity (Chapter 23).
- Conal Elliott, Paul Hudak. *Functional Reactive Animation.* ICFP 1997.
- Elm architecture (Evan Czaplicki). *Asynchronous functional reactive programming for GUIs.* PLDI 2013.
- W3C. *Web Content Accessibility Guidelines 2.2*; *WAI-ARIA Authoring Practices*; *HTML Living Standard*; *CSS Grid*, *Container Queries*, *`:focus-visible`*. — Chapter 32's obligations.
- Adam Wiggins / Ink & Switch. *Local-first* essay series.

## I.7 Graphics, spatial, and heterogeneous compute

- Inigo Quilez. *Signed distance functions* and *smooth minimum* articles. — Chapter 33's SDF semantics.
- Akenine-Möller et al. *Real-Time Rendering.* 4th ed.
- W3C. *WebGPU Specification*; *WGSL Specification*; *WebXR Device API*; *WebNN (Candidate Recommendation, January 2026)*.
- WebGPU cross-browser availability in early 2026 and WebNN's flag-gated state (Chromium/Edge on Windows; positive Mozilla position; no Safari position) — implementation status assumed in Chapter 41.
- Baydin, Pearlmutter, Radul, Siskind. *Automatic Differentiation in Machine Learning: a Survey.* JMLR 2018. — Chapter 42.
- Griewank, Walther. *Evaluating Derivatives.* 2008. — Checkpointing, tape bounds, reverse-mode cost.

## I.8 AI in the application layer

- Willard & Louf. *Efficient Guided Generation for LLMs.* 2023. — Grammar-constrained decoding (Chapter 43).
- Geng et al. *Grammar-Constrained Decoding for Structured NLP Tasks.* 2023.
- OWASP. *Top 10 for LLM Applications* (prompt injection, insecure output handling). — Chapter 43, §43.7.
- Carlini et al. *Extracting Training Data from Large Language Models.* 2021. — Prompt/output label propagation rationale.

## I.9 Compilers, runtimes, and delivery

- Alfred Aho et al. *Compilers: Principles, Techniques, and Tools.* 2nd ed.
- Chris Lattner. *LLVM* architecture; *MLIR* — multi-level IRs (Chapter 44).
- Anders Hejlsberg et al. *The TypeScript compiler* — error-type recovery in practice.
- Salsa / rust-analyzer incremental computation model (Chapter 44, §44.6).
- WebAssembly Core Specification; WASI; *WebAssembly GC* proposal.
- The Update Framework (TUF) specification; Sigstore/Rekor transparency logs; reproducible-builds.org.
- NIST SP 800-218 (*Secure Software Development Framework*); SLSA v1.0.

## I.10 Prior unified languages (Chapter 1)

- Adam Chlipala. *Ur/Web: A Simple Model for Programming the Web.* POPL 2015; *Modular Development of Web Applications* (Ur/Web manual).
- Evan Czaplicki, Stephen Chong. *Asynchronous FRP for GUIs* (Elm). PLDI 2013.
- Paul Graunke et al. *Curl: a gentle slope language for the web.* 2007.
- Paul Chiusano / Unison: content-addressed code; *Unison documentation*.
- Dark (darklang) — deploy as a language primitive.
- Jonathan Edwards. *Subtext*; *Coherence* — on the readability of unified representations.

---

# Appendix J. Traceability: specification → book

This appendix exists so that a reader can verify coverage. Every numbered section of both published editions is listed against the chapters that document it in depth. Where the two editions differ, both are listed (E1 = web edition, E2 = product edition).

## J.1 First edition (web edition)

| Specification section | Documented in |
| :--- | :--- |
| Preface / thesis ("one coherent language") | Ch. 1 (§1.1–1.4), Ch. 3 |
| §1.1 One coherent programming model | Ch. 1, Ch. 3 (§3.2), Ch. 31 (§31.6) |
| §1.2 Readability before cleverness (5 rules) | Ch. 5 (layout, formatter), Ch. 7 (§7.1), Appendix A |
| §1.3 Correctness at the earliest useful point | Ch. 10 (§10.1), Ch. 14, Ch. 22, Ch. 53 (§53.1) |
| §1.4 The web is a first-class platform | Ch. 32, Ch. 45, Ch. 51 |
| spec §1.5 Progressive capability | Ch. 41 (§41.1, §41.7–41.8), Ch. 33 (§33.6) |
| spec §1.6 Explicit authority | Ch. 19, Ch. 20, Ch. 22 |
| §2.1 Modules and imports | Ch. 6 |
| §2.2 Declarations (12 forms) | Ch. 7 (full table), Ch. 9, Ch. 28–31 |
| §2.3 Attributes and event hooks | Ch. 7 (§7.10), Appendix C, Ch. 32 (§32.4) |
| §2.4 Inline and block forms | Ch. 9 (§9.4) |
| spec §2.5 Expressions and control flow | Ch. 8 |
| §3.1 Primitive and compound types | Ch. 11 |
| §3.2 Units of measure | Ch. 12, Appendix E |
| §3.3 Structs and enums | Ch. 13 |
| §3.4 Refinement types | Ch. 14 |
| §3.5 Ownership and mutable access; lenses | Ch. 15, Ch. 24 (§24.3) |
| §3.6 Identifiers and indexed tables | Ch. 18 |
| §3.7 Resource and linear types | Ch. 16 |
| §3.8 Information-flow types | Ch. 17 |
| §3.9 Errors and asynchronous work | Ch. 8 (§8.5), Ch. 26 |
| §4 Traits, behaviors, mixins, components (table) | Ch. 28–31 |
| §5.1–5.2 State categories; transactions | Ch. 7 (§7.3–7.7), Ch. 23 |
| §5.3 Lifecycle and cleanup | Ch. 25 |
| §5.4 History and replay | Ch. 27 |
| §6.1 Pure by default; standard capabilities | Ch. 19, Appendix D |
| §6.2 Capability handlers | Ch. 20 |
| §6.3 Identity and delegation | Ch. 21, Ch. 20 (§20.4) |
| §7.1 Local-first stores | Ch. 35 |
| §7.2 Replication and consistency; CRDTs | Ch. 36 |
| §7.3 Structural data compatibility | Ch. 37 |
| §7.4 Protocols as global sessions | Ch. 38 |
| §7.5 Declarative relations | Ch. 39, Ch. 24 (§24.2) |
| §7.6 Zero-knowledge computation | Ch. 40 |
| §8.1 Execution targets | Ch. 41 |
| §8.2 Differentiable programming | Ch. 42 |
| §8.3 Neural inference and structured AI | Ch. 43 |
| §9.1 Semantic web interface | Ch. 32 |
| §9.2 Two-dimensional graphics | Ch. 32 (§32.5), Ch. 33 |
| §9.3 Three-dimensional and spatial content | Ch. 33 |
| §9.4 Signed distance fields | Ch. 33 (§33.4) |
| §9.5 Local sub-views | Ch. 9 (§9.5) |
| §10.1 Design tokens | Ch. 34 (§34.1) |
| §10.2 Deterministic styling order | Ch. 34 (§34.2) |
| §10.3 Layout solvers | Ch. 34 (§34.4–34.5) |
| §11 Standard library areas | Ch. 48 |
| §11.1 Server rendering and streaming | Ch. 32 (§32.7) |
| §11.2 Routing and forms | Ch. 32 (§32.8) |
| §11.3 Workers and offline operation | Ch. 26 (§26.6), Ch. 35 |
| §12.1 Compiler responsibilities (8 steps) | Ch. 44 |
| §12.2 Runtime responsibilities | Ch. 45 |
| §12.3 Output targets | Ch. 45, Ch. 41 |
| §12.4 Diagnostics and tooling | Ch. 47, Appendix F |
| §13 Integrated example | Ch. 52 |
| §14 Permanent invariants (1–12) | Ch. 3 (one section per invariant) |

## J.2 Second edition (product edition)

The second edition contains the first edition's material with the additions below; where a section is *modified* rather than added, the modification is noted.

| Specification section | Status | Documented in |
| :--- | :--- | :--- |
| §1.4 (modified) production output built centrally | modified | Ch. 2 (§2.1), Ch. 46 |
| spec §1.7 The product is manufactured centrally | **added** | Ch. 4 (§4.1–4.4), Ch. 2 |
| §2.1 (modified) product declaration connects components and services | modified | Ch. 6, Ch. 4 |
| spec §2.6 Products and services | **added** | Ch. 4, Ch. 41 (§41.3) |
| §7.3 (clarified) compatibility at build and connection boundaries | modified | Ch. 37 (§37.7) |
| §11 (extended) `std/product`, `std/deploy` | **added** | Ch. 48 (§48.2–48.3) |
| §11.1 (modified) SSR distinguished from production build | modified | Ch. 32 (§32.7) |
| §11.3 (modified) delivered client package caching | modified | Ch. 35, Ch. 45 |
| §12 Product production, packaging, distribution | **added** | Ch. 46 (all), Ch. 4 |
| §12.1 The production-to-client flow | added | Ch. 4 (§4.2) |
| §12.2 What the server produces (6 artifact classes) | added | Ch. 4 (§4.3), Ch. 45 |
| §12.3 The client delivery model | added | Ch. 45 (§45.3, §45.6) |
| §12.4 Where execution happens | added | Ch. 41 (§41.3–41.4) |
| §12.5 Safe updates and product continuity | added | Ch. 37 (§37.7), Ch. 45 (§45.6), Ch. 46 (§46.5) |
| §12.6 Build integrity and production security | added | Ch. 46 (§46.1–46.4, §46.6) |
| §13.1 (extended) step 8 partition, step 9 sign/emit | modified | Ch. 44, Ch. 41 (§41.4) |
| §13.2 (split) client runtime / server runtime | modified | Ch. 45 (§45.1–45.4) |
| §13.3 (extended) desktop/mobile packages, workers/edge | modified | Ch. 45 (§45.3) |
| §13.4 Development and production tooling | added | Ch. 47 |
| §14 (extended) example gains service + product | modified | Ch. 52 (§52.2, §52.7) |
| §15 Invariants 13, 14 | **added** | Ch. 3 (§3.13–3.14), Ch. 46, Ch. 41 |

## J.3 Construct index

Every language construct that appears anywhere in either edition, and where its semantics are defined in this book.

| Construct | Defined in |
| :--- | :--- |
| `module`, `import`, `export` | Ch. 6 |
| `const`, `let`, `let mut` | Ch. 7 (§7.2) |
| `state`, `store`, `derived`, `lens`, `effect:`, `transaction:` | Ch. 7 (§7.3–7.7), Ch. 23–24 |
| `fn`, `async fn`, `start`, `await`, `?` | Ch. 9, Ch. 8 (§8.5), Ch. 26 |
| `type … where` (refinement) | Ch. 14 |
| `struct`, `enum`, field defaults, `open` | Ch. 13 |
| `trait`, `impl` | Ch. 28 |
| `behavior`, `use`, `logic:` | Ch. 29 |
| `mixin`, `when` rules, mixin extension | Ch. 30 |
| `component`, `logic:`/`view:`/`style:` | Ch. 31 |
| `view`, sub-view, `slot` | Ch. 9 (§9.5), Ch. 31 (§31.5) |
| `on` hooks: `click`, `key`, `frame`, `drag`, `recv`, lifecycle | Ch. 8 (§8.4), Ch. 25, Ch. 26, Ch. 38 |
| `@sync`, `@history`, `@gpu`, `@wasm`, `@npu`, `@diff`, `@zk` | Appendix C → Ch. 36, 27, 41, 42, 40 |
| `uses { … }` | Ch. 19 |
| `handle … with …` | Ch. 20 |
| `session`, `->`, `choice at`, `on recv` | Ch. 38 |
| `rel`, `:-`, `query` | Ch. 39 |
| `service`, `product`, `client:`/`server:`/`delivery:` | Ch. 4, Ch. 41 |
| `tokens`, `$token` references | Ch. 34 |
| `migrate … from n to m` | Ch. 35 (§35.3) |
| `test`, `property`, `expect` | Ch. 49 |
| `uid<T>`, `table<T by k>` | Ch. 18 |
| `Linear<T>`, `Secret<T>`, `Cap<T>`, `hash<T>` | Ch. 16, 17, 20, 13 |
| `Option`, `Result`, `?`, `match` exhaustiveness | Ch. 8, Ch. 11 (§11.4) |
| units in literals and types (`120m`, `m/s^2`, `px`, `fr`) | Ch. 12, Appendix E |
| layout syntax, inline/block equivalence, formatter | Ch. 5, Ch. 9 (§9.4) |
| `state … at client`, `@tier`, `@fresh`, `streamed T` | Ch. 57 (§57.1), Appendix A.10 |
| `@capability`, `OsGrant`, `OperatorGrant`, `ProxyOf` | Ch. 55 (§55.1), Appendix D.2 |
| `str<Untrusted>`, `Validated`, `Trusted`, `attest`, directional `declassify` | Ch. 55 (§55.3) |
| key event log, `Pinned<Principal>`, `did_at(seq)` | Ch. 55 (§55.2) |
| `aggregate … monotone`, `@nonmonotone`, `support_index` | Ch. 57 (§57.3) |
| `catalogue`, `plural`, `@locales`, `@plural_rule`, `Collation`, `fmt.*` | Ch. 58 |
| `@verify(strict)`, `@verify(exempt)`, trust ledger | Ch. 56 (§56.3) |
| `cost:` budget on a validator, cost algebra | Ch. 56 (§56.4) |
| relational `where` atoms (`a - b ≤ c`) | Ch. 56 (§56.1) |
| `Size` index (`str<n>`, `Bytes<n>`, `table<…, max: n>`), `cost: O(size(x))` | Ch. 61 (§61.2) |
| `Pinned<Principal>` in a stored contract, `@checkpoint_floor` | Ch. 62 (§62.1) |
| `declassify at tier(t)`, `Saw(at:)`, `@edge_disclosure` | Ch. 62 (§62.3) |
| `staleness:`, `on_stale:`, `@pinned_until`, `Stale` errors | Ch. 63 (§63.1) |
| evidence ledger, `package` (the shipped unit), composition join | Ch. 63 (§63.2) |
| `@budget(size)`, `@authority`, `canon_version` | Ch. 61–62, App. C.2 |
| `incompat_budget:`, `contract_corpus:`, `retain:`, `offline_max:`, `reverify:` | Ch. 66–67, App. C.3 |
| the gate record, conformance profiles, T1–T10, the oracle | Ch. 65–69, App. O |

## J.4 Claims audit

Every *guarantee-like* statement in either edition, and whether this book accepts it as stated, sharpens it, or bounds it.

| Specification claim | Treatment |
| :--- | :--- |
| "The compiler should reject mistakes when it can prove they are mistakes" | accepted; formalized as S1–S6 (Ch. 53) |
| "Runtime checks protect boundaries" | accepted; formalized as S2, with the closed boundary list (Ch. 14) |
| "Valid external data never accepted because its source claimed the type" | accepted as S2 |
| "A lens is not a promise that constant time" | accepted; cost classes (Ch. 15, §15.5) |
| "Expected constant time for point lookup" | accepted with "expected" preserved (Ch. 18) |
| "Search cost and recall depend on the backend" | accepted; semantic index named distinctly (Ch. 18) |
| "Collision extraordinarily unlikely without claiming impossibility" | accepted verbatim in spirit (Ch. 18) |
| "Reduces double-use errors without guaranteeing external institutions" | accepted; the program-vs-world distinction (Ch. 16, §16.4) |
| "Delegation is monotonic" | accepted as the central invariant (Ch. 20) |
| "A consistency choice is not a magic guarantee" | accepted; contract on the runtime (Ch. 36) |
| "Arbitrary objects are not automatically mergeable" | accepted; register/merge policy per store (Ch. 36) |
| "Structural compatibility, fail closed" | accepted; compatibility classes (Ch. 37) |
| "Protocol safety, but liveness depends on participants" | accepted; the proved/not-proved split (Ch. 38) |
| "Unsupported operations rejected, not approximated" | accepted for `@zk` and `@gpu` (Ch. 40, 41) |
| "Smoothness and sampling have limits the runtime must expose" | accepted (Ch. 33, §33.4) |
| "Constrained decoding prevents malformed structures, not wrong intent" | accepted; plus the `@consequential` pattern (Ch. 43) |
| "Reproducibility only where the environment is deterministic" | accepted; the non-determinism table (Ch. 27) |
| "Compiler errors identify location, rule, and correction" | accepted as a five-obligation norm (Ch. 47) |
| "Production builds do not ship source or the compiler" | accepted; symbol-manifest exception explained (Ch. 45) |
| "Signing keys never in client output" | accepted; strengthened by key separation (Ch. 46) |
| "A successful compile is not proof of security" | accepted; the threat model and non-goals (Ch. 22) |
| "A client must not silently apply an incompatible update" | accepted; verification step 6 (Ch. 45) |

Nothing in either edition is contradicted in this book. Three items are *bounded* rather than accepted wholesale — the reach of information-flow typing (no side channels), the determinism of accelerated execution, and the truth of zero-knowledge inputs — and each bound is stated where the claim is made, not only in a caveat appendix.

## J.5 Claims added or altered by the third edition

The audit above covers the two published editions. Edition 3 adds claims of its own, and they are audited the same way — each states what it covers, what it does not, and where the bound is written down.

| Claim | Status | Where it is bounded |
| :--- | :--- | :--- |
| S5′ information flow covers confidentiality **and** integrity | claimed for data flow only | side channels are untouched (§55.3, §17.5) |
| S6′ protocol safety holds inside `regular-tree-v1` to a declared depth | **narrowed** from the earlier unconditional statement | `unchecked` sessions make no claim; strict products refuse them (§57.4) |
| S7′ a secret is not computed outside its declared trust domain | claimed; checked by placement | clock skew and mis-declared propagation bounds are deployment facts (§57.1) |
| S8′ activation requires a compatible contract fingerprint and a sequence at or above `downgrade_floor` | claimed; verified in the activation path | canonical-form stability across compiler versions is an open question (Q15) |
| S9′ reactive consistency spans tiers by epoch pinning | claimed; tested by tier invariance | the epoch pins versions, not wall-clock time (§57.1) |
| S11 a validator completes within its budget or returns `BudgetExceeded` | claimed; enforced by the fuel counter | the bound is an upper bound: conservative analysis costs performance, never soundness (§56.4) |
| S12 every exported function's evidence class is recorded in the signed artifact | claimed; aggregated in the manifest | `proven` is relative to the solver's theory; solver soundness is assumed (§56.3) |
| A capability descriptor names where its authority comes from | claimed; syntactic and verified | the descriptor signing authority is a single point of compromise (Q13) |
| Identity survives key compromise | claimed for pre-rotation | compromise of both the current and the committed next key remains (§55.2) |

No claim in this table is broader than the mechanism that enforces it, which is the only test this appendix applies.

## J.6 Claims added or altered by editions 4–12

J.5 records what edition 3 added to the ledger. This is the rest of it, in the form the ledger's own discipline requires: the claim, the mechanism, and the thing it does not say.

| Claim | Statement, compressed | Enforced by | What it does not say |
| :--- | :--- | :--- | :--- |
| **S13** canonical identity | equal fingerprints iff byte-equal canonical forms; no cross-version comparison | canonical form K1–K6, `canon_version`, receiver-side recomputation | nothing about *behavioural* equivalence (Q19) |
| **S14** delegation reach | every capability traces to a signed root within depth and freshness | descriptor chains, quorum roots, revocation points | nothing about a well-signed capability that should not exist |
| **S15** staleness bound | no check relies on evidence older than its class bound; refusals attributed | `staleness:`, `on_stale:`, manifest budget | nothing where the evidence is unreachable at that locus (the edge caveat, N.3) |
| **S16** evidence completeness | every exported surface carries a class; compositions join downward | evidence ledger, activation check | nothing about the *quality* of `assumed` code (Q24a) |
| **S8′′** (extended) | package integrity now includes the evidence ledger | activation verifier | — |
| **Invariant 15** | evidence over assertion: every claim carries its class, upgraded only by re-verification | the whole v11.0 stack | nothing about claims made outside a package |

## J.7 Guarantees of editions 13–22

**None are added.** The second decade's contribution to the ledger is a *decidability* column and two qualifications, so this section records what changed in how existing claims are stated rather than new claims.

| Guarantee | Change | Where |
| :--- | :--- | :--- |
| S13 canonical identity | qualified: the false-incompatible rate is budgeted and measured; inapplicable under twenty pairs | §66.1, §69.5 |
| S14 delegation reach | strengthened: a computable worst case (`revocation bound + offline_max`), enforced by descriptor expiry at activation | §67.1, §69.5 |
| S15 staleness bound | strengthened: the identity class cannot degrade (R16) | §67.2 |
| S16 evidence completeness | qualified: compositions join downward except across a re-verified boundary | §67.3, §69.5 |
| all sixteen | each now names the test class that would fail if the claim were false | §69.5, O.3 |


---

---

# Appendix K. View element and property reference

This appendix is the lookup table for the `view:` facet. It encodes what the compiler checks (Chapter 32) in a form a developer can consult while writing a view. Column meanings:

- **Required** — properties that must be present; omitting them is an error, not a default.
- **A11y** — the accessibility obligation the compiler enforces, with its diagnostic id (Appendix F).
- **Maps to** — the platform semantics the emitted artifact uses.

## K.1 Document structure

| Element | Required | Common optional | A11y | Maps to | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `main` | `label` if more than one | — | `A-101` landmark name | `<main>` | exactly one per view tree |
| `header` | — | `label` | `A-201` if it holds navigation | `<header>` | |
| `nav` | `label` | — | `A-101` | `<nav>` | must contain `link` or `button` |
| `section` | `label` | — | `A-101` | `<section>` | a section without a name is a `box` |
| `article` | `label` | — | `A-101` | `<article>` | |
| `aside` | `label` | — | `A-101` | `<aside>` | |
| `footer` | — | `label` | — | `<footer>` | |
| `fieldset` | `legend` | `disabled` | `A-106` | `<fieldset>` | grouping for related controls |
| `dialog` | `label`, `modal`, `initial_focus` | `on_close`, `restore_focus` | `A-108` | `<dialog>` | focus capture + restore required |

## K.2 Text

| Element | Required | Common optional | A11y | Maps to |
| :--- | :--- | :--- | :--- | :--- |
| `h1`…`h6` | content | — | `A-104` no skipped levels | `<h1>`…`<h6>` |
| `p` | content | — | — | `<p>` |
| `text` | content | `lang`, `dir` | — | `<span>` |
| `inline` | content | — | — | `<span>` with `display:inline` |
| `code` | content | `lang` | — | `<code>` |
| `output` | `for` | — | `live` region | `<output>` |
| `label` | content | `for` | `A-102` | `<label>` |
| `abbr` | `title` | — | — | `<abbr>` |
| `time` | `value: datetime` | `display` | — | `<time datetime>` |
| `markup` | `trusted_from: Source` | `sanitize` | `A-111` | sanitized fragment |

`text` and `markup` are deliberately different types: interpolation of a `str` produces text, never markup. A `markup` node requires a sanitizer or an explicit `Trusted` capability, and its content cannot carry a `Secret` label.

## K.3 Layout

| Element | Required | Common optional | Maps to | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `box` | — | `label` | `<div>` | neutral container |
| `row` | — | `gap`, `align`, `justify` | `stack(horizontal)` | |
| `column` | — | `gap`, `align`, `justify` | `stack(vertical)` | |
| `grid` | `cols` | `rows`, `gap`, `areas` | CSS Grid | |
| `list` | — | `ordered`, `label` | `<ul>`/`<ol>` | children must be items |
| `table` | `columns`, `label` | `caption`, `sticky_header` | `<table>` | header cells required |
| `canvas` | `label` or fallback content | `prefer` | `<canvas>` | must expose an accessible alternative |
| `surface` | `label` | `scale_distance` | spatial bridge | Chapter 33, §33.5 |

## K.4 Controls

| Element | Required | Common optional | A11y | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `button` | accessible name (content or `label`) | `disabled`, `kind`, `busy` | `A-101` | `kind: submit\|reset\|button` |
| `link` | `href`, accessible name | `external`, `download` | `A-101` | |
| `form` | `on:submit` | `action`, `method`, `encoding` | — | `action`/`method` enable progressive enhancement |
| `field` | `label` | `hint`, `required`, `error` | `A-102` | wraps a control; propagates `aria-describedby` |
| `input` | `label` (via `field` or `aria_label`) | `bind`, `placeholder`, `type`, `readonly`, `autocomplete` | `A-102` | `bind` requires a lens of matching type |
| `textarea` | `label` | `bind`, `rows`, `max_length` | `A-102` | |
| `select` | `label`, `options` | `bind`, `multiple` | `A-102` | |
| `option` | `value` | `disabled` | — | |
| `checkbox` | `label`, `bind` | `indeterminate` | `A-102` | |
| `radio` | `label`, `bind`, `value`, `group` | — | `A-102`, `A-106` | grouped via `fieldset` |
| `switch` | `label`, `bind` | — | `A-102` | |
| `slider` | `label`, `bind` | `min`, `max`, `step` | `A-102` | **min/max derived from the bound refinement** (Ch. 14, §14.5) |
| `combobox` | `label`, `bind`, `options` | `filter`, `free_text` | `A-102`, `A-105` | |
| `dialog` | see K.1 | | | |

## K.5 Media

| Element | Required | Common optional | A11y | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `image` | `src`, `alt` | `size`, `fit`, `loading` | `A-103` (`alt: ""` must be explicit for decorative) | |
| `audio` | `src` | `controls`, `loop`, `label` | `A-101` | |
| `video` | `src`, `label` | `controls`, `poster`, `captions` | captions required if audible speech | |
| `iframe` | `src`, `title` | `sandbox`, `allow` | `A-101` | sandbox defaults to fully restrictive |

## K.6 Spatial and graphics

| Element | Required | Common optional | Notes |
| :--- | :--- | :--- | :--- |
| `volume` | `label` | `camera`, `background` | viewport into a scene; participates in layout |
| `solid` | `shape` | `position`, `scale`, `rotation`, `material` | the primary renderable |
| `model` | `src` | `position`, `scale`, `origin` | imported asset; units declared |
| `mesh` | geometry source | `position`, `material` | procedural |
| `particles` | `count`, `emitter` | `material`, `lifetime` | GPU-backed |
| `camera` | `projection` | `fov`, `near`, `far` | controlled by a rig |
| `light` | `kind` | `intensity`, `color`, `position` | |
| `sky` | `kind` | `tokens` | environment |
| `surface` | `label` | `content` | 2D interface on a 3D object; enters the a11y tree |
| `sdf` | `assembly` | `bounds`, `max_steps` | field description usable for render, pick, collide |
| `rect`, `circle`, `path`, `polygon`, `line`, `curve`, `wave`, `group` | geometry | `fill`, `stroke`, `transform` | 2D; backend chosen per §32.5 |

## K.7 Node property reference

Any node accepts these, in addition to its element-specific properties:

| Property | Type | Meaning |
| :--- | :--- | :--- |
| `label` | `str` | accessible name (`aria-label` semantics) |
| `on <hook>` | handler | event subscription (`click`, `key(...)`, `submit.prevent`, …) |
| `bind` | `&mut T` | two-way binding through a lens |
| `use` | behavior call | attach a behavior |
| `when` | predicate | conditional presence |
| `key` | identity | reconciliation key on a loop element |
| `class` (dotted) | style hook | matched by the `style:` facet |
| `[state=value]` | state variant | sets `.state` in the style facet |
| `ref` | `Ref<T>` | handle for measurement/imperative access |
| `@focus_order` | attribute | explicit focus order (warning) |

## K.8 Style property reference (layout solvers)

| Solver | Properties | Constraint checked |
| :--- | :--- | :--- |
| `stack(vertical\|horizontal)` | `gap`, `align`, `justify`, `wrap` | `cols`/`rows` rejected |
| `grid` | `cols`, `rows`, `gap`, `areas`, `auto_flow` | `gap` requires ≥2 tracks |
| `flow` | `wrap`, `gap`, `align` | |
| `pin` | `top`, `right`, `bottom`, `left` | `gap` rejected; needs a positioned ancestor |
| `orbit` | `center`, `radius`, `start_angle`, `sweep` | `radius` must be a length |
| `free` | `x`, `y`, `z`, `rotation` | explicit positioning; no auto-layout |
| `overlay` | `layer: base\|content\|dialog\|tooltip\|toast` | managed stacking contexts |

Common box properties: `size`, `min_size`, `max_size`, `pad`, `margin`, `grow`, `shrink`, `basis`, `radius`, `bg`, `color`, `border`, `shadow`, `opacity`, `material`, `transition`, `transform`, `clip`, `overflow`, `cursor`, `z` (only inside `free`).

Every property is **type-checked**: a `color` where a length belongs is an error; `%` and `fr` are legal only inside a solver that defines their reference (Ch. 12, §12.5); `transition` requires a `$motion` token, not an ad-hoc duration, so that reduced-motion handling is automatic (`A-203`).

---

# Appendix L. Design decisions and questions

The specification states *what* BetterScript is. This appendix records *why* the sharp edges are where they are, in the form of short decision records, followed by the questions that a new team asks first.

## L.1 Decision records

Each record states the context, the decision, the consequences that were accepted, and the alternatives that were rejected.

**D1 — Layout instead of braces.**
*Context:* block structure must be visible during review. *Decision:* indentation defines blocks; one canonical formatter. *Accepted consequences:* invisible-character sensitivity; a formatter is mandatory tooling; copy-paste through whitespace-mangling media is unsafe. *Rejected:* braces (permit misleading indentation), optional-braces (two syntaxes for one meaning). *Mitigation:* tabs rejected, formatter idempotent, unterminated-block diagnostics point at the opener.

**D2 — One type, many artifacts.**
*Context:* every duplicated description drifts (Ch. 1). *Decision:* schema, validator, wire format, protocol and UI constraints are all derived from the type. *Accepted consequences:* the type system must be expressive enough for all consumers at once; adding a validator costs build time. *Rejected:* annotation-driven code generation (drifts), separate schema language (that is the problem).

**D3 — Refinements degrade to validators, not to errors.**
*Context:* a solver that decides everything does not exist; a solver that fails the build is unusable. *Decision:* undecided obligations become generated runtime checks at boundaries. *Accepted consequences:* validator code size; a second class of failure. *Rejected:* total static checking (impossible), silent assumption (unsound). *Metric:* the proof/validator ratio is published per build.

**D4 — No `as`-style cast.**
*Context:* "trust me" conversions void the type system exactly at the untrusted boundary. *Decision:* conversions are total functions returning `Result`/`Option`. *Accepted consequences:* more code at boundaries; friction for interop. *Rejected:* an escape hatch (would be used everywhere within a month).

**D5 — `let mut` is not `state`.**
*Context:* conflating local scratch with reactive state produces missed updates and invisible renders. *Decision:* two binding classes with different semantics and a lint for misuse. *Accepted consequences:* one concept to learn. *Rejected:* implicit reactivity for all mutation (unpredictable), one mutable class (loses the distinction).

**D6 — Lenses are compiler-tracked, not library values.**
*Context:* granular invalidation needs the graph to know the exact path. *Decision:* `lens` is a language construct; the compiler knows its target. *Accepted consequences:* a fixed set of lens shapes; cost classes must be reported. *Rejected:* library lenses (opaque to the graph, so over-invalidation).

**D7 — Effects are rows, capabilities are values.**
*Context:* a signature must say what the function may do; authority must be grantable and removable. *Decision:* `uses { … }` for the shape of authority, handlers for its extent. *Accepted consequences:* library plumbing; a closed capability vocabulary. *Rejected:* ambient globals (untestable, unauditable), open effect handlers (unreviewable authority).

**D8 — No `detach`.**
*Context:* work that outlives its caller must survive a restart, so it needs journaling and observability. *Decision:* structured concurrency only; long-lived work is a declared `job` on the server. *Accepted consequences:* some patterns need restructuring. *Rejected:* fire-and-forget (the most common source of "it runs fifty times on the unmounted component").

**D9 — Three confidentiality labels, no integrity labels (yet).**
*Context:* a security model must be reviewable by inspection. *Decision:* `Public ⊑ Internal ⊑ Secret`, per-recipient control inside declassification. *Accepted consequences:* coarse granularity for unusual models. *Rejected:* principal-set lattice (unreviewable in a diff). *Open:* integrity labels (Ch. 53, item 4).

**D10 — Consistency is declared per store.**
*Context:* the merge policy is a product decision with user-visible consequences. *Decision:* `eventual` / `causal` / `strong` / `presence`, with per-field register choice. *Accepted consequences:* developers must choose; the wrong choice is a design error. *Rejected:* framework-chosen defaults (which is how data gets silently lost), one-size "sync" (meaningless).

**D11 — Fail closed on incompatibility.**
*Context:* a false "compatible" is corruption; a false "incompatible" is a deploy with a converter. *Decision:* default verdict is refusal; compatibility is opt-in via declared converters and `@boundary_checked`. *Accepted consequences:* deploys can be blocked. *Rejected:* heuristic conversion.

**D12 — Central production, signed artifacts.**
*Context:* client-side compilation publishes source and removes supply-chain control. *Decision:* one trusted pipeline manufactures; clients verify and execute. *Accepted consequences:* a build service, key management, and an incident-response path are prerequisites. *Rejected:* per-device compilation (the first edition's implicit model, retired in Ch. 2).

**D13 — Reject, never approximate, on exotic targets.**
*Context:* silent approximation across execution models is unobservable until it is catastrophic. *Decision:* `@zk` and `@gpu` bodies are restricted, with explicit diagnostics. *Accepted consequences:* some algorithms cannot be expressed. *Rejected:* fallback-by-substitution.

**D14 — A closed attribute set.**
*Context:* a macro system reintroduces invisible dependency graphs. *Decision:* attributes are specified, finite, and each affects types, runtime, or artifact. *Accepted consequences:* new needs require a language revision. *Rejected:* user macros.

**D15 — No configuration of language semantics.**
*Context:* two projects must mean the same thing. *Decision:* formatter, lints, strictness and resolution are not configurable; *policy* (security profiles, unit registries, feature flags) is. *Accepted consequences:* teams that want a knob cannot have one. *Rejected:* per-project strictness flags (which silently change what `compiles` means).

**D16 — Honest limits, stated at the claim.**
*Context:* a guarantee believed beyond its reach is a security incident. *Decision:* every claim carries its adversary, mechanism and failure mode; non-goals are listed where the claim is made. *Accepted consequences:* documentation is long. *Rejected:* a single "limitations" section at the back, which nobody reads.

**D17 — A type carries no version label.**
*Context:* the obvious way to evolve a stored or wire type is to tag it (`@version(2)`, or the same thing renamed `@schema(2)`) and dispatch conversion on the tag. The tag is a second source of truth beside the type, and nothing checks that the two agree: it can be absent, stale, or copied from an unrelated type; two genuinely incompatible changes can share one number, and a compatible change can bump it. A peer can also send whatever tag it likes, which makes it an assertion by the least trustworthy party in the conversation.
*Decision:* no version attribute, no schema registry, no numbered schema version in application source. Identity is the compiler-derived structural description and its fingerprint; a store records the shape it was written under; compatibility is a function of the *pair* of descriptions (Chapter 37, §37.2–§37.3). Conversions are declared as `migrate` blocks, and the labels in `migrate X from n to m` name a pair of declarations inside a single statement — they are not a schema revision, and nothing outside that statement refers to them.
*Accepted consequences:* a converter must be declared per pair of shapes rather than per version bump; a hex fingerprint is less readable in review than "v2", so the toolchain must print the *description difference* and not the digest; a product that wants a human-readable compatibility story declares it relationally (`compat: [current, previous]`, §37.7) rather than numerically.
*Rejected:* `@version(n)` on a struct or store (unchecked duplicate identity, and forgeable by a peer); `@schema(n)`, which is the same defect under a name that sounds safer; a central schema registry (a second system that must be kept in agreement — the problem Chapter 1 opens with); semantic-version ranges as a compatibility test (they record intent, not structure).
*Mitigation:* the description normalizes field order and includes units, refinements, labels and defaults, so a change that matters cannot hide; an incompatible verdict names the offending field, which makes it falsifiable; and data already written under an older shape is handled by the fail-closed read plus a declared converter (§35.3).

## L.2 Questions a team asks first

**Q: Do I have to use the spatial/AI/distributed parts?**
No. They are reachable, not required. A three-page site produces a client artifact under 50 KB with no renderer, no sync, no inference — because partitioning and reachability pruning remove what the entry point cannot reach (Ch. 41, §41.4; Ch. 45, §45.3).

**Q: Why can't I just call `fetch`?**
Because authority is granted, not assumed (Ch. 19–20). Importing `std/net` gives you the API; using it needs a `Net` handler. In an application component the handler is usually supplied by the product runtime, so you write `Net.get(...)` and never think about it — until you want to test, preview, or contain something, at which point you are glad it was a value.

**Q: What happens when the refinement solver cannot prove my predicate?**
A validator is generated at the boundary and the result is a typed error (Ch. 14, §14.3). The IDE shows where a proof became a check. A rising validator count is a signal to simplify the domain model, not a build failure.

**Q: Is `derived` re-run on every render?**
No: it is memoized, recomputed only when a dependency's committed value changes, and skipped entirely during a transaction (Ch. 23–24). If you see unnecessary recomputation, the cause is usually a store write in a frame handler, or a derivation whose maintenance class is `full` because its predicate left the supported fragment.

**Q: Why not use the big global store everyone else uses?**
You can — declare one store at the root and pass lenses. It is not the default because the default shapes behaviour (Ch. 23, §23.7). The cost of the big store is coupling: every component can now write everything.

**Q: How do I do optimistic updates?**
Declare them: a `strong` store with `optimistic: true` applies locally and rolls back on rejection (Ch. 36, §36.4). The rollback is a declared behaviour, not a surprise, and the UI must have a state for it.

**Q: How do I test something that needs the network?**
Substitute the handler: `with Net.mock(routes: [...])`, `with Clock.fixed(...)`, `with Random.seeded(...)` (Ch. 49, §49.4). A test with no handler gets a deny-all handler, so an accidental real call fails loudly.

**Q: What is the difference between `view` and `component`?**
`view` is a local, parameterized fragment with no state or capabilities. `component` has facets, a scope, and lifecycle. Rule of thumb: local → `view`, cross-module → `component` (Ch. 9, §9.5).

**Q: Can two behaviors write the same field?**
Not via overlapping `&mut` lenses at the same time; the borrow checker rejects it with the two paths named (Ch. 15, §15.3). Sequence them, use a transaction, or use `table.modify`.

**Q: How do I ship an update if the data contract changed incompatibly?**
Ship a `migrate` declaration for local data (Ch. 35, §35.3), or a service-level converter with a declared direction and a compatibility window (Ch. 37, §37.7). The client checks contract compatibility *before* activation and refuses to corrupt its own store (Ch. 45, §45.6).

**Q: Is the client artifact open source by definition?**
It is readable by the client, but it contains no source, no server logic, and no secrets — only optimized artifacts, the manifest, and a symbol manifest for error reporting (Ch. 45, §45.5). Source maps are a separate, access-controlled development artifact.

**Q: What is the smallest responsible adoption?**
One island: compile a complex component, mount it in the existing app, talk through a typed interface, keep the host's routing and auth (Ch. 51, §51.2). Do not start with the product model; start where the drift hurts most.

**Q: What would make you say the design failed?**
Three signals: validator counts that grow without bound (the fragment is too weak), compile times that stop the edit loop (the analyses are too expensive), and permission sets that grow without review (the authority model is being routed around). Ch. 53, §53.4 tracks these as risks, with the mitigations.

---

*End of book.*


---

# Part XI — The third edition: closing the open questions

*This part was written as a proposal; in document version 2.0 it is accepted for the third edition.* Everything before it documents BetterScript as the two published editions define it. What follows takes the twelve open questions collected in Chapter 53, §53.3, and closes them in the only form that counts for a language: normative text, an enforcement mechanism, a migration path, a cost note, and a statement of what the change does not fix.

**Where the normative text lives.** Part XI carries the argument; the constructs it defines are specified — and should be implemented from — in the appendices, indexed by Appendix M:

| What | Where |
| :--- | :--- |
| productions, keywords | Appendix A.10, B.1 |
| annotations | Appendix C |
| capability descriptors | Appendix D.2 |
| diagnostics (all families; the edition-3 additions in F.6) | Appendix F |
| the delta from edition 2, guarantee by guarantee | Appendix G.4 |
| the construct map | Appendix J.3 |

A proposal whose normative text exists only in prose is a proposal that will be implemented three ways. That is why the text below the argument is written as specification, and why this edition moved it into the appendices rather than leaving it here.

It is written in the book's own voice because that is the form a language proposal has to take to be reviewable. A reader who disagrees with a proposal should be able to point at the paragraph that is wrong, not at the paragraph that is vague.

---

# Chapter 54. How a language changes

## 54.1 The proposal form

A language accumulates features the way a city accumulates buildings: each one individually defensible, the sum eventually unliveable. The discipline that prevents this is not taste — taste does not survive a committee — but a *form*: every accepted change must arrive with the same six fields filled correctly, so that review is comparison rather than argument.

| Field | The question it answers | Failure if omitted |
| :--- | :--- | :--- |
| **Decision** | What is now true that was not true before? | the change is a preference, not a proposal |
| **Normative text** | What must an implementation do? | the feature is implemented differently in every compiler |
| **Mechanism** | What enforces it — a check, a runtime, a manifest? | the guarantee degrades to a convention |
| **Compatibility class** | Who must change their source, and when? | users discover the break at upgrade time |
| **Cost note** | What does it cost in compile time, artifact size, diagnostics, and runtime? | the feature is added to the language and paid for by every later feature |
| **Residual** | What does it *not* fix, and against which adversary? | the guarantee is believed beyond its reach — the failure mode Chapter 1 named |

The last two fields are the ones that get dropped in real language design, and they are the two that decide whether a design is still trustworthy after a decade. Chapter 53's risk register says as much: every language that has failed on security failed not by having no security model but by having one that its reviewers believed to be larger than it was.

## 54.2 The four compatibility classes

Every proposal is classified before it is argued. The classification is mechanical, which is the point: it must be possible for a tool to decide it, not for an advocate to assert it.

**A — Additive.** No edition-2 program changes meaning, and no edition-2 program that compiled stops compiling, except for *new* diagnostics in situations that were previously undefined or unsound. The test is a differential one: the edition-2 conformance corpus compiles under the new rules, and every program's observable trace is identical to its trace under the old rules. If a program in the corpus was relying on undefined behavior, its removal from the corpus is itself a documented act.

**M — Migration.** Some accepted programs require an annotation or a rewrite. The rewrite must be *total*: for every affected program the migration tool either produces a compiling program or a diagnostic that names the exact decision the programmer must make. A migration class change ships with the tool, a two-release window, and a flag that restores the old behaviour while marking the artifact `unverified` in its trust ledger (§59.3).

**E — Edition-breaking.** An accepted program's meaning changes. This may only happen in a new edition, and the proposal must name the invariant or rationale it replaces, not merely the syntax it changes. The invariants of Chapter 3 are permanent in the sense that they are not to be *weakened by exception*; they are not permanent in the sense of never being restated. A change that requires a restatement says so.

**R — Refused.** The question is answered with "no", in writing, with the reason, and it comes off the open list. A refusal is a result. It can be reopened with new evidence, which means: with a mechanism, a cost note, and a residual — the same six fields. "It would be nice" is not evidence.

> The failure mode this classification prevents is the *silent third class*: changes that are described as additive by their authors and experienced as migration by their users. A change is additive only if the differential test passes, and the differential test is run by the conformance suite (§53.6), not by the author.

## 54.3 The invariant review

§3.15 groups the fourteen invariants: the epistemic group (2, 5, 11, 12) is about what a program knows versus merely asserts; the authority group (3, 4, 6, 13, 14) is about who may do what, where; the interface group (1, 10) and the environmental group (7, 8, 9) stand around them. Every proposal in this part is reviewed against the group it touches, and the review is recorded:

| Proposal | Invariant touched | Effect |
| :--- | :--- | :--- |
| P1 tier-pinned epochs (Q1) | 8 distributed, 14 placement | clarifies 14; strengthens reactive consistency across tiers |
| P2 contract fingerprints (Q2) | 12 data contracts, 13 server production | mechanism for a rule that existed as prose |
| P3 difference-logic relations (Q3) | 2 one type system, 5 safe boundaries | enlarges the decidable fragment without weakening 2 |
| P4 integrity axis (Q4) | 6 privacy by construction | *adds* an axis; confidentiality unchanged |
| P5 capability descriptors (Q5) | 4 explicit effects and authority | extends the authority set without ambient grants |
| P6 key event logs (Q6) | 6 privacy, 11 honest guarantees | makes a claimed property (rotation) checkable |
| P7 sealed specialization (Q7) | 1 clarity, 11 honest guarantees | deferred: it cannot yet be made observationally invisible |
| P8 monotone aggregates (Q8) | 7 local-first, 8 distributed | bounds a maintenance problem the spec left open |
| P9 typed catalogues (Q9) | 1 clarity, 10 native web quality | removes two ambient defaults |
| P10 `@verify` and the trust ledger (Q10) | 11 honest guarantees | turns a per-module claim into a per-function record |
| P11 protocol fragments (Q11) | 8 distributed, 11 honest guarantees | *narrows* a claim to what is checked |
| P12 enforced validator cost (Q12) | 5 safe boundaries, 11 honest guarantees | turns reported cost into an enforced bound |

Two of these deserve emphasis before the detail. **P11 narrows a claim**, which is the direction reviews resist and should not: the specification currently implies that all session-typed protocols are deadlock-safe, and that is true only for the fragment that can actually be checked. And **P4 adds an axis rather than a level**, which is why it is possible without weakening anything: confidentiality is unchanged, and trustworthiness is a second dimension the existing lattice could not express.

## 54.4 The triage

![Figure 54.1 — Triage of the twelve open questions: what ships additively, what needs a migration tool, what stays conditional, and what is refused.](diagrams/triage.svg)

**Figure 54.1 — Triage of the twelve open questions: what ships additively, what needs a migration tool, what stays conditional, and what is refused.**

Of the twelve questions in §53.3, ten are closed here: five additively, five by migration. One is closed in part (Q8, for monotone aggregates only, with the non-monotone case refused). One stays open deliberately (Q7), with the condition that would close it written down. Alongside them, three things are refused that were never on the list but would be proposed by anyone reading this part: an ambient capability grant, locale-implicit sorting, and arithmetic beyond difference logic.

That distribution is not an accident of the material. It reflects a general rule about mature languages: the cheap answers were taken long ago, so the remaining improvements are either small, or expensive, or refusals. A proposal programme that closes everything additively is not ambitious; it is avoiding the questions.

## 54.5 Two things this part will not do

**It will not add features to make the language feel larger.** Every proposal here closes a question the specification itself raised. None of them adds a construct for its own sake; where a new construct appears — a `@tier` annotation, a `catalogue` declaration, a `cost:` budget — it exists because without it the closure would be a convention rather than a check.

**It will not weaken a guarantee in order to simplify an implementation.** Where the current design overclaims, the proposal narrows the claim and says so in the guarantee ledger (§59.3). That is the opposite move from weakening the guarantee quietly, and it is the move §53.1 exists to make possible: a ledger can only be revised honestly if it is written down.

---

# Chapter 55. Authority: capabilities, identity, and integrity

Three of the twelve questions are about authority: how a platform introduces a resource class the language did not anticipate (Q5), how an identity survives the compromise of its key (Q6), and whether the information-flow lattice can distinguish "this came from an authenticated source" from "this came from a form" (Q4). They belong together because they share a failure mode: each is a place where a system *claims* authority or provenance it does not actually possess.

## 55.1 Capability opening (Q5)

### The question, restated

The capability set is closed: `Net`, `Storage`, `Clock`, `Random`, `Gpu`, `Npu`, `Identity`, `Clipboard`, `Notify`, and the rest of Appendix D. A closed set is a security property — every ambient power in the platform has a name, and the name is in the specification where a reviewer can find it. It is also a wall: a genuine new resource (a vendor peripheral, a payment terminal, a scientific instrument, a hardware security module) cannot be granted, so it must be smuggled behind `Net` or `Files`, where the authority it actually carries is invisible to the checker.

That smuggling is the problem to solve. The naive fix — let anyone declare a capability — re-creates ambient authority under a new name, because the declaration *is* the grant.

### The proposal

A capability nominal may be introduced only by a **capability descriptor**, a signed module distributed with the toolchain, and every descriptor must name where its authority comes from.

```bs
@capability Hsio
    scope: host "vendor.example.com/hsio-v2"
    grant_source: OsGrant(entitlement: "com.vendor.hsio")
    ops: [open, configure, close]
    attenuation: [rate, ttl, recipient]
    audit: grant, deny, revoke
```

The four normative rules:

1. **Only a descriptor may introduce a nominal.** Application modules MUST NOT declare a capability. They MAY declare a *facade* — an ordinary function that requires an existing capability — which is how a library wraps a device API without gaining the right to invent one.
2. **Every descriptor names a `grant_source`.** The permitted forms are `OsGrant(entitlement)`, `OperatorGrant(principal)` — an operator with a signed policy document — and `ProxyOf(existing_capability)`. There is no syntax for a capability with no source. This is the whole point: the language can express *narrowing an authority that already exists in the environment*, and cannot express *creating* one.
3. **Applications only narrow.** `attenuate` (Chapter 20) is unchanged; a facade may attenuate further, never widen. Monotonicity is checked exactly as it is for handlers.
4. **The artifact verifier checks the descriptor.** At verification time (Chapter 45), each capability nominal in a product's `requires:` set must resolve to a descriptor whose digest appears in the signed toolchain bundle. An unknown descriptor fails verification with `X-441`, and a product verified with `--allow-unsigned-capability` is recorded as `unverified` in its trust ledger — the artifact still runs, but no consumer can mistake it for a verified one.

### Why this does not re-create ambient authority

The dangerous version of this feature is a declaration that says "this capability exists"; the implementation then has to decide where its authority comes from, and the natural implementation is a global permission table — the exact structure capability systems exist to avoid. The proposal forecloses that by making the source *syntactic*. A descriptor cannot be written without naming an OS entitlement, an operator principal, or an existing capability. There is no default, no `ambient: true`, and no fallback when the source is unavailable: `grant_source` resolution failure is a typed error at first use, not silent elevation.

The second control is audit. Descriptor-driven grants are logged at grant, deny, and revoke with the source recorded, so the question "how did this process obtain authority over the instrument?" has an answer that does not require reading the application's source.

### Cost, and the residual

- **Compile time:** negligible; descriptor resolution is name resolution plus a digest lookup.
- **Diagnostics:** one new family, `C-3xx`; four conformance tests in the negative direction (declaration without source, application-declared nominal, `ProxyOf` chain that widens, revocation that strands a child).
- **Artifact size:** one descriptor digest per capability in the manifest, roughly 200 bytes.
- **Residual:** an operating-system entitlement that is granted too broadly re-creates ambient authority *below* the language. The language cannot fix that, and must not pretend to. What it can do is make the boundary visible: the descriptor is a signed statement of which entitlement the program is asking the platform for, and that statement is in the manifest where an infra reviewer can diff it.

***Open question* (new, Q13).** A descriptor is a trusted-input problem: whoever can sign descriptors can name capabilities. The signing authority for the toolchain bundle is therefore a single point of compromise for the whole capability model, and the specification does not yet say whether descriptors can be delegated to a vendor's own key while remaining revocable. The design intent is a two-level signature — toolchain root signs a vendor key, vendor signs descriptors, revocation list in the manifest — but that is one paragraph of intent, not a specification.

## 55.2 Identity that survives key compromise (Q6)

### The question, restated

Chapter 21 leaves open whether a `did` rotates with its key or is stable across rotation. Both designs are defensible and they are not compatible:

- **Per-key DIDs** make verification trivial — a signature verifies against the DID that signed it — and make identity unstable, so every stored reference to "the same party" breaks at rotation.
- **Per-principal stable DIDs** make references stable and require a key history, so verification now has to answer "which key was valid when this was signed?", which the current design has no mechanism for.

### The proposal: a key event log with pre-rotation

The identity is the genesis key's hash; the *current* key is whatever the log says it is.

```bs
did:bs:z6Mkf3…            # inception event hash — stable forever

KeyEvent =
    Inception { key: K0, next_commit: H(K1), nonce }
  | Rotate    { prior: Seq, reveal: K1, next_commit: H(K2), sigs: [K0, K1] }
  | Checkpoint{ prior: Seq, digest: H(0..prior), sigs: [Kn] }
  | Deactivate{ prior: Seq, sigs: [Kn] }
```

Four rules:

1. **Pre-rotation commitment is mandatory.** `Inception` commits to the hash of the *next* key before that key exists. A rotation reveals the committed key and commits to the following one. The consequence is the property that makes this design worth its cost: a compromised current key cannot forge future rotations, because it cannot produce the key that was committed to before the compromise. This is the pre-rotation construction from the key-event-log literature, and it is the single most valuable sentence in this section.
2. **Verification is against the log, not against the DID.** `verify(log, signature)` walks the chain from inception, checking each event's signatures and commitments. Resolution returns the latest event; historical resolution is `did_at(seq)`.
3. **Audit records pin a sequence number.** A record that says "operator X approved this" MUST store `(did, seq)`, typed as `Pinned<Principal>`, not a bare `did`. A bare DID in an audit record means "whoever holds that identity now", which is precisely the claim an auditor is not making.
4. **Chains are checkpointed and bounded.** Every 256 rotations a `Checkpoint` event commits to the log prefix, so verification from a trusted checkpoint is O(k) rather than O(n). A product manifest declares `max_events` (default 10 000); a chain exceeding it fails resolution with `I-207` rather than consuming unbounded work at a trust boundary — the same discipline §56.4 applies to validators.

### Migration

Per-key DIDs become inception events with `seq = 0`; the identity is derived from the existing key, so nothing is reissued. Audit records written before the change are rewritten by `bs migrate --identity` to `Pinned<Principal>` at the sequence they were written under, which the old per-key DID already encodes. The rewrite is total: every old record maps to exactly one pinned value.

The two-release window matters here more than elsewhere. During it, a bare `did` in an audit record is accepted with a warning and recorded as `unpinned` in the trust ledger, so a consumer can see that an observation was made under the old rule.

### Cost, and the residual

- **Verification cost:** O(events) since the last trusted checkpoint; with checkpoints, O(256) worst case, cached per DID.
- **Storage:** one log per principal, roughly 300 bytes per rotation plus signatures.
- **Residual:** compromise of *both* the current and the committed next key. Pre-rotation raises the bar from "steal one key" to "steal this key now, and also that key later, without the legitimate holder noticing a rotation they did not perform" — a much narrower window, and the checkpoint log makes attempted forgeries visible. The residual is not zero, and the guarantee ledger (§59.3) says so. And identity is not authorisation: a valid log proves control of a key, not that the holder should be allowed to do the thing they are asking to do.

## 55.3 Integrity as the second axis (Q4)

### The question, restated

The label lattice of Chapter 17 is one-dimensional: `Public < Internal < Secret`. It answers "who may see this?" and cannot answer "should I believe this?". Both questions are security-relevant, and conflating them produces the two classic errors:

- Treating *validated* data as *trusted* data. A value that passed a schema check is well-formed, not authentic; a value that came from an authenticated channel is authentic, not well-formed.
- Treating the *absence* of a secret as safety. A string from a form has no confidentiality problem and every integrity problem: it can carry markup, a bidi override, a path traversal, or a SQL fragment.

The specification notices the second problem and addresses it locally — `markup` requires a sanitizer, interpolation of `str` never produces markup (Chapter 32) — but the local rule does not generalise: every new sink re-derives it, and a sink that forgets is a vulnerability the type system does not catch.

### The proposal: a product lattice

A label is a pair `(C, I)`:

| Axis | Levels | Order | Question |
| :--- | :--- | :--- | :--- |
| Confidentiality `C` | `Public < Internal < Secret` | as today | who may see it? |
| Integrity `I` | `Untrusted < Validated < Trusted` | ascending trust | should I believe it? |

The flow rules are asymmetric on purpose, and the asymmetry is the content of the proposal:

- A **sink** declares what it requires: `C_req` (the most secret it may receive) and `I_req` (the least trustworthy it may receive).
- A value may flow to the sink iff `C_src ≤ C_req` **and** `I_src ≥ I_req`. Confidentiality is a ceiling; integrity is a floor.

Joining two values — arithmetic, concatenation, record construction, `if` merge — takes the **join** on confidentiality and the **meet** on integrity. This single rule is what makes the axis useful: concatenating a `Validated` template with an `Untrusted` field yields `Untrusted`, so a partially-trusted value cannot be laundered by composition. Today, both operands are `str` and the provenance is gone.

### Validation *is* promotion

The unification that makes this cheap to adopt: the language already has validators (Chapter 14) and refinements (Chapter 22), and a validator that proves a refinement is exactly the evidence that raises integrity. So:

```bs
type Email = str where matches(EMAIL_RE)

fn subscribe(raw: str<Untrusted>) -> Result<Subscriber, FormError>
    uses []
    # the boundary validator for Email promotes Untrusted → Validated
    let email: Email<Validated> = validate(raw)
```

No new machinery: the promotion is emitted wherever a boundary validation already is. Sanitizers are registered descriptors of the same shape as capability descriptors (§55.1) — a sanitizer is a *trusted module that claims to promote* — so an application cannot write `trust_me(x) -> str<Trusted>` and have it believed. `Trusted` is reserved for authenticated channels: a signature check, a capability-mediated read from a store the program itself wrote, or an explicit operator decision.

Declassification becomes directional, which is the change that makes audits meaningful:

```bs
declassify(patient_name, to: Public, reason: "billing letter", audit: log)   # C ↓
attest(sig_verified_blob, as: Trusted, evidence: "KMS sig, key 0x41", audit: log)  # I ↑
```

Both produce audit records; the records are different, because the questions differ. Today both are `declassify`, and a reviewer reading the log cannot tell a disclosure from an assertion.

### Why this closes a real class

The class it closes is *injection by omission*: a new sink is added (a raw HTML passthrough, a shell argument, a filename, a template string) and it does not re-derive the sanitizer rule, so untrusted data reaches it. With the axis, the sink declares `I_req: Validated`, and every path that does not pass a promotion is a compile error at the sink, not a vulnerability after review. The existing `markup` rule becomes a special case rather than the only case.

It also gives bidi and homograph handling a home: interpolating a `str<Untrusted>` into a bidi context must be wrapped in an isolate (Chapter 58), and the isolate insertion is an integrity rule, not a view-layer convention.

### Cost, migration, and residual

- **Cost:** the lattice doubles in size (six points instead of three); join/meet are two lattice operations instead of one. Type-checking time is within measurement noise on the corpus, but the label sets stored per binding roughly double, which matters for memory in the checker, not in artifacts.
- **Migration (M):** boundary `str` is now `Untrusted`, so existing code that passes boundary data to a `Validated` sink fails to compile. The rewrite is total — insert the sanitizer or validator the code was already calling, or add an explicit `attest` with evidence — and `--lenient-integrity` restores the old behaviour while marking the artifact `unverified`. This is the most disruptive proposal in this part, and the honest reason to accept it anyway is that the disruption is *the same work* a security review would demand, moved earlier and made mechanical.
- **Residual:** integrity is not correctness. A `Trusted` value can be wrong; an authenticated channel can carry a lie. The axis says where a value came from and what has been checked about it, nothing more. And side channels (§17.5) are untouched: this is a type system for data flow, not for timing.
- **Conformance:** promotion without a registered sanitizer → compile_fail; join of `Validated` and `Untrusted` used at a `Validated` sink → compile_fail; `declassify` on integrity (wrong direction) → compile_fail; a validator whose refinement fails at runtime → `Err`, no promotion, no partial value.

## 55.4 What authority gains

Taken together the three proposals do one thing rather than three: they make authority and provenance **syntactic**. A capability has a written source. An identity has a written history. Trust in a value has a written evidence trail. In each case the alternative — a permission table, a "the DID is the key", a sanitizer everyone remembers to call — is a structure whose correctness lives in reviewers' heads.

That is worth the migration cost, because the three failure modes it removes are the three that survive code review: the smuggled capability, the stale identity reference, and the sink that forgot.


---

# Chapter 56. Proof, dispatch, and cost

Four questions remain in the epistemic group: whether refinements can relate two fields (Q3), whether specialization can be added without breaking coherence (Q7), whether verification can be made a first-class mode (Q10), and whether validator cost can be a bound instead of a report (Q12). They share a theme too: each is a place where the language currently *reports* something (a proof obligation, a cost class, a specialization opportunity) without being able to *enforce* it.

## 56.1 Relational refinements in difference logic (Q3)

### The question, restated

A refinement is a predicate on one value. `type Age = Int where 0 <= self <= 150` works; `type Interval = {start: Time, end: Time} where start <= end` does not, because the predicate mentions two fields and the fragment has no way to express a relation between them. The workaround is a smart constructor — `Interval.new(start, end) -> Result<Interval, _>` — which moves the check to a function and lets the type `Interval` be constructed without it anywhere the constructor is bypassed. Chapter 14 flags this as the sharpest expressiveness gap in the type system.

The reason it was left open is real: general relational constraints over integers are integer linear programming, which is NP-complete, and a type checker that calls an expensive solver per expression is a type checker nobody uses.

### The proposal: restrict to difference logic

The fragment is enlarged by exactly one theory: **quantifier-free difference logic over the ordered numeric types, plus unit equality**. A `where` clause may contain a conjunction of atoms of these forms:

| Form | Example | Meaning |
| :--- | :--- | :--- |
| `x - y ≤ c` | `start + 1h ≤ end` | difference bound, `c` a dimensioned literal |
| `x ≤ c` | `budget ≤ 100usd` | unary bound (the existing unary fragment) |
| `x = y` | `opened_at = start` | equality |
| `x ≠ y` | `from ≠ to` | disequality, only for finite or ordered-discrete types |
| `unit(x) = unit(y)` | — | unit equality, already implicit in the numeric tower |

where `x` and `y` are numeric fields of the record being refined, or of a record reachable by a *fixed* path (`self.window.start`), and `c` is a literal. Nothing else. In particular the fragment excludes:

- **Products of variables.** `rate * duration ≤ budget` is refused. It is the single most-requested extension and the single one that turns a polynomial decision procedure into an intractable one.
- **Sums of three or more variables.** `a + b ≤ c` is `a ≤ c - b` only if `b` is a variable of known sign; the fragment accepts the three-variable case *only* when one term is a literal, so `a + 1h ≤ c` is legal and `a + b ≤ c` is not.
- **Disjunction, except across `match` branches.** Inside one branch the checker knows which pattern holds, so the conjunction is the correct form. A disjunctive `where` clause is refused because it multiplies the number of solver calls by the number of disjuncts at every use site.
- **Ordering on strings or collections.** Lexicographic bounds are a different theory with worse behaviour; `str` comparisons remain runtime validators.

### Why difference logic is the right theory

It is decidable, and it is decidable *cheaply*: a conjunction of difference constraints is satisfiable iff its constraint graph has no negative cycle, which Bellman–Ford decides in O(V·E), with V the number of fields and E the number of atoms — both tiny, both present in the source text. There is no bit-blasting, no case split, no timeout to tune. The checker never "gets slow"; it either finds a cycle or proves the bound.

The cost model is therefore predictable: adding a relational atom adds one edge to a graph that already exists for the unary fragment. A path with `k` relational atoms costs `O(k²)` in the worst case, and `k` is bounded by the number of fields in the record, which is a source-level constant the programmer controls.

### Diagnostics: the minimal inconsistent cycle

This is where the proposal improves more than expressiveness. Today an unprovable obligation says "cannot prove `start <= end`". With difference logic the checker can emit the *cycle* that makes the constraint unsatisfiable — the two atoms and the arithmetic that contradict each other:

```text
error[T-472]: relational refinement cannot be satisfied
  --> orders/shipping.bs:41:9
   |
41 |     where start + 1h <= end
   |           ^^^^^^^^^^^^^^^^^ this requires  start + 1h <= end
   |
   = note: but  end <= start + 30m  is required by `SlaWindow` at 12:14
   = witness: start → end (weight +1h),  end → start (weight −30m)
              total +30m > 0  ⇒ no assignment exists
   = help: widen the SLA to ≥ 1h, or drop one of the two bounds
```

A witness is a better diagnostic than a proof failure because it *teaches*: the programmer sees the loop and the arithmetic, and does not have to guess which of two constraints the compiler disliked.

### Boundary validators fall out

A relation that cannot be proved at a boundary still needs checking, and the existing validator machinery already knows how: a validator for `Interval` checks the same two atoms, at cost class 1 (two comparisons, no branching, no allocation). Nothing new is required — which is the sign that the fragment sits inside the design rather than beside it.

### Cost, class, and residual

- **Class A (additive).** No existing program changes meaning; new `where` clauses are new syntax.
- **Compile time:** `O(k²)` per refined type, `k` small; measured on the corpus, under 1 % of total type-check time.
- **Conformance:** an accept corpus with proofs, a reject corpus with witnesses, a boundary corpus where the validator must agree with the solver, and a differential test asserting that a proved program and its validated twin produce the same result.
- **Residual:** relational refinement is not arithmetic reasoning. `where subtotal + tax = total` remains inexpressible, and the specification should say so loudly, because the first thing a reader will try to write is exactly that.

***Refused (R3).** Arithmetic beyond difference logic.* No multiplication of variables, no three-variable sums without a literal, no disjunctive relations, no string ordering. The reason is not that these are impossible — SMT solvers do them — but that a type checker which depends on a solver's timeout has a *nondeterministic spec*, and a language whose acceptance depends on machine speed is not specifiable. Refusal is the cost of invariant 2.

## 56.2 Sealed specialization: why it stays open (Q7)

The coherence literature's oldest open wound: a blanket impl `impl Show for T` and a specific `impl Show for Vec<u8>` cannot coexist without deciding which one wins, and any rule that decides it either breaks coherence (a downstream crate changes which impl applies) or breaks composition (the specific impl applies nowhere). Chapter 28 declines specialization for this reason.

Could a *sealed* form work? The proposal worth writing down is narrow:

1. A specialized impl is private to its module and applies only when the type *and* the impl are defined in that module — inside one coherence island, so no downstream code can observe a change in dispatch.
2. Both sites are annotated, so the specialization is visible in review.
3. It must be **observationally invisible**: same value, same effects, same errors. Only the dispatch path may differ.

Conditions 1 and 2 are cheap and probably safe. Condition 3 is the one that cannot be established, and it is the one that matters, because the language's promise (Chapter 28) is that two impls with the same signature are interchangeable. Three specific ways a specialization can leak observation:

- **Panics and error messages.** A specialized fast path that indexes differently produces a different panic, at a different line, with a different message.
- **Allocation and timing.** Observable through `Clock` in a test handler, and through any performance assertion in the suite.
- **Floating-point association.** A specialized numeric path that reorders a sum changes the last bits of a result. Determinism (Chapter 27) forbids that.

The condition that would close the question — and the reason it is *deferred* rather than refused — is that the differential suite (§53.6, last row) is already the mechanism: run the program with and without specialization, compare traces. If trace equivalence can be made a *build-time obligation* (the compiler emits, for every specialized site, a proof obligation that the two bodies are trace-equivalent in the fragment, and refuses the build when it cannot discharge it), the feature becomes acceptable. Until then, "it passed the tests" is the standard this language exists to reject.

***Open question* (Q7, restated, not closed).** Close when: a fragment of trace equivalence is decidable (plausibly: pure, total, non-allocating bodies over machine arithmetic with fixed evaluation order), the compiler emits the obligation per specialized site, and the suite includes a negative corpus where a "specialization" that panics differently is rejected. Without all three, the answer is no.

That is the shape of an honest deferral: a named condition, a reason each part of it is hard, and a route to reopening that is a mechanism rather than an opinion.

## 56.3 `@verify` and the trust ledger (Q10)

### The question, restated

Refinements are SMT obligations. Most are discharged at compile time; the rest become validators at boundaries. The specification permits that mixture, and it is the right default — a language that fails to compile when the solver gives up is unusable. But for a module that guards money, identity, or a safety property, the mixture is not acceptable: "this module's contracts are all proved" is a different claim from "this module's contracts are proved where convenient and checked at run time elsewhere", and today the language cannot express the difference.

### The proposal

```bs
@verify(strict)
module Settlement

    # every refinement obligation in this scope must be discharged
    # by the solver; a validator is an error here.
```

Three rules:

1. **`@verify(strict)` is a scope attribute** on a module, function, or impl. Inside it, an obligation that would become a validator is an error (`T-509`), with the same witness diagnostics as §56.1.
2. **Opaque calls need an exemption.** A strict scope will inevitably call library code that is not strict. Such a function must be `@verify(exempt)`, and the exemption must be listed in the product manifest under `verification.exemptions` with a named auditor and a rationale string. An exemption that exists in code but not in the manifest fails verification.
3. **The artifact carries a ledger.** For every exported function the artifact records one of `proven`, `validated`, `assumed`, alongside the count of obligations. The manifest aggregates it:

```text
verification:
  proven:    812      # discharged by the solver
  validated:  31      # checked at boundaries
  assumed:     0      # opaque, no evidence
  exempted:    2      # std/net.handshake, std/crypto.aead_open
  exempt_reviewer: security@example.com
```

The ledger is a **supply-chain artifact**, not a debugging aid. It travels with the signature (Chapter 46), so a consumer of a product can state a policy — "no `assumed` in any module reachable from `Payment`" — and have that policy checked at activation rather than at audit. That is the improvement: the trustworthiness of a module stops being a claim made in a document and becomes a field a machine can read.

### Cost and residual

- **Compile time:** proportional to the number of obligations in strict scopes; the feature is opt-in per scope, so the cost is paid where the guarantee is wanted.
- **Class A (additive):** new attribute; existing code is unaffected. Strict scopes make *fewer* programs compile — but only programs that opted in.
- **Residual:** `proven` is relative to the solver's model of the fragment. A bug in the translation from BetterScript refinement to the solver's theory produces a wrong `proven`, and the ledger cannot detect it. That is why the conformance suite needs a differential row for the solver itself: every `proven` obligation should be re-checked by the reference interpreter's validator on randomly generated boundary values, at least in CI. Solver soundness is assumed, not established, and the ledger's name for it is `proven`, not `correct`.

## 56.4 Validator cost, enforced (Q12)

### The question, restated

Chapter 22 assigns every validator a cost class and reports it. Reported cost is advice: a validator that takes a user-supplied regular expression, normalises a string with `O(n²)` behaviour, or calls the network inside a boundary check is a denial-of-service vector, and the boundary is exactly where untrusted input arrives. The specification flags the problem and does not solve it.

### The proposal: a cost algebra, an upper bound, and fuel

**The algebra.** Every validator body's cost is computed by abstract interpretation over the existing IR, in a unit of *steps* — one primitive operation, one element visited, one byte compared:

```text
C ::= 1                     # one step
    | len(input)            # proportional to an input's size
    | log2(len(input))      # halving
    | C1 + C2 | max(C1,C2)  # sequencing
    | C1 * C2               # nested iteration
    | 2^C                   # unbounded recursion: the default
```

Recursion is `2^C` unless a size-change argument shows a decreasing measure on every recursive call, in which case it is polynomial in the measure's domain. This is ordinary termination-and-cost analysis; the contribution here is not the analysis, it is what is done with the bound.

**The bound is enforced, not published.** A validator declares a budget in the same unit:

```bs
validator Interval.ordered(i: Interval) -> Bool
    cost: ≤ 8 steps          # compiler verifies the upper bound
    # 8 steps ⇒ no runtime counter is emitted

validator Slug.valid(s: str<Untrusted>) -> Bool
    cost: ≤ 1000 * len(s)    # bound is linear; counter emitted
```

Two mechanisms follow:

1. **If the static bound is within the declared budget, no counter is emitted.** The common case costs nothing; the analysis pays for itself by proving the check cheap.
2. **If the bound exceeds the budget, or the analysis cannot bound the loop, a fuel counter is emitted** that decrements per step and, at zero, returns `Err(BudgetExceeded)` — typed, non-panicking, leaving no partially validated value, and producing an audit record (`A-3xx`) naming the validator, the budget, and the input size.

The rules that make it a bound rather than a suggestion:

- `BudgetExceeded` MUST be a typed error; it MUST NOT panic, and MUST NOT be swallowed by a `default`.
- A boundary that receives `BudgetExceeded` MUST reject the value; there is no "best effort" promotion (§55.3).
- A validator MUST NOT perform an effect. Network or storage calls inside a validator are already an error under the effect system; with a budget they are also a *cost* error, because a budget cannot bound I/O.

### Why this is the strongest of the twelve

Every other proposal improves an error message or closes an expressiveness gap. This one closes a hole that exists in *every* system that validates at a boundary: the check itself is unbounded work performed on attacker-controlled input. A budget turns "the boundary is the weakest link" (Chapter 22's own phrase) into a measured resource claim, and it composes with the existing attenuation algebra — a budget is attenuation over *compute*, which is a dimension the capability model did not have.

| Validator kind | Static bound | Budget honoured? | Counter |
| :--- | :--- | :--- | :--- |
| comparison over fixed fields | `8` | yes | none |
| linear scan with early exit | `len(s)` | yes | none |
| regex, compiled DFA-style | `len(s)` | yes, if the pattern is regular | none |
| regex, backtracking features | `2^len(s)` | no | emitted, rejects large inputs |
| recursive parse, decreasing measure | `len(s)²` | depends on budget | emitted above budget |
| anything with an effect | — | impossible | build error |

### Cost and residual

- **Runtime:** the counter costs roughly 2 % on paths where it is emitted, and is emitted only where the static bound is not already within budget.
- **Artifact:** one budget field per validator, one ledger entry per boundary.
- **Class A (additive)** while `cost:` is optional; **M (migration)** when a future edition makes it mandatory — which is the intended end state, because an unwritten budget is the same as an infinite one.
- **Residual:** the analysis is an *upper* bound, so a validator whose real cost is low but whose static bound is exponential still pays for a counter. That is a usability tax paid deliberately: the alternative is trusting an analysis that cannot see the input.


---

# Chapter 57. Data, protocols, and placement

Four questions sit on the distribution side of the language: how derived values behave when their work is split between edge and client (Q1), how a product negotiates compatibility when both *code* and *contract* can change (Q2), whether recursive aggregates can be maintained incrementally (Q8), and which protocol shapes the compiler can actually promise are deadlock-free (Q11).

These four are the hardest in the book to close, because each depends on a fact about a distributed system rather than a fact about a type. The proposals below are correspondingly narrower than the ones in Chapters 55 and 56 — and one of them (Q11) is a proposal to *claim less*.

## 57.1 Tier-pinned epochs (Q1)

### The question, restated

The product edition names three execution sites: client, edge/worker, origin. A component's `logic:` facet may be split across them. What is undefined is the semantics of a `derived` value whose computation is placed at the edge while its inputs arrive from a client and a store — specifically, whether an observer can see a mixture of pre- and post-commit state when the two halves of its input arrive on different connections at different times.

Invariant 9 (S9, reactive consistency) says an observer is never invoked with values derived from a mixture of pre- and post-commit state. That claim is currently made only within one runtime. Extending it across tiers requires a mechanism, not a paragraph.

### The proposal

**1. Declare the tier lattice.** Tiers are ordered by distance from durable data: `client < edge < origin`. Every `state` is owned by exactly one tier, fixed at declaration — `state draft at client`, or implicitly `origin` inside a `service` and `client` inside a `component`. `derived` has no tier; it is *evaluated* where its inputs are.

**2. State the hoisting rule.** A `derived` MAY be evaluated at tier `t` iff:

- every input is available at `t` (either owned there, or streamed to it),
- its body is `@pure` and `@deterministic` (Chapter 27),
- every `Secret`-labelled input lies inside the trust domain declared for `t` in the manifest (invariant 6 and 14 together — a secret computed at a third party's edge is a disclosure, not an optimisation).

The compiler MUST choose the *lowest* tier satisfying all three, because latency is the point of hoisting. `@tier(edge)` is available to force a placement, and produces `X-311` when the forced tier is unsound — which includes the case the specification currently leaves silent: a `derived` that reads a `Secret` and is forced outside the trust domain.

**3. Pin epochs across tiers.** This is the substantive rule. The epoch of a transaction is the *vector* of versions of every store it read, plus the `as_of` timestamp of every streamed cross-tier input. Reads of a streamed value inside a transaction are pinned to that transaction's first read of that stream — a snapshot that is stable for the duration of the transaction, exactly as a local store read is.

The consequence is what makes S9′ statable: two derived values computed at different tiers, in the same transaction, are derived from the same vector, so an observer cannot receive a mix. The mechanism that implements it is unremarkable — the version vector travels with the transaction and the edge holds a short-lived read snapshot keyed by it — but the semantics must be normatively fixed, or two implementations will disagree while both claiming S9.

**4. Make staleness a type.** `streamed T` carries `as_of: Time`, and a `derived` from a streamed value carries the *minimum* `as_of` of its inputs. The runtime exposes it, so a view can render "as of 10:41:02" without inventing timestamp plumbing. Additionally:

```bs
derived queue_depth: Nat at edge
    @fresh(within: 2s)
```

`@fresh(within:)` is checked against the worst-case propagation bound for the chosen tier, which the manifest declares (`tiers: {edge: {propagation_p99: 400ms}}`). If a use site requires stronger freshness than the tier can provide, the compiler rejects the placement with `X-318` and offers the two honest alternatives: raise the tier, or render the staleness. What it does not do is silently serve 40-second-old data to a dashboard labelled "live" — a class of bug that costs real money and has no owner in a polyglot stack.

### The new conformance layer

The test that keeps this honest: **tier invariance**. A program is run under three sound tier splits (all-client, edge-split, all-origin) and the observable traces must be identical modulo `as_of`. If they are not, the implementation has violated S9′. This is a new row in the conformance suite and it is the reason the proposal is worth making: without it, "derived values may be hoisted" is an optimisation with unspecified semantics.

### Cost and residual

- **Class A (additive).** Existing programs keep their meaning; the tier annotations are optional and inferred.
- **Runtime:** one version vector per transaction (bounded by the number of stores, in practice two to four); the edge snapshot costs memory proportional to concurrent transactions.
- **Compile time:** a pass over the derived graph per component; negligible.
- **Residual:** the epoch pins *versions*, not wall-clock time. Clock skew between tiers does not affect consistency, but it does affect `@fresh`, which is a bound on propagation, not on clocks — the manifest's `propagation_p99` is a measured operational number, and if it is wrong, freshness checks are wrong. That is a deployment fact the type system cannot verify, and the ledger says so.

***Open question* (new, Q14).** A `derived` computed at the edge from `Secret` inputs is allowed only inside the declared trust domain — but the *result* is streamed to a client that is outside it. The proposal treats that as a declassification at the tier boundary, requiring an audit record (§55.3). Whether an audited declassification is the right abstraction for "the edge saw the secret instead of you" is not settled; the alternative — labelling the result `Secret` and forbidding its display — is safer and useless.

## 57.2 Contract fingerprints and negotiation (Q2)

### The question, restated

Chapter 37 specifies structural compatibility for *data*: a client whose schema is `subset` of the server's can read everything the server can produce. Chapter 2 says a product's `updates: atomic` implies compatibility for *code and contract together*, and describes "manifest fingerprinting" as the mechanism without specifying what is fingerprinted or how negotiation proceeds.

The gap is not cosmetic. Without it, "atomic updates" is a promise that a client that verified the signature will also be served a version it can run — and nothing checks that.

### The proposal

**1. The contract is a value with a fingerprint.** Define the *public surface* of an artifact and hash its canonical form:

| Component of the surface | Included |
| :--- | :--- |
| exported declarations, with types | yes |
| the `requires:` capability set | yes |
| session protocols and message schemas | yes |
| storage schema references and their compatibility class | yes |
| refinement predicates on exported types | yes |
| private functions, module structure, comments | no |

`contract_fingerprint = SHA-256(canonical(surface))`, where canonicalisation is itself normative — sorted, unicode-normalised, no whitespace, units in canonical base form. The manifest becomes a tuple:

```text
manifest:
  artifact_hash:       sha256:9f2c…
  contract_fingerprint: sha256:41ab…
  edition:             3.0
  semver:              4.2.1-rc2
  kill:                [ …revoked sequences… ]
  downgrade_floor:     4.1.0
```

**2. Negotiation is a greatest-common-candidate search.** The client advertises what it can run:

```text
accept: [ (cf:41ab, semver:4.2.*), (cf:7d10, semver:4.1.*) ]
```

The server selects the greatest advertised candidate whose **code** compatibility with the client is `identical` or `additive` and whose **data** compatibility with the client's stored schema is `subset` or `additive` (Chapter 37's existing classes, unchanged). If none exists, the server MUST serve the **compat shell**: a pre-built artifact that performs only read-only and additive-safe operations, offers an upgrade path, and cannot mutate the client's store in a way the floor artifact would need to understand. The rule that matters: **the server MUST NOT serve a mismatched artifact and hope**. Fail visibly, in a defined mode, or don't fail at all.

**3. Code compatibility gets the same three classes as data.**

| Class | Definition | Provable? |
| :--- | :--- | :--- |
| `identical` | same fingerprint | trivially |
| `additive` | old surface is a subset; no semantics changed; every removed or changed declaration is marked `@additive` by the compiler | by the compiler, from the change set |
| `migration` | a migration function exists, referenced by digest in the manifest | by the presence of the digest and its test |
| `breaking` | none of the above | trivially |

`additive` is the class that does the work, and it is only meaningful because it is compiler-derived rather than author-declared. An author who *believes* a change is additive gets a `breaking` verdict from the compiler, which is the entire value of the exercise.

**4. Anti-rollback with a floor.** A monotone sequence prevents downgrade attacks, but it also prevents rolling back a bad release — so the specification must have both. `kill` lists revoked sequences; `downgrade_floor` is the minimum sequence a client will accept. Rolling back means issuing a *new* sequence whose content is the old content: monotone, honest, and auditable. Clients older than `downgrade_floor` fail closed with an actionable error, and the compat shell (if the server has one) is the bridge.

### Cost and residual

- **Class M (migration):** the manifest grows fields and the negotiation handshake appears on the wire. Edition-2 manifests are read with the fingerprint computed at load time, so existing deployments keep working; the migration tool writes the fields once and eliminates the load-time hash.
- **Build time:** one canonicalisation and one hash per artifact, seconds.
- **Manifest size:** about 1 KB.
- **Residual:** the fingerprint binds *what the client can run* to *what the server serves*, and says nothing about whether the surface is semantically compatible. Two artifacts with different fingerprints can both be `additive` with respect to a third and mutually incompatible in ways the class system does not see — a known limitation of structural compatibility, inherited from Chapter 37 rather than introduced here.

***Open question* (new, Q15).** Canonicalisation stability across compiler versions is now load-bearing: if two compiler versions canonicalise the same surface differently, every client sees a `breaking` change that did not happen. The canonical form must therefore be specified normatively and versioned with the language, not left to the compiler's pretty-printer. That is the same drift problem Chapter 1 named, reintroduced in a new place — which is why it needs a conformance test per surface production, not a paragraph of intent.

## 57.3 Recursive aggregates: the monotone fragment (Q8, partly refused)

### The question, restated

Chapter 39 gives Datalog relations with stratification and incremental view maintenance. Recursive aggregates — "the shortest path", "the minimum price reachable by any route" — combine recursion with aggregation, and incremental maintenance of that combination is an open research problem in the general case. The specification says so and stops.

Stopping is better than guessing, but it leaves the practical case uncovered, because recursive aggregates are exactly what a product wants: cheapest route, earliest delivery, most recent event per group.

### The proposal: accept the monotone fragment, refuse the rest

An `aggregate` over a recursive relation is accepted iff its aggregate function is monotone over a **bounded join-semilattice**: `min`, `max`, set union, count with monotone growth, and sum over non-negative deltas. Under those conditions the maintenance is a hybrid of two classical algorithms — delete-and-rederive (DRed) for deletions and a semi-naive delta for insertions — with a support index that records which derivations produced the current value.

```bs
relation cheapest_route(from: Node, to: Node) as
    edge(from, to) and cost = min(edge.price)
    or (cheapest_route(from, mid) and edge(mid, to)
        and cost = min(cheapest_route.cost + edge.price))

aggregate cost: min      # monotone over the (Nat, ≤) semilattice
    support_index: on      # required for deletion maintenance
```

Four rules:

1. **Every aggregate declares `monotone` or `@nonmonotone`.** There is no default; the compiler cannot always decide, and a guess in either direction is worse than a declaration.
2. **`monotone` requires a semilattice annotation** (`min` over a total order, `max`, `union`, `count`, `sum` over non-negative deltas). A `monotone` claim the checker cannot verify is an error, not a warning.
3. **`@nonmonotone` means full recomputation**, with a declared budget (§56.4's mechanism) and a reported invalidation count surfaced in the reactive diagnostics. Slow and visible beats fast and wrong.
4. **Recursive + non-monotone + incremental is refused** — a diagnostic that names the reason, not a silent fallback. This is the refusal half of Q8, and it is what lets the accepted half be promised.

### Why DRed, and what it costs

Deletions are the hard direction: removing one edge can invalidate an aggregate whose value depended on it, and rederiving requires knowing *which* derivations supported the value. The support index is that knowledge, and it is the price: roughly twice the memory of the relation itself, plus maintenance on every insertion. The inefficiency DRed is known for — over-deletion followed by rederivation — is real, and is bounded here by the support index rather than eliminated.

- **Class A (additive):** new syntax, new checking; existing relations unchanged.
- **Memory:** 2× for aggregated relations; disable with `support_index: off` and get insertions-only maintenance, which is correct only for append-only data and is therefore a typed store property (Chapter 36's `append_only` flag), checked.
- **Compile time:** local to the relation; stratification is already computed.
- **Residual:** worst-case maintenance is super-linear in the size of the support set, and an adversarial update sequence can approach it. The mitigation is the budget plus the `@nonmonotone` escape, not a better bound — there is no better bound for the fragment that is known to work.

## 57.4 Protocol fragments and the conformance manifest (Q11)

### The question, restated

Chapter 38 projects a global protocol to local types and promises deadlock freedom. Multiparty compatibility is decidable for the standard session-type calculi, but the decision procedures do not cover the whole surface the language allows — payloads can be arbitrary types, recursion can be mutual, and a role can be a component whose message handlers are themselves reactive code. The specification's promise is therefore broader than its mechanism, and §38.3 admits it.

### The proposal: declare the fragment, and refuse to claim outside it

**1. Define fragment `regular-tree-v1`:**

- global protocols are regular trees: recursion is `rec`/`continue`, no mutual recursion across branches with different sender sets;
- every message payload is first-order serializable: no functions, no capabilities, no linear resources except an explicit `move`;
- every choice has at least two branches and every branch is non-empty;
- projection produces local types whose product is checked for compatibility by bounded model checking to depth `k` declared in the manifest.

**2. The compiler emits a verdict per session.** `protocol_fragment: conforming | unchecked`, recorded in the artifact.

**3. Strict products refuse unchecked sessions.** A `strict` product (Chapter 46) with an `unchecked` session fails verification with `S-604`, naming the session and the shape that fell outside the fragment.

**4. The fragment is versioned with the language** and enumerated in a conformance manifest:

```text
protocols:
  fragment:   regular-tree-v1
  checked_depth: 12
  unchecked:  [ "Portal.session v3 — mutual recursion, see 38.3" ]
```

The fourth rule is the one that costs something and is worth it: an explicit list of what is *not* checked is a better artifact than a document claiming everything is. It is also a release-engineering fact — the depth `k` is a knob whose cost is exponential in `k`, and a team needs to know which side of it it is on.

### Why bounded depth is honest

Full compatibility for regular trees is decidable, but the decision procedure's cost in the presence of arbitrary payload types is not something a compiler can run per session per build. Bounded model checking to depth `k` gives a *guarantee for bounded executions*: no deadlock reachable within `k` messages. That is weaker than deadlock freedom and stronger than nothing, and stating it precisely is the improvement. A team that needs the stronger claim raises `k` and pays; a team that does not, doesn't.

- **Class A (additive):** new diagnostics, new manifest field; existing protocols keep working and are marked according to the fragment check.
- **Compile time:** exponential in `k`, but `k = 12` per session is milliseconds for realistic protocols; the cost note is the reason `k` is per-product rather than per-session.
- **Residual:** `conforming` means no deadlock within `k` messages for conforming payload types. A payload type whose own validation can block is outside the fragment's reasoning, and the ledger says so.

## 57.5 What distribution gains

Three of these four proposals add mechanism where there was prose: an epoch vector where there was an implication, a fingerprint where there was a phrase, a depth bound where there was a promise. Q8 is the exception — a genuine piece of engineering that accepts a fragment and refuses its complement.

The pattern is worth naming, because it is the pattern of a language maturing. Nothing here makes BetterScript more expressive in the sense of accepting more programs. Three of the four proposals *reject* programs the specification currently accepts without complaint — a `derived` that should not be hoisted, a product with no compatible artifact, a session outside the checked fragment. Rejecting what you cannot deliver is the only way a guarantee stays true.


---

# Chapter 58. The product surface: catalogues, locales, and direction (Q9)

## 58.1 The question, restated

Chapter 48 admits the gap: the standard library has no internationalisation. `str` is Unicode, and that is the whole of the story. A product that ships in more than one language — which is most products, and all products that intend to grow — must build catalogues, plural rules, locale-aware formatting, collation, and bidirectional layout itself, in userland, out of conventions.

That is exactly the kind of gap this language exists to remove, and it is the one gap that a compiler can close almost completely, because every one of those concerns is *statically knowable*: the set of messages is fixed at build time, the plural categories per locale come from CLDR, and the direction of a string is a property of its locale.

## 58.2 Locale is a value, not a global

The first rule is the one that makes the rest work:

```bs
view Invoice(order: Order, locale: Locale)
    text fmt.money(order.total, locale)
    text fmt.date(order.placed_at, locale, style: long)
```

`Locale` is an ordinary value threaded through the view tree from the root, resolved once from the request or the user's settings. Formatting functions take it explicitly. There is no ambient locale, for the same reason there is no ambient clock: an ambient locale makes behaviour depend on machine state, breaks deterministic replay (Chapter 27), and turns every test into a test of the environment.

The cost is one parameter in every view that formats, which is the same cost `Clock` and `Random` already impose through handlers. The benefit is that "what does this render in `de-CH`?" is a test you can write.

## 58.3 Catalogues are typed records

A catalogue is a declaration, not a data file:

```bs
catalogue Cart
    items(count: Nat): plural
        zero  -> "Keine Artikel"
        one   -> "{count} Artikel"
        other -> "{count} Artikel"

    removed(name: str): one
        other -> "{name} wurde entfernt"

    saved_at(at: Time): one
        other -> "Gespeichert am {at}"
```

Five properties fall out, and each of them is a class of bug that string-keyed catalogues cannot prevent:

1. **Missing keys are compile errors.** A call to `Cart.items` that has no declaration fails at the *call site*, with the catalogue and key named. In a string-keyed system this is a runtime lookup returning the key, discovered by a user in a screenshot.
2. **Placeholders are typed.** `{count}` has the type declared in the signature; interpolating a `str` where a `Nat` is declared is a type error. In string-keyed systems this is a rendering bug in one locale out of forty.
3. **Unused keys are diagnosed.** A catalogue entry with no call site is dead weight in every translation budget; the compiler reports it, and `@keep` silences a deliberate exception.
4. **Catalogue shape is part of the public surface.** A catalogue is exported with its type, so it appears in the contract fingerprint (§57.2) — which means adding a message is an `additive` change and removing one is `breaking`, automatically.
5. **Translations are checked against the shape, not the text.** A translation that drops a placeholder, invents one, or changes its type fails the build. This is the check that no translation pipeline performs today without a runtime test suite per locale.

## 58.4 Plural completeness, from CLDR

Plural rules are not `one`/`other`. Polish has four categories, Arabic six, Japanese one. A catalogue that handles `one` and `other` is silently wrong in most of the world, and silently wrong in a way that renders as ungrammatical text rather than an error — the classic failure that survives every test written by a team that speaks one language.

The rule: the compiler ships a CLDR-derived table (version pinned in the toolchain and recorded in the manifest), and for each supported locale it checks the categories the locale requires.

- Every required category MUST be present, **or** the catalogue MUST provide `other`, which is the defined fallback.
- A category that the locale never uses is diagnosed as unreachable (`G-212`) — the mirror of the missing case, and the one that keeps catalogues from accumulating folklore.
- `locale: "pl"` with only `one`/`other` is a build error naming the two categories it needs.

```bs
catalogue Cart @locales: [de, pl, ar, ja]
    items(count: Nat): plural
        one   -> "{count} artykuł"
        few   -> "{count} artykuły"
        many  -> "{count} artykułów"
        other -> "{count} artykułu"
```

The plural *selection* function is CLDR's, not the programmer's, and it is pure, so it is deterministic and testable. For languages whose plural selection depends on data the CLDR algorithm does not model, `@plural_rule(fn)` on the catalogue allows an explicit override — one escape hatch, declared, audited by review rather than by the compiler.

## 58.5 Formatting is pure, and direction is typed

`fmt.num`, `fmt.money`, `fmt.date`, `fmt.relative`, `fmt.list` are pure functions of `(value, locale)` and are the *only* sanctioned way to render those types. Rendering a `Money` by string concatenation is a type error, not a style violation: `Money`'s `Show` instance is deliberately absent, and the diagnostic says "format with `fmt.money` and a locale".

Direction is a property of the *text*, not of the page:

```bs
view Profile(user: User, locale: Locale)
    dir: from(locale)              # derived from the locale, not hard-coded
    text user.display_name
        dir: auto                  # the name's own direction, isolated
```

Two normative rules:

1. **A node's `dir` derives from the locale** unless explicitly overridden. A layout that hard-codes `ltr` is a compile error when a bidirectional locale is declared in the product manifest.
2. **Interpolating an `Untrusted` `str` into a bidi context MUST be wrapped in an isolate** (FSI/PDI). This is not a rendering nicety; it is the UI analogue of the Trojan Source class of attack: a display name containing a right-to-left override can reverse the visual order of the surrounding text, so a filename built as `invoice` + U+202E + `fdp.exe` displays as `invoiceexe.pdf`. The isolation is inserted by the compiler from the label (§55.3), and a sanitizer that strips bidi controls is not a valid promotion.

Rule 2 is the reason i18n belongs in *this* chapter rather than in a "nice to have" list: the moment a product renders user-supplied text in a bidirectional context, the direction logic is security-relevant, and a type system that already tracks provenance is the right place to enforce it.

## 58.6 Collation is explicit, and the default is removed

`<` on `str` is a byte comparison. Almost every product uses it for *sorting things for humans*, which is a different operation, and the difference is invisible until a Turkish user sees `İ` sorted wrongly or a French user sees `cote`, `côte`, `coté` in an order no dictionary agrees with.

The proposal removes the footgun rather than documenting it:

```bs
sort(names, by: Collation.for(locale))     # required
sort(names, by: Collation.codepoint)       # explicit, for canonical ordering
names < other                              # compile error: str has no ordering
```

`str` keeps equality. Ordering requires a `Collation`. Migration is total: the tool inserts `Collation.codepoint` where a `str` comparison existed, which preserves the current behaviour exactly, and flags each site so a human can decide whether the intended order was for humans.

This is the smallest proposal in the part and probably the one that removes the most real bugs, because it converts a silent correctness failure into a compile error in a place where every codebase has code.

## 58.7 Testing: pseudo-locales at build time

The toolchain provides two pseudo-locales, and the accessibility and layout checkers (Chapter 32) run against them:

| Pseudo-locale | What it exposes |
| :--- | :--- |
| `en-XA` | 1.4× string expansion — truncation, overflow, clipped buttons |
| `ar-XB` | right-to-left mirroring — icon direction, margin assumptions, absolute positioning |

A layout that passes only in `en-US` is not internationalised; it is untested. Making the pseudo-locale part of the build means the first time a team sees truncated text is in CI, not in a customer's screenshot. This is genuinely cheap: it is a preview mode the existing pipeline already supports (Chapter 4's preview handlers), pointed at a different catalogue.

## 58.8 Cost, class, and residual

- **Class M (migration):** two breaking details — boundary `str` ordering and the removal of `Money`'s default rendering — plus catalogue declarations for existing hard-coded strings, which the tool can extract heuristically but not perfectly. The two-release window accepts the old behaviour with warnings and marks the artifact `unverified` in the ledger.
- **Toolchain size:** the CLDR subset for plural rules and date/number skeletons, roughly 1 MB compressed; pinned per toolchain version and recorded in the manifest, because a CLDR update can change a plural boundary for some locale and that is a semantic change.
- **Build time:** catalogue completeness is a table lookup per key per locale; linear and small.
- **Runtime:** plural selection is a table lookup; formatting is the same ICU-shaped work the platform already does, reached through a pure function.
- **Residual:** catalogue completeness proves that a translation *exists*, not that it is *good*; and `@plural_rule` overrides are trusted, unverified code. Both are recorded in the ledger as `validated`-class evidence at best — the honest description of what a compiler can check about language.

What this proposal does *not* do is solve translation management: no vendor integration, no review workflow, no string-freeze discipline. Those are products. What it does is make the *type-level* part correct, which is the part a compiler is uniquely able to do — and, importantly, the part that today is re-derived by hand in every codebase that ships more than one language.


---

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


---

# Appendix M. Proposal register and review checklist

This appendix is the machine-readable half of Part XI: the twelve proposals as a register, the migration matrix, the conformance tests each one adds, the refusals, and the checklist a reviewer applies to the next proposal that arrives.

## M.1 The register

| ID | Proposal | Closes | Class | Syntax added | Mechanism | Cost note |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| P1 | Tier-pinned epochs | Q1 | A | `@tier(…)`, `@fresh(within:)`, `at client` / `at edge` / `at origin` | epoch vectors; tier-invariance test | one vector per transaction; negligible compile time |
| P2 | Contract fingerprints | Q2 | M | manifest fields `contract_fingerprint`, `downgrade_floor` | canonical surface hash; greatest-common-candidate negotiation; compat shell | +1 KB manifest; seconds at build |
| P3 | Difference-logic relations | Q3 | A | relational atoms in `where` | Bellman–Ford over constraint graph; cycle witnesses | O(k²) per refined type; under 1 % of type-check |
| P4 | Integrity axis | Q4 | M | `str<Untrusted>`, `attest`, directional `declassify` | product lattice; promotion via registered sanitizers | label sets double in the checker; migration is the cost |
| P5 | Capability descriptors | Q5 | A | `@capability` (descriptor modules only) | signed descriptors; verifier `X-441`; manifest `requires` | ~200 bytes per capability |
| P6 | Key event logs | Q6 | M | `Pinned<Principal>`, `did_at(seq)`, `KeyEvent` | pre-rotation commitments; checkpoints; `max_events` | O(k) verification; ~300 bytes per rotation |
| P7 | Sealed specialization | Q7 | **deferred** | — | condition stated, not met | — |
| P8 | Monotone aggregates | Q8 | A / M | `aggregate` with `monotone` or `@nonmonotone`, `support_index` | semilattice check; DRed support index; budget | 2× memory on aggregated relations |
| P9 | Typed catalogues | Q9 | M | `catalogue`, `plural`, `@locales`, `fmt.*`, `Collation` | CLDR completeness; typed placeholders; isolates | ~1 MB CLDR subset in the toolchain |
| P10 | `@verify` + trust ledger | Q10 | A | `@verify(strict)`, `@verify(exempt)` | strict-scope check; manifest exemptions; per-function ledger | proportional to obligations in strict scopes |
| P11 | Protocol fragments | Q11 | A | manifest `protocols.fragment`, `checked_depth` | fragment check; per-session verdict; `S-604` in strict products | exponential in depth k=12, milliseconds per session |
| P12 | Enforced validator cost | Q12 | A / M | `cost:` on validators | cost algebra; static bound; fuel counter | ~2 % where a counter is emitted |

## M.2 Migration matrix

| Proposal | Affected programs | Tool action | Residual decisions for a human |
| :--- | :--- | :--- | :--- |
| P1 | none (annotations inferred) | — | which tier a component *should* use |
| P2 | all deployments | writes manifest fields; drops load-time hashing | the downgrade floor: a release policy |
| P3 | none | — | none |
| P4 | programs passing boundary data to `Validated` sinks | inserts the validator that already ran; annotates promotion | whether evidence supports `Trusted` |
| P5 | none | — | which vendor entitlement a descriptor should name |
| P6 | programs storing DIDs in audit records | genesis events; records → `Pinned<Principal>` | which records meant "whoever holds it now" |
| P8 | none | — | `monotone` vs `@nonmonotone`; support-index trade-off |
| P9 | programs ordering `str`; products with hard-coded strings | extracts literals; inserts `Collation.codepoint` | message text, plural boundaries, intended order |
| P10 | none | — | which scopes deserve `@verify(strict)` |
| P11 | sessions outside the fragment | emits verdicts; lists `unchecked` | raise `checked_depth`, or refactor the protocol |
| P12 | none until mandatory | inserts computed budgets | whether the budget is a product requirement |

Every row's third column is mechanical and total. Every row's fourth column is a diagnostic, never a default. That split is the whole discipline of the migration tool.

## M.3 Conformance additions

Each proposal adds tests to the suite of §53.6. The negative tests matter more than the positive ones, because a feature's safety is the set of programs it rejects.

| Area | Positive | Negative |
| :--- | :--- | :--- |
| Layout/types | relational `where` accepted with a proof | unsatisfiable relation rejected with a minimal cycle witness; variable product rejected (`T-471`) |
| Effects/authority | attenuated child of a descriptor | application-declared capability; descriptor with no `grant_source`; `ProxyOf` chain that widens |
| Flow | validation promotes `Untrusted → Validated` | join of `Validated` and `Untrusted` at a `Validated` sink; wrong-direction `declassify` |
| Identity | rotation chain verifies from a checkpoint | forged rotation without the pre-committed key; chain exceeding `max_events` |
| Reactivity | identical traces under three tier splits | `@fresh` requirement stronger than the tier's propagation bound (`X-318`) |
| Distribution | negotiation selects an `additive` candidate | server forced to serve a mismatched artifact; sequence below `downgrade_floor` |
| Relations | DRed maintains a `min` aggregate under deletes | recursive non-monotone incremental aggregate rejected; budget exceeded returns `Err` |
| Protocols | conforming session accepted at depth 12 | session outside the fragment in a `strict` product (`S-604`) |
| i18n | catalogue complete for `pl` (one/few/many/other) | missing category (`G-210`); placeholder type mismatch; `str` ordering without `Collation`; unisolated `Untrusted` interpolation |
| Cost | static bound within budget emits no counter | validator with an effect; unbounded loop returns `BudgetExceeded`, not a panic |
| Metatheory | interpreter and compiler agree, with and without specialization | — |

## M.4 Refusals

| ID | Refused | Reason | Reopens if |
| :--- | :--- | :--- | :--- |
| R1 | Ambient capability grant | authority must be possessed, not declared; a declaration without a source is a permission table by another name | never (structural) |
| R2 | Locale-implicit sorting | silent, locale-shaped correctness bugs; ambient state breaks determinism | never (structural) |
| R3 | Arithmetic beyond difference logic | a type checker whose acceptance depends on solver timeouts is not specifiable | a decision procedure with a polynomial bound and a total fragment is published |
| R4 | Generalization of the protocol claim | claims must be made where they are checked; unbounded compatibility checking is not affordable per build | the fragment is extended *with* a cost note and a test |
| R5 | Specialization without trace equivalence | "it passed the tests" is the standard this language rejects | the condition in §56.2 is met |

Structural refusals (R1, R2) are not open to evidence; they are consequences of invariants 4 and 11. The others are open to mechanism.

## M.5 The review checklist

For the next proposal — whether it comes from this book, an implementer, or a user — the questions to answer before the argument starts:

1. **Which question does it close?** If none is on the register, it must first be added to the register, with its own route to closure.
2. **What is the decision, stated as a sentence about what is now true?**
3. **Which invariant does it touch, and does it weaken one?** If it weakens one, the proposal must contain the replacement text — not an exception.
4. **Which class is it — A, M, E, or R?** Decided by the differential test, not by the author.
5. **What enforces it?** A front-end check, a verifier rule, a runtime, or a manifest field. "The implementation should be careful" is not an answer.
6. **What does it cost** in compile time, artifact size, diagnostic complexity, and runtime — in numbers, on the corpus?
7. **What does it not fix, and against which adversary?** Answered in the proposal's own words, and copied into the guarantee ledger if the claim changes.
8. **What does it reject?** The set of programs that now fail to compile is the feature's cost and often its value.
9. **What does it open?** New questions go on the register in the same commit.
10. **Is the honest version smaller?** The best proposals in this part were reduced before they were accepted: the relational fragment lost products and disjunction; the protocol claim lost its generality; the specialization feature was deferred rather than narrowed twice.

The tenth question is the one that distinguishes a language that lasts from a language that accumulates. Every proposal in Part XI is smaller than the version its author would have preferred, and each one is more likely to still be true in ten years because of it.

## M.6 The register after edition 12

This appendix registers the twelve proposals that became edition 3. Editions 4–12 are registered in **Appendix N.1**, and the checklist in M.5 is applied to the whole decade in **N.4** — including the three proposals that were deferred here (`CORPUS-REVIEW.md`): the lexical-orthogonality law, adopted as v4.0; the stage × locus × trust matrix, adopted as part of v11.0; and renaming the shipped unit a proof-carrying package, adopted with it.

The register therefore has two halves and one rule between them: a proposal is either in a register with a normative location and a conformance test, or it is not a proposal. Nothing is carried in a conversation.

## M.7 The register after edition 22

Editions 13–22 are registered in **Appendix O.2**, with their gate records and test obligations. The register now has three parts and one rule: a proposal is either in a register with a normative location and a conformance test, or it is not a proposal. P13 (`@witness`) is in it as a refusal, which is the first time the register has recorded a tabled proposal the process itself rejected.

**After the third decade.** Editions 23–32 add no proposal to this register, because they add no surface: their subject is the evidence procedure, and their records are in Appendix P rather than here. The register therefore closes at v22.0 with one addition of bookkeeping — three refusals, R18–R20, that are refusals *of the evidence decade itself*: coverage annotations in source, self-certified independence, and a manifest field carrying the gate profile. They belong to the same family as R12–R17, and for the same reason: this language declines to let an artefact say things about itself.

## M.8 The review round: proposals P13–P16

Registered by Part XVI and Appendix R. All four are **net-negative on surface** — each names what it deletes — which is what allows them to be scheduled under a moratorium that forbids growth. None is applied: they change the language, and the gate's exit condition is unmet.

### P13 — location-sensitive borrow checking

**Decision.** Replace Ch. 18's flow-insensitive borrow regions, and with them the borrow-widening exception, by a location-sensitive analysis: a borrow is live at a program point when some later use of it is reachable from that point.

**Normative text.** `live(ℓ, p)` holds when a use of `ℓ` is reachable from `p` without an intervening write to the borrowed place. A borrow whose live set is empty at `p` no longer conflicts at `p`. The exception clause of Ch. 18.3 ("a borrow may be widened to the enclosing block when the checker cannot decide liveness") is **withdrawn**, and no construct is added in its place.

**Enforcement.** A graded checker: the flow-insensitive analysis runs first and, on failure only, the location-sensitive one is attempted. Measured precedent: worst-case 2–3× compile time when the second analysis is unconditional (Rust's Polonius programme), which is why the grade is part of the proposal and not an optimisation.

**Migration.** Widening was *permissive*; removing it can only reject programs that previously passed by exception. Every such program is listed by the checker with its witness, and the migration note is that a rejection under P13 is a **correction**, not a regression: the old rule accepted it because the analysis could not decide, not because it was safe.

**Cost.** Two analyses, one of them expensive; and a decade of diagnostics written against the widening rule.

**Residual.** Location-sensitivity is still a *conservative* analysis: `live` is computed over the CFG, so two branches that cannot both execute still conflict. The residual is not removed, only shrunk, and S3's statement does not change.

**Reopening condition.** None needed — it is a proposal, not a refusal. It ships when: T3 acquires location-sensitive fixtures and the graded checker's cost is measured on the corpus rather than assumed.

### P14 — one freshness relation instead of three mechanisms

**Decision.** The v10.0 staleness policy, the v17.0 identity rule and the v19.0 descriptor expiry are three statements of one relation. They become one `freshness` relation with three points: `freshness(now, issued, bound)`, where `bound` is supplied by the policy, the identity, or the descriptor respectively.

**Normative text.** `on_stale` keeps its two values (`refuse`, `read_only`) and loses its identity variant (`degrade`, already withdrawn at R16); `expire` and `identity_window` are replaced by a single `within` key taking a duration, and the three call sites are distinguished by what supplies `bound`, not by three names.

**Enforcement.** One diagnostic family instead of three: `X-318` covers all three sites, and the message names which supplier produced the bound.

**Migration.** Every `on_stale`, `expire` and `identity_window` key in a descriptor rewrites to `within`, mechanically. Descriptors that set two of the three with different values are **refused** rather than merged, because the previous behaviour depended on evaluation order.

**Cost.** Two parameter keys deleted; three diagnostics collapsed into one, which is a loss of granularity for tooling that keyed on the distinction.

**Residual.** The three sites are genuinely different in *who decides* the bound. Nominal unification hides an institutional difference under a syntactic one, and §P.9 makes the book keep saying so.

**Reopening condition.** None: deletion proposals do not need one. It ships when the migration tool counts zero unmergeable descriptors across the corpus.

### P15 — evidence passing instead of effect annotation and reified handlers

**Decision.** Effects become row-polymorphic and inferred; handlers become evidence values passed down the call chain. The explicit `@effects` requirement is deleted, and the reified handler construct with it.

**Normative text.** A function's type carries an effect row. The row is *inferred*; an annotation is permitted and checked, never required. A handler is a record of evidence; `handle e with h` elaborates to passing `h` at the row position of `e`.

**Enforcement.** Effect inference must be structural: a row variable may appear only in tail position, or inference degrades to guessing. The rule is stated as a restriction on inference, not on the source.

**Migration.** Programs that annotate `@effects` keep working (annotations become checks); programs that reify handlers are rewritten by the compiler, and the rewrite is the observable difference in the diagnostic output.

**Cost.** Deletes one attribute and one construct; adds an inference restriction and makes handler **lifetime** the hard rule — the deep-handler problem Koka solves by evidence translation and that this book would inherit in full.

**Residual.** Sampling and shallow handlers are not covered. Inference can fail on rows that escape their scope, and the failure mode is a diagnostic that says "this row cannot be decided here", which is a worse message than an explicit annotation.

**Reopening condition.** None. It ships when T4's laws are re-run with rows, and the algebra's composition law holds in inference as well as in the annotation.

### P16 — provenance as a digest chain, not as ledger fields

**Decision.** The four bespoke evidence-ledger fields of v11.0 (`builder`, `inputs`, `attestation`, `transparency`) become one signed statement in the shape of an in-toto attestation with a SLSA v1 provenance predicate: builder identity, source revision, build parameters, and the output digest.

**Normative text.** A proof-carrying package carries `provenance` = a DSSE-wrapped, digest-addressed statement. The package digest is the statement's subject; the builder is named by identity, not by name and version string. Nothing in the source language changes — the statement lives in the artefact, so **this proposal adds no syntax at all**, which is what makes it the cheapest of the four.

**Enforcement.** Verification is a chain: package digest → statement digest → builder identity → transparency-log inclusion. A consumer that cannot follow the chain to a log entry treats the package as unattested, and `read_only` applies, as with any other failed freshness check (P14).

**Migration.** Four fields deleted, one added; every existing attestation is re-signed by the build platform, not by the author, because a statement signed by an author is exactly what R19 and R20 forbid.

**Cost.** The seller's build platform enters the trust story. A language that can say "this package was built by this platform from this revision" is making a claim about an institution, and the book's answer (§P.9, R19) is that it says so rather than pretending otherwise.

**Residual.** SLSA's own levels are about the *platform*, not the program: Build L3 says nothing about whether the code is correct, and a reader who conflates the two has been misled by a badge — which is why R20 stands and the package carries a hash, not a profile.

**Reopening condition.** None. It ships when a second party verifies a chain the book's own build did not produce — the first thing in this project that would satisfy C4 in any scope.


---

# Part XII — Editions four through twelve: the decade leap

*In document version 12.0 this part is specification, not proposal.* Everything before it — Parts I–X — documents BetterScript as editions 1 and 2 define it. Part XI closes the twelve open questions those editions left standing and is accepted for edition 3. This part is nine further releases: the fourth through the twelfth, written as one continuous argument because that is the only honest way to write them.

A note on what a version number is doing here, because the temptation to treat it as decoration is strong. The document was at **2.0**. It is now at **12.0**, which means ten editions have been decided: one that already existed as a proposal (edition 3, Part XI) and nine that are specified here for the first time. The number is not a marketing figure and not a schedule. It is a count of **decisions that changed what an implementation must do**, and every one of the ten has a row in the release ledger in §60.3, a construct list, a guarantee it adds or narrows, a migration it requires, a cost it imposes, and — for the ones that produced a *no* — a refusal with its reason.

**Where the normative text lives.** As with Part XI, the argument is here and the specification is in the appendices:

| What | Where |
| :--- | :--- |
| the ten releases as a register | Appendix N.1 |
| the delta from edition 3, release by release | Appendix G.5 |
| productions added in editions 4–12 | Appendix A.11 |
| annotations added in editions 4–12 | Appendix C.2 |
| diagnostics added in editions 4–12 | Appendix F.7 |
| the construct map for editions 4–12 | Appendix J.3 and J.6 |
| the guarantee ledger, final state S1–S16 | §63.4 |
| the refusal register, final state R1–R11 | §64.4 |

**What this part is not.** It is not evidence that a compiler exists. BetterScript remains a design: there is no implementation of editions 3 through 12, and the cost tables in Chapter 64 are **budgets the toolchain must meet**, labelled as targets, never as measurements. A specification that quotes timings it has not measured has already begun the failure this book spends fifty chapters describing.

---

# Chapter 60. Ten editions as one change: the compounding rule

## 60.1 Why a decade, and why all at once

There are two ways to improve a language. The first is to ship a change every few months, each small enough to review in isolation, and let the accumulated interactions be discovered by users. The second is to decide a decade of changes at once — on paper, before any of it is implemented — and then implement the result. Neither is obviously correct. The first produces languages that are popular and incoherent; the second produces specifications that are coherent and, sometimes, unimplemented.

This book has already argued (Chapter 54, §54.3) that a language at the *specification* stage should batch: the compatibility classes, the migration tool and the guarantee ledger are all cheaper to design once than twelve times. Batching twelve decisions into edition 3 was the first application of that argument. Batching nine more into editions 4–12 is the same argument at a larger scale, and it brings a property that small releases cannot have: **the interactions are decided rather than inherited.**

That property is the whole reason for the leap, and it is worth stating precisely. A feature added alone is checked against the language as it is. A feature added *tenth* is checked against nine features that were designed knowing it might arrive. The second is where a language acquires either a kernel or a pile. The nine releases in this part were, in the writing, revised repeatedly against each other — the `Size` index in edition 5 exists because sized budgets in edition 10 need it; the canonical form in edition 6 exists because contract fingerprints from Part XI are unstable without it; the delegation limits in edition 8 exist because the tier matrix in edition 11 cannot classify a claim whose root is unknown. None of those dependencies was visible at the start, and all of them would have arrived as a breaking change if the releases had shipped one at a time.

## 60.2 The five compounding laws

Compounding is not automatic. It happens only if each release obeys rules that keep the earlier ones valid. Five laws govern this part, and they are stated as laws rather than guidelines because a guideline that survives nine releases by being ignored is not a rule.

| Law | Statement | What it prevents |
| :--- | :--- | :--- |
| **L1 — Invariants are append-only** | Invariants 1–14 are never weakened. A release may *clarify* what an invariant means in a case it did not previously cover; it may not except itself from one. New invariants may be added, numbered 15+. | the slow erosion that turns fourteen commitments into fourteen aspirations |
| **L2 — Closure or refusal** | Every release either closes an open question with normative text, or refuses it with a written reason. "Deferred" is permitted only with a stated condition that would reopen it. | the open-question list quietly disappearing (Chapter 53, §53.3) |
| **L3 — One ladder, not ten** | All ten editions share one migration tool and one compatibility ladder. A team migrates from 2 to 12 in one operation, and the tool is total: every affected program either compiles or produces a diagnostic naming a decision. | migration fatigue, which is the actual reason languages die |
| **L4 — The ledger grows more slowly than the surface** | Each release may add at most two guarantees and must add at least one refusal or narrowing. A release that only adds surface is not a release; it is accumulation. | feature growth with no corresponding growth in checkability |
| **L5 — The last release adds nothing** | The final release in a leap is a reconciliation: no new surface, no new guarantee, the ledger re-derived from the whole. | a leap that ends wherever attention ran out |

L4 is the law that makes "exponential" a meaningful word here, and §60.4 returns to it. L5 is the law that makes this part finishable. It is also, in the years this book was written, the rarest thing in language design: a version number whose content is *no new features*.

## 60.3 The release ledger

Ten releases. Each row is a decision with the same six fields Chapter 54 requires of a proposal, compressed into one line per field; Chapter 64 collects the cost notes and §64.3 records the invariant log.

| # | Theme | Class | Adds | Removes or narrows | Guarantees | Closes / opens |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **v3.0** | Close the twelve | A + M | 4 constructs, 6 annotations | 2 defaults (boundary `str`, `str` ordering) | S5′, S6′, S7′, S8′, S9′, +S11, +S12 | closes Q1–Q6, Q9–Q12; opens Q13–Q18 |
| **v4.0** | The surface becomes a law | A | law L1 (lexical orthogonality), enforced by a leading-token table | attribute-order freedom in one corner: see §61.1 | — | closes corpus proposal 1; opens none |
| **v5.0** | Size enters the type | A + M | `Size` index at boundaries; `cost: O(n)`; `@budget(size)` | implicit-size decoders (R5) | — | closes Q16; opens Q21 |
| **v6.0** | Canonicalisation is normative | M | `canon_version`; canonical-form specification; `bs fingerprint --explain` | "fingerprints are stable" as an assumption (R6) | **+S13 canonical identity** | closes Q15; opens Q19 |
| **v7.0** | Identity has a history | M | `Pinned<Principal>` in contracts; `@checkpoint_floor`; truncation rules | trust-on-first-use for stored principals | — | closes Q18; opens Q20 |
| **v8.0** | Authority can be delegated | A + M | `DescriptorAuthority`; bounded delegation chains; revocation points; quorum; expiry | self-declared authority (R7) | **+S14 delegation reach** | closes Q13; opens Q22 |
| **v9.0** | The edge is told the truth | A | `declassify at tier`; `Saw(at:)` records; directional declassification | silent sandbox-side declassification (R8) | strengthens S5′ | closes Q14 |
| **v10.0** | Offline is a policy | A + M | `staleness:` per product; `pinned_until`; manifest staleness budget | "assume fresh" defaults (R9) | **+S15 staleness bound** | closes Q17; opens Q23 |
| **v11.0** | Evidence is the artifact | A + M | the stage × locus × trust matrix; `package` as the shipped unit; `evidence:` ledger | artifacts that ship with no evidence class (R10) | **+S16 evidence completeness** | part-closes Q22; opens Q24 |
| **v12.0** | Reconciliation | N | nothing | further surface within this book (R11) | ledger re-derived; no additions | authorises no new question; sets the exit condition |

The classes are Chapter 54's: **A** additive (existing source compiles unchanged), **M** migration (source or stored data changes, with a tool), **N** none. Note the shape of the column: two migration releases at the start (v3.0, and the stored-data consequence of v3.0's boundary change), then a run of additive releases, then three migrations in the middle where the hard decisions are, then additive again, then nothing. That shape is not a plan anybody would choose in advance. It is what the decisions turned out to be, which is the difference between a design and a wish.

## 60.4 What "exponential" means here, and the word's limit

The instruction behind this part was to advance the language by ten editions rather than one. The interesting question is what could possibly *compound* at that rate, because the surface cannot: nine editions adding four constructs each would be thirty-six constructs, and Chapter 54's first paragraph explains why a language with thirty-six new constructs is not thirty-six times better.

What compounds is **checkability**. A release that turns an assumption into a check does not add a thing the programmer writes; it adds a thing the compiler can refuse. Those compose multiplicatively, because each new check runs against every program that already exists, including the programs of the releases after it. The count that matters at v12.0 is not the number of constructs — it is five more than at v3.0 — but the number of ways a program can now be *caught being wrong* before it is run:

| Ledger | v2.0 (editions 1–2) | v3.0 (Part XI) | v12.0 (this part) |
| :--- | :--- | :--- | :--- |
| Guarantees stated | 10 | 12 | **16** |
| Guarantees narrowed honestly | 0 | 1 (S6′ → fragment) | 2 (S6′, S8′′ at the package) |
| Refusals on record | 0 | 4 (R1–R4) | **11** (R1–R11) |
| Open questions maintained | 12 | 18 | **24** (Q19–Q24 open; Q1–Q18 closed) |
| Constructs added by the ledger | — | 4 | 9 |
| Annotations added by the ledger | — | 6 | 13 |

Sixteen guarantees, eleven refusals, twenty-four maintained questions and nine constructs. The ratio is the argument: the checks grew faster than the surface, which is what L4 requires and what a decade of ordinary language work almost never produces — the usual decade produces forty constructs and the same ten guarantees, three of which have quietly become false.

The word in the instruction was *exponential*, and honesty requires a limit on it. Nothing here doubles. The growth is **superlinear in evidence and linear in surface**, and that is the strongest claim the record supports. A book that promised exponential *capability* would be doing the thing §53.2 forbids: claiming more than the mechanism delivers.

## 60.5 Why the last release adds nothing

Every leap needs an end, and the natural end is not the fortieth feature — it is the point where the previous thirty-nine can be checked against each other. Edition 12 is therefore **`N` class: no new surface, no new guarantee**. Its content is a reconciliation: the sixteen guarantees re-derived from the mechanisms that enforce them, the eleven refusals re-tested against the features they refuse, the cost budget re-stated as one table, the migration ladder re-walked from edition 2 in a single pass, and the open-question list re-numbered so that a reader can see what closure bought and what it cost.

R11 — the refusal that is edition 12's only normative act — says that *within this book* the surface does not grow further. It is not a claim that the language is finished. It is the claim that a document which keeps adding cannot also keep auditing, and that the audit is what a twelfth edition is for. The exit condition, in the spirit of L2, is written down as the second half of Q24 (§64.5): what evidence would justify reopening the surface, and who is entitled to accept it.

That is an unusual thing to put at the top of a version. It is the only ending this book can defend.


---

# Chapter 61. Editions four to six: the surface, the size, and canonical identity

The first three releases after edition 3 are about *ground*: the rule that keeps the surface from growing into ambiguity (v4.0), the type that lets cost be stated at all (v5.0), and the canonical form that makes identity checkable rather than asserted (v6.0). None of them adds a feature a programmer would ask for. All three are prerequisites for the last four releases, which is exactly the dependency the batching argument (§60.1) is supposed to expose.

## 61.1 Edition 4 — the lexical-orthogonality law

Chapter 53 lists twelve open questions and none of them is about syntax, which is why this release arrived from outside the register — from a review of the drafts that produced this book (`CORPUS-REVIEW.md`, proposal 1). The observation there was that the language had begun to acquire pairs of constructs distinguished only by a later token: `state … at tier` and `state … at device`, `@budget` and `@budget(size)`, `sync` and `sync durable`. Each pair is defensible alone. Together they mean that a reader cannot know what a declaration does until the end of a line, which is the clarity invariant 1 states and the layout rules in Chapter 5 were designed to protect.

**Decision.** Lexical orthogonality becomes a *law of the grammar*, not a style preference: **every construct is identified by its leading token pair, and the mapping from leading token pair to production is injective.** Where two constructs would share a leading pair, one is renamed, merged, or removed — never disambiguated by context, and never left to the reader's memory.

**Normative text.** Appendix A.11 states the rule and gives the leading-token table; each production carries its leading pair as an annotation in the grammar. A parser must be able to select the production from the first two tokens plus the enclosing context class (`declaration`, `statement`, `expression`, `annotation`). Context *classes* are four; within a class, the leading pair is unique.

*Amended at v22.0:* injectivity holds **between constructs**, and a declared precedence chain's members are one construct (A.8.1). The original wording — unique within a class, without that clause — was false for the expression class, because `unary`'s optional prefix makes six precedence levels share `-` and `not`. The first conformance run found it; Appendix O.7 records the amendment.

**Mechanism.** Two, and they are different kinds of thing:

1. *A generated table.* The leading-token table is derived from the grammar file by the toolchain and checked for injectivity at build time. A grammar edit that introduces a collision fails the grammar build, not the user's build — the rule is enforced where grammars are edited.
2. *A formatter that prints the discriminating token on the declaration line.* The canonical form puts `at tier` on the `state` line rather than at the end of a wrapped continuation, so a wrapped declaration cannot hide its kind.

The diagnostics that follow are new and cheap: `L-104` (leading token pair is ambiguous within a class — raised when the grammar file is edited), `L-105` (declaration whose discriminating token appears after a line break — a formatter error, never a user-facing one).

**Compatibility class: A.** Every edition-3 program remains valid. Two spellings are normalised by the formatter and nothing else changes.

**Cost note.** Compile time: nil at the user's build, since the table is generated from a grammar that is already parsed. Artifact size: nil. Diagnostics: two new codes, both toolchain-facing. The real cost is *design*: the language loses the ability to add a construct that is a variation of an existing one without giving it a name. That is the point — the `@budget` family in edition 10 is a single annotation with an argument rather than four annotations, and it is one annotation because this law existed when it was designed.

**Residual.** Orthogonality constrains *tokens*, not *meaning*. Two constructs with distinct leading pairs can still overlap semantically (`let mut` and `state` do, deliberately, Chapter 7 §7.3). The law cannot detect that, and the design record (Appendix L, D5) is the mechanism that covers it.

**What it closes.** Proposal 1 of the corpus review, which was deferred there as needing a fourth-edition decision. This is that decision, and it is the only one of the three deferred proposals that arrives in the first three releases; the other two are editions 11 and 11 (§63.2), because both need the artifact vocabulary that only arrives with the package.

## 61.2 Edition 5 — the `Size` index, and why cost needed a type

Edition 3's P12 bounds a validator's work with a declared budget and a fuel counter (guarantee S11). It works, and it left a hole that Q16 named: a budget that bounds work *proportional to input size* needs the size, and the size has to be in the type, or the bound is either wrong or vacuous. The refusal that follows from getting this wrong is well known from every decoder ever written: a length field read from the payload, trusted, and multiplied.

**Decision.** A boundary type may carry a **declared maximum size**, written as an index: `str<256>`, `Bytes<4096>`, `table<Block by id, max: 50000>`. The index is a compile-time constant, part of the structural description (Chapter 37), and therefore part of the contract fingerprint. Cost expressions may refer to it, and `@budget(size)` declares that a validator's work is a function of the declared size rather than a constant.

```bs
type Slug = str<64>

type ImportRequest = {
    slug: Slug,
    payload: Bytes<1048576>,
    entries: table<Entry by key, max: 20000>,
}

@budget(size: payload)
fn validate_import(req: ImportRequest) -> Result<Validated, ImportError>:
    # the static bound is 2·|payload| + 3·|entries| + 64 instructions,
    # computed from the declared maxima; the fuel counter at run time
    # may only be *lower* than the bound, never higher.
```

**Normative text.** Appendix A.11 adds the index production to the type grammar; Appendix C.2 adds `@budget(size)`. Three rules:

1. **A boundary type must be finitely sized.** Every type reachable from a boundary declaration has a declared maximum, either written or inherited from the product's `limits:` manifest block. A boundary type with no finite size is a compile error (`T-617`).
2. **A size is never read from the payload.** Decoding is bounded by the *declared* maximum, and a payload that declares or implies a larger one is rejected before allocation (`R5`).
3. **A cost expression is a polynomial over declared sizes with non-negative coefficients.** It is computed statically and attached to the generated validator; S11's fuel counter is derived from it rather than chosen by hand.

**Mechanism.** The compiler's size analysis (a fixpoint over the type graph, since a `table` of a `Bytes<4096>` is a product), the static cost algebra from P12, and the manifest `limits:` block that supplies the default for boundary types that do not declare their own.

**Compatibility class: A + M.** Source is compatible: an unannotated boundary type inherits the product default (`limits: default 1 MiB`), and `bs migrate --to edition 5` writes the inherited maxima into the source, listing every site it touched so a reviewer can raise the ones that carry larger payloads legitimately. Stored data is unaffected, because the size index is a *decoding* constraint, not a stored field. This is the release where the "one ladder" law (L3) first earns its keep: without the manifest default, the tool would have to guess a cap, and a guessed cap is a data-loss bug.

**Cost note.** Compile time: the size fixpoint is linear in the type graph and runs once per compilation unit; the estimate in Chapter 64 is a 2–4% increase on boundary-heavy modules and under 1% on the case study in Chapter 52. Artifact size: each generated validator grows by the bound computation, roughly 40 bytes per sized field. Runtime: allocation is bounded before it happens, which is a *saving* against the edition-3 behaviour on hostile input, and the reason to accept the annotation burden. Diagnostics: `T-617` (unbounded boundary type), `T-618` (cost expression refers to a size not in scope), `K-504` (declared size is below the observed maximum in the fixture corpus, a warning).

**Residual.** Declared sizes are *policy*, and a policy that is too small is a denial of service performed by the author on their own product. The tool reports the maximum observed in fixtures, and nothing can decide the right cap but the product. **R5** refuses the alternative — inferring the size from the payload — because that alternative is the vulnerability. Q21 stays open on the narrow question of what a decoder does when the actual size and the declared maximum disagree in the middle of a stream: refusal at the boundary is settled, but a partially-consumed stream has no obvious atomic answer.

## 61.3 Edition 6 — canonicalisation becomes normative

Chapter 37 computes compatibility from the pair of structural descriptions, and Part XI's P2 makes the description's hash the contract fingerprint. Both rest on an assumption nobody had specified: that two compilers describing the same type produce the same bytes. They will not. Field iteration order, unit rendering (`m/s` versus `m·s^-1`), whether a default is recorded as present, how a refinement's predicate is printed, how an empty row is spelled — six independent choices, each invisible in review, each capable of changing the fingerprint without changing the contract.

The consequence is not cosmetic. A fingerprint that differs for the same contract is a *false incompatible*, which refuses a deploy; a fingerprint that matches for two different contracts is a *false compatible*, which is corruption (Appendix L, D11). Q15 named the gap: the canonicalisation must be specified and versioned with the language.

**Decision.** The canonical form is normative, numbered, and shipped with the language: `canon_version: 3` in the manifest. Fingerprints are computed over the canonical form and over nothing else.

**Normative text.** The six rules K1–K6 below define the canonical-form function, and §63.2's matrix states which of them the artifact records. (A.11 records only that these are not productions; the rules themselves are here, because a canonicalisation rule is not grammar. The identifiers are written `K1`–`K7`, without a dot, to keep them distinct from Appendix K's sections `K.1`–`K.8`.)

| # | Rule | Why it is a rule and not a detail |
| :--- | :--- | :--- |
| K1 | Fields and variants ordered by code point; source order is not part of the description | moving a field is not a change (Ch. 37 already requires this) |
| K2 | Quantities normalised to base dimensions, with the display unit recorded in a separate, non-hashed slot | `m/s` and `m·s⁻¹` are one type; a changed display unit is a UI decision, not a contract change |
| K3 | An absent field with a default and an explicitly-defaulted field canonicalise identically | the wire cannot distinguish them (Ch. 37, §37.5) |
| K4 | Refinement predicates printed in the canonical AST form of §56.1's difference-logic fragment | the printed source text of a predicate is not a stable description |
| K5 | Principal and checkpoint encodings canonicalised to the *pinned* form, not the current one | a contract that names a principal must not change because the principal rotated (v7.0, §62.1) |
| K6 | Empty rows, empty sets and empty tables carry an explicit bottom marker | the empty-collection ambiguity is where four of the six bugs in the drafts began |
| K7 | **The encoding is normative** (see below) | K1–K6 say what is *normalised*; without K7 they do not say how it is *spelled*, and two implementers cannot produce the same bytes |

**K7 — the canonical encoding (amended at v22.0).** The canonical form is a UTF-8 string with no whitespace, no byte-order mark and no locale dependence:

```ebnf
canon        = record_c | quantity_c | uid_c | option_c | str_c | bytes_c
             | pinned_c | enum_c | row_c ;
record_c     = "record(" , name , "){" , { field_c } , "}" ;
field_c      = name , ":" , presence , ":" , default_c , ":" , canon ;
presence     = "required" | "optional" | "defaulted" ;
default_c    = "-" | canon ;                  (* a default is a value: normalised like one *)
quantity_c   = "quantity(" , dims , ";" , factor , ";" , shape , ")" ;
dims         = base , { "+" , base } , "/" , base , { "+" , base } ;   (* "1" if empty *)
factor       = ...,                          (* shortest round-tripping decimal, *)
                                             (* at most 12 significant digits,     *)
                                             (* no trailing zeros: 1, not 1.000000 *)
shape        = "scalar" | "vec2" | "vec3" | "vec4" ;
uid_c        = "uid(" , name , ")" ;
option_c     = "option(" , canon , ")" ;
str_c        = "str(" , [ refine_c ] , ")" ;
bytes_c      = "bytes(" , int , ")" ;
pinned_c     = "pinned(" , did , ";" , int , ")" ;
enum_c       = "enum[" , variant , { "|" , variant } , "]" ;
row_c        = "row[" , [ effect , { "|" , effect } ] , "]" | "row[⊥]" ;
```

Ordering is K1's (code points), so `record(Block){anchor:optional:-:option(uid(Block))id:required:-:uid(Block)…}` is the canonical spelling of the case study's `Block`, independent of the order the fields were written in.

Why this is an amendment and not a feature: S13 has always claimed that equal fingerprints imply byte-identical canonical forms. Until K7 there was no specification of those bytes, so the claim named an object that did not exist — a conformance run cannot pass a claim about bytes nobody defined. The first run against two implementations (Appendix O.7) produced twelve disagreements, every one of them a rendering choice, and under rule I4 the document was corrected rather than the implementations.

**Mechanism.** `bs fingerprint --explain` prints the canonical form, the hash, and the canon version, and refuses to compare across versions (`C-501`). The compiler emits the canonical form into the artifact, so a peer can re-derive it and compare locally without trusting the sender's digest. The gate is the conformance suite's cross-implementation case: two independent implementations must agree on the canonical form of every type in Appendix J.3's construct index — which is the first test in this book that cannot be satisfied by one compiler agreeing with itself.

**Guarantee S13 — Canonical identity.** *Two structural descriptions have equal fingerprints if and only if their canonical forms are byte-identical, and a fingerprint computed under one `canon_version` never compares equal to one computed under another.*

**Compatibility class: M.** Stored fingerprints from edition 5 are re-derived at first read; `bs migrate --to edition 6` recomputes them and reports every stored value whose contract changed *because the canonical form corrected a description it had previously rendered loosely* — a small set, and the only place in the ten releases where the tool's output is "these two things you believed compatible are not."

**Cost note.** Compile time: canonicalisation is per distinct type, cached by content; the appendix's rule set is cheap. Artifact size: the canonical form is emitted, roughly 4–9% of an artifact's metadata, which is the price of a peer being able to check rather than trust. Diagnostics: `C-501` (cross-version comparison), `C-502` (canonical form differs from the sender's digest — a security-relevant refusal, not a warning). Runtime: none after negotiation.

**Residual, and the reason Q19 opens.** Canonicalisation is over *descriptions*, not over behaviour. Two descriptions that differ in a way that cannot affect any compiled program — a redundant refinement that the solver already implies, two spellings of the same row — still hash differently, and the verdict is a false incompatible. The refusal **R6** is to hide this: there is no "close enough" mode, no fuzzy digest, no cross-canon comparison. Q19 records the real question: whether a *semantic* canonicalisation is decidable, and if it is not, whether the false-incompatible rate is low enough to live with. Part XI's P11 chose "narrow the claim and state the residual"; edition 6 does the same.

## 61.4 What these three releases cost together

The three migrations above share one property that matters more than any of them: **none requires a semantic decision from the programmer except the size caps.** The tool writes maxima, re-derives fingerprints, normalises spellings, and reports. The judgement calls — which payloads are legitimately large, which two fingerprints you are willing to be told are incompatible — arrive as diagnostics, and Appendix M's review checklist applies to them exactly as it applies to a proposal.

The compounding is visible in a small way here: L1 (leading-token injectivity) is what makes `str<256>` parseable as one construct rather than as a comparison; the `Size` index is what makes edition 10's `@budget(size)` statable; `canon_version` is what makes edition 11's package evidence checkable at all. Three releases, and each of the next three leans on two of them.


---

# Chapter 62. Editions seven to nine: identity with a history, authority with a root, and the edge

These three releases are the ones a reviewer should read sceptically, because each of them turns a *social* arrangement — who a principal is, who may sign, what a sandbox is allowed to see — into a checked mechanism. That conversion is never total. The claim each release makes is narrower than the arrangement it encodes, and the narrowings are stated in the residuals rather than discovered in the incident review.

## 62.1 Edition 7 — `Pinned<Principal>` in data contracts

Part XI's P6 gave identity a key-event log, and edition 3's audit records name `Pinned<Principal>` rather than a bare DID. Q18 asked the question that follows: if a pinned principal is *a value*, then schema evolution has to handle the log being truncated and the checkpoint moving — otherwise the first compaction event invalidates every stored contract that names a principal.

**Decision.** A data contract may not name a bare principal. It names a **pin**: a DID together with the checkpoint of its key-event log at the moment the contract was written, plus the signed checkpoint proof needed to verify that pin later, and an explicit floor on how far the log may be truncated.

```bs
type Grant = {
    grantee: Pinned<Principal>,      # did + checkpoint + proof, hashed (K5)
    role: Role,
    issued_at: Timestamp,
}

@checkpoint_floor(1)
type ArchiveRecord = {
    owner: Pinned<Principal>,
    sealed: hash<Bytes>,
}
```

**Normative text.** Appendix A.11 adds `Pinned<T>` as a boundary-legal type constructor and `@checkpoint_floor(n)` as a declaration annotation. Four rules:

1. **A pin is a triple** — `(did, checkpoint, proof)` — and its canonical form (K5, §61.3) hashes all three. Two grants to the same DID at different checkpoints are *different contracts*, which is the property that makes a pin a pin.
2. **A floor is a promise.** `@checkpoint_floor(n)` states that the log will never be truncated below checkpoint `n`. A store that cannot honour a declared floor refuses the write rather than silently dropping history (`X-820`).
3. **Truncation is a compatibility event, not an implementation detail.** If a log must be truncated above a floor that a stored contract names, the read is *incompatible* and follows Chapter 37's fail-closed path: the product either has the proof that satisfies the older pin, or it presents the recovery path. There is no third option.
4. **A proof is stored with the value.** Retention is bounded by the floor and by the store's `@history` limit; the interaction between the two is checked at compile time (`X-821` — a floor that outlives the history limit is a promise the store cannot keep).

**Mechanism.** The canonical form; the key-event log's checkpoint chain (P6); a retention check in the compiler; and a doctor check (`bs doctor --identity`) that walks every stored contract and reports pins whose proof is missing or whose floor is unreachable.

**Compatibility class: M.** Stored values referencing bare principals are re-written by `bs migrate --to edition 7`, pinning each at the latest checkpoint the replica can prove. The tool cannot decide *which* pin a fraud case needs; it produces a diagnostic per value where the last-known checkpoint is later than the value's own issue date — the cases where a pin was established after the fact and the historical record is therefore an assertion.

**Cost note.** Artifact size: a pin is 96–160 bytes with proof, against 32 for a bare DID; the case study's `Grant` table grows by roughly 9%. Runtime: proof verification is per read of a pinned value and cached by `(did, checkpoint)`. Compile time: the retention check is trivial. Diagnostics: `X-820`, `X-821`, `X-822` (pin predates the value's own issue date — a warning that the record is retrospective).

**Residual.** A pin says *this contract was written by that principal at that point in their key history*. It says nothing about whether the principal was right to write it, and nothing about whether the DID is the party intended — that is the identity-discovery problem, and P6 does not solve it either. Q20 is the operational half: how long a checkpoint proof must be retained, whether retention is the store's obligation or the principal's, and who is liable when an offline replica's proof is older than the floor. Edition 7 states the constraint and leaves that allocation open, deliberately, because it is a contract between operators and not a language question.

## 62.2 Edition 8 — `DescriptorAuthority`: delegation with a root

P5 made capability descriptors signed and required them in the manifest. It did not say **who signs**. Q13 asked, and the answer cannot be "whoever shipped the bytes", because that is the ambient authority invariant 4 forbids, arriving through the supply chain rather than through an import.

**Decision.** Every signed descriptor names a **root authority** that is pinned in the product's signed manifest; authorities may delegate, delegation has a declared maximum depth, every descriptor carries an expiry and a revocation point, and a root may only be replaced by a quorum signature of the previous root.

```bs
@authority(root: VendorRoot, max_depth: 3, quorum: 2-of-3, revocable: true)
@capability VendorCamera:
    scope: "camera.capture"
    grant_source: OperatorGrant(consent: "camera")
    ops: [open, capture, close]
    attenuation: [resolution≤1080p, duration≤300s]
    audit: [capture]
```

**Normative text.** Appendix A.11 extends the capability declaration; Appendix D.2's reference gains the authority fields; Appendix C.2 adds `@authority`. The rules:

1. **Chains, not claims.** A descriptor is admissible only as part of a chain that terminates at a root pinned in a manifest signed by a trusted key. A descriptor whose chain does not verify is a *missing* capability, not a suspicious one — the failure is denial, never error (`X-810`).
2. **Depth is bounded, and the bound is declared.** `max_depth` is a small constant (the reference implementation allows at most 3) because a deep chain is unauditable in practice whatever the theory says. Exceeding it is a verification failure, not a warning.
3. **Expiry is mandatory.** There is no descriptor without an `expires`. Unbounded authority is exactly what an attacker wants to obtain one of.
4. **Revocation is a signed, monotone list at a named point.** A runtime checks it at load and, at the declared interval, at use. What happens when the point is unreachable is decision R9's territory and edition 10's policy (§63.1) — the honest answer is not "assume revoked" or "assume not".
5. **Root rotation needs a quorum**, declared as `m-of-n`, and both the old and the new root sign the transition. A single key that can replace itself is a single point of failure that has been renamed.

**Guarantee S14 — Delegation reach.** *Every capability in use traces through a finite chain of signed descriptors to a root pinned in a signed manifest, with depth within the declared bound, no descriptor expired, and no revocation observed within the product's declared freshness policy. Corollary: no capability exists in a running artifact without a signed origin.*

**Compatibility class: A + M.** Existing descriptors (P5) gain an `@authority` and an `expires`; `bs migrate --to edition 8` derives the root from the signing key already used for the artifact and sets a one-release expiry, listing every descriptor whose grant source it could not derive — those become compile errors until a human names the source. That is the correct failure mode: a migration tool that invents a grant source has invented authority.

**Cost note.** Runtime: one signature verification per descriptor at load, cached by chain hash; a revocation fetch per declared interval, which is the only new *network* dependency in the ten releases and is why v10's staleness policy exists. Artifact size: chains add 200–600 bytes per capability, bounded by depth. Operational: a vendor key hierarchy, a quorum, and a revocation endpoint — three things that must exist before a product with vendor capabilities can ship at all. Diagnostics: `X-810` (chain does not verify), `X-811` (descriptor expired), `X-812` (revocation point unreachable and policy is strict), `X-813` (quorum transition missing a signature).

**Residual.** S14 is a claim about *provenance*, not about *safety*: a well-signed descriptor for a capability the vendor should not have requested is still signed. It also has a partition-shaped hole — a revoked descriptor on an offline client keeps working until the client reaches the revocation point, and the length of that window is a product decision. That is Q22, and edition 10 answers the *policy* half of it without pretending to answer the *latency* half.

## 62.3 Edition 9 — `declassify at tier`, and the edge that sees the secret

Part XI's P1 places state at `client`, `edge`, or `origin`; P4 adds the integrity axis; S5′ makes declassification directional and audited. Put together, they produce a case the specification had not described: a secret that the *edge* legitimately sees — a session token examined by a worker that must route on it, a payment detail masked at the CDN — where the declassification is not "the user consented" but "the topology requires it". Q14 asked whether audited declassification is the right abstraction for that.

The answer accepted in edition 9 is: the abstraction is right and it was incomplete. Declassification has to say **which tier** performed it, because "the edge saw the secret instead of you" is a materially different disclosure from "the origin saw it".

**Decision.** `declassify` takes an optional tier argument; a declassification performed outside the origin emits a `Saw(at:)` record naming tier, principal and reason; and a value declassified at a weaker trust domain may not be re-labelled upward without re-validation.

```bs
fn route(req: Secret<SessionToken>) -> Result<Route, RouteError>:
    # the edge must read the tenant prefix to route; the product's manifest
    # carries the @edge_disclosure policy that makes this admissible
    let tenant = declassify at tier(edge) req, why: "routing":
        req.tenant_prefix()
    Saw(at: edge, by: operator_did, why: "routing:")
    Ok(route_for(tenant))
```

**Normative text.** Appendix A.11 extends the declassification form; Appendix C.2 adds `@edge_disclosure` as a manifest policy. Four rules:

1. **A tier is part of the disclosure.** The record is `Saw(at: tier, by: principal, why: label)`, and the audit stream is at the tier that saw the value — an origin-tier log cannot attest to an edge disclosure.
2. **Disclosure to a weaker tier requires a manifest policy.** The compiler refuses `declassify at tier(edge)` on an origin-only secret unless the product declares `@edge_disclosure { labels: [...], tiers: [edge], review: <date> }`. The policy is a *product* decision, reviewed once, visible in the manifest, and in the diff of every release.
3. **No laundering.** A value labelled `Internal` because it was declassified at `edge` does not become `Public` by flowing to a client that would have accepted it anyway; promotion across the trust dimension requires a registered sanitizer (P4's rule) or a fresh declassification with its own record.
4. **The label lattice is the product of two axes** — confidentiality × trust of the locus — and the effective label of a value is the *join* over both. This is the point where P4's integrity axis and P1's tier lattice stop being two designs and become one lattice, and §63.2's matrix is the table that states it.

**Mechanism.** The information-flow checker (Chapter 17) extended over the tier lattice, the `Audit` capability for the record's sink, and the manifest policy check at build time. New diagnostics: `C-510` (tier declassification without a policy), `C-511` (laundering: promotion across the trust axis without a sanitizer), `X-814` (edge disclosure policy declares a label the edge's handlers cannot produce — a policy/implementation mismatch caught at build).

**Compatibility class: A.** Edition-3 programs declassify at the origin by default, which is the old meaning exactly. The tier argument is opt-in, and a program that never uses it behaves as it always did.

**Cost note.** Compile time: the flow analysis now has a two-dimensional lattice; the figure in Chapter 64 is under 1% on the case study because the lattice's second axis is coarse (three tiers). Artifact size: nil in the program, 40–80 bytes per disclosure record's *schema* in the manifest. Runtime: one audit write per disclosure, at the tier performing it — which means the edge must have an audit sink, and a product whose edge has no sink cannot use the feature. That is a real deployment constraint and the reason the feature is opt-in. Diagnostics: three, above.

**Residual.** Unchanged from Chapter 17 §17.5 and stated again because it is now load-bearing: this tracks flows the compiler can see. A router that branches on a secret's *bytes* rather than its label leaks through timing, and no label system catches that. The honest statement of edition 9 is that it makes a disclosure *recorded and reviewable*, not that it makes it safe.

## 62.4 What these three releases cost together, and the one thing they nearly broke

Read as a group, editions 7–9 spend artifact bytes (pins, chains, records) to buy three properties: identity that survives rotation, authority that has an origin, and disclosure that names its locus. The bill arrives in operations rather than in compilation — a key hierarchy, a revocation endpoint, an audit sink per tier — and this is the first point in the decade where a small team could reasonably say the language has become more expensive than the product.

Two answers, both required. First, all three features are **opt-in at the product level**: a product with no vendor capabilities, no pinned principals in stored contracts, and no edge disclosure pays artifact bytes and nothing else, and its manifest says so. Second, L4 is what stops the trend from continuing — each of the last two releases added a guarantee *and* a refusal (S14 with R7; nothing with R8), and edition 12 adds neither. A language that kept spending after this point would be spending on behalf of users who had not agreed.

The thing these releases nearly broke is worth recording, because it is the kind of near-miss a decade-in-one-book is supposed to catch. Canonicalisation (edition 6) hashes a pin's checkpoint (K5), and a checkpoint is a *number that moves*. Had K5 been written as "hash the DID", every stored contract would have become a false compatible the moment a principal rotated — a corruption bug introduced by an identity feature, invisible in review, and it would have shipped if edition 6 and edition 7 had been designed independently. That is the compounding property doing work: the two releases were specified in the same part, and K5 exists because edition 7 was already known.


---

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


---

# Chapter 64. The twelfth edition: what it costs, what it refuses, what it opens

A leap of ten editions has to be paid for by somebody, and the somebody is the person who implements it, the person who migrates to it, and the person who reviews the next proposal against it. This chapter states the bill, walks the ladder, logs the invariants, and then says what a reader should *not* believe about any of it.

## 64.1 The cost budget for the decade

The numbers below are **budgets, not measurements**. There is no implementation of editions 4–12, so a timing figure would be a fabrication, and §64.6 says so again where it cannot be missed. What these numbers are is a commitment: each is a target the toolchain must meet for the release to count as shipped, expressed against the case study in Chapter 52 as the reference workload, with an error band wide enough to be honest.

| Release | Compile time | Package size | New diagnostics | Runtime | Operational |
| :--- | :--- | :--- | :--- | :--- | :--- |
| v4.0 orthogonality | 0% (table generated once) | 0% | 2 | none | none |
| v5.0 size index | +2–4% on boundary-heavy modules | +40 B per sized field | 3 | **saving** on hostile input (bounded allocation) | none |
| v6.0 canonicalisation | +1–2% (cached per type) | +4–9% metadata | 2 (3rd at v12.0) | none post-negotiation | none |
| v7.0 pinned principals | <1% | +9% on pinned tables | 3 | proof verify, cached by `(did, checkpoint)` | checkpoint proof retention |
| v8.0 delegation | <1% | +200–600 B per descriptor | 4 | one verify per descriptor at load | **key hierarchy, quorum, revocation endpoint** |
| v9.0 tier declassification | <1% | +40–80 B per policy | 3 | one audit write per disclosure | **audit sink at the edge** |
| v10.0 staleness | 0% | +30 B | 3 | bounded checks | support story for "refused: stale" |
| v11.0 package evidence | +1% (export-table walk) | +1–3% | 3 | none | CI gate now reports class |
| v12.0 reconciliation | 0% | 0% | 1 | none | the audit itself |
| **Total** | **+5–8%** | **+6–14%** | **25** | — | 3 new operational systems |

Two rows deserve comment because they are the decade's real price. **v8.0's operational column** is the largest single cost in the table: a key hierarchy, a quorum for root rotation and a revocation endpoint are three systems that did not exist in the edition-3 world, and a small product that uses no vendor capabilities pays none of it — which is why the release is opt-in at the product level (§62.4). **v5.0's runtime column** is the only *saving* in the table, and it is the strongest argument in the decade: bounding allocation before it happens is faster than discovering the bound by allocating.

The total, +5–8% compile time and +6–14% package size for four guarantees, seven refusals and twenty-five diagnostics, is the number to hold the design to. If an implementation lands at +30% compile time, the leap was mispriced and the honest response is to publish the discrepancy, not to widen the band.

## 64.2 The ladder, walked once from edition 2

L3 says one ladder. Here it is, in the order `bs migrate --to edition 12` applies it, with what each step decides and what it refuses to decide:

| Step | Mechanical work | Judgement it will not make |
| :--- | :--- | :--- |
| 3 | `contract_fingerprint`, `downgrade_floor`; boundary `validate`/`sanitize`; genesis key events; catalogues; cost budgets; `Collation.codepoint` | which floor; whether a value should be `Trusted`; message text and plural boundaries; intended sort order; whether a budget is a requirement |
| 4 | normalises two spellings; reports declarations whose discriminating token was on a continuation line | none — the step is total by construction |
| 5 | writes the product's `limits:` default into every boundary type; lists each site and its observed fixture maximum | the cap each payload legitimately needs |
| 6 | recomputes stored fingerprints; refuses stores whose fingerprints it cannot attribute (`C-503`) | whether a fingerprint change is a contract change or a canonicalisation correction |
| 7 | pins bare principals at the last provable checkpoint; flags retrospective pins | which pin a dispute actually needs |
| 8 | derives the descriptor root from the existing signing key; one-release expiry; lists descriptors with no derivable grant source | the grant source of a capability nobody wrote down |
| 9 | inserts `why:` labels for existing declassifications; leaves tier arguments absent (origin default) | whether a disclosure belongs at the edge |
| 10 | writes the zero staleness default with a comment; classifies each remote check | the bound, and the `on_stale` behaviour |
| 11 | rebuilds packages with the evidence ledger; renames artifact vocabulary in tool output | the evidence class of code the solver could not decide in time — that is `assumed`, and the author must see it |
| 12 | re-derives nothing; runs the reconciliation checks (`bs audit --to edition 12`) and prints the ledger | anything |

The tool is **total** in the sense L3 requires — every affected program compiles or produces a diagnostic naming a decision — with the one exception found during the v12.0 audit and recorded as such (§63.3, `C-503`): a store whose fingerprints come from a different canon version cannot be attributed, and migration refuses rather than guessing. Idempotence holds: a second run is a no-op on all ten steps, because the steps are expressed as "make true", not "insert".

## 64.3 The invariant log

Invariants 1–14 are untouched, in the strict sense L1 requires: no release excepts itself from one, and a program that satisfied an invariant at edition 2 satisfies it at edition 12. Five are *clarified*, which is a different act and is recorded as such:

| Invariant | Clarification | Release |
| :--- | :--- | :--- |
| 1 — Clarity | the leading-token law gives "one symbol, one meaning" a checkable form | v4.0 |
| 2 — One type system | the size index and canonical form are part of the *same* description the schema, validator and wire format derive from — no second description was introduced | v5.0, v6.0 |
| 5 — Safe boundaries | "checked" now includes the *cost* of the check (S11) and the *size* it operates on (S13 at the boundary) | v5.0 |
| 6 — Privacy by construction | disclosure names its locus; the lattice is the product of confidentiality and trust | v9.0 |
| 12 — Interoperable data contracts | identity is canonical and versioned, so "interoperable" is falsifiable rather than aspirational | v6.0 |

And **one invariant is added**, the only one in ten editions:

**Invariant 15 — Evidence over assertion.** Every claim a package makes is accompanied by its evidence class, at the granularity of the surface that makes it; no claim is upgraded except by re-verification; and no evidence class is inferred from the identity of the claimant.

Why this one and not the others? Because size, staleness and delegation are *mechanisms* — they are how the design achieves something it already claimed (bounded work, honest limits, explicit authority). The evidence ledger is a new *stance*: that a shipped thing must state what is known about it in a form a consumer can check. That is not derivable from invariants 1–14, and it is the stance the package rename exists to make unavoidable. Three further candidates were considered and refused as invariant material — canonicalisation (a mechanism for invariant 12), staleness (a mechanism for invariant 11, honest guarantees), and the moratorium (a document policy, not a language stance) — and refusing them is part of the log, because an invariant list that grows by four in a decade is a list that has stopped meaning anything.

## 64.4 The checklist, applied to the ten

Appendix M's review checklist was written for one proposal at a time. Applied to a decade, it is a useful instrument for finding which releases would have been rejected had they arrived alone:

| Release | The field that would have failed review | Why it passed here |
| :--- | :--- | :--- |
| v4.0 | *cost note* — "we lose a kind of shorthand" | the loss is stated as the point (L4's narrowing) |
| v5.0 | *compatibility class* — it changes what a decoder accepts | the manifest default makes it total, and `R5` names the alternative |
| v6.0 | *residual* — false incompatibles remain | S13 claims identity, not convenience; `R6` refuses the workaround |
| v7.0 | *cost note* — +9% on a table | the property bought (pins that survive rotation) is not obtainable otherwise |
| v8.0 | *operational cost* — three new systems | opt-in per product; the alternative is unsigned authority (`R7`) |
| v9.0 | *residual* — side channels unchanged | stated where the claim is made, not in a footnote (invariant 11) |
| v10.0 | *cost note* — a support burden | `on_stale` exists so the burden has a designed answer; Q23 names what is undecided |
| v11.0 | *scope* — a rename across the whole book | done once, at the release that gives the word meaning |
| v12.0 | *decision* — "nothing" is not a proposal | it is the audit L5 requires, and its output changed the ledger |
| the leap | *mechanism* — ten changes at once invite "implement the easy ones" | L3's single ladder and the appendix's register make partial implementation visible |

The last row is the honest one. The risk of a decade leap is not that the design is wrong; it is that implementers ship the pleasant releases (v4.0, v9.0) and skip the expensive ones (v8.0, v10.0, v11.0), producing a language that *claims* v12.0 while enforcing v6.0. That is why Appendix N.5 exists: a conformance profile per release, so that "we support edition 12" is a checkable statement rather than a slide.

## 64.5 The open questions, with routes

Six items, each with what would close it. This is the maintained list Chapter 53 §53.3 demanded, at its v12.0 state.

| # | Question | Why it is stuck | What would close it |
| :--- | :--- | :--- | :--- |
| Q19 | Is a semantic canonicalisation decidable, or is the false-incompatible rate acceptable? | requires deciding equivalence of refinement predicates, which is the solver's own undecidable core | a measured false-incompatible rate over a corpus of real contract evolutions, plus a decision that the rate is tolerable or that P11's fragment must shrink further |
| Q20 | Who retains checkpoint proofs, for how long, and who is liable when an offline replica's proof is below a floor? | it is an allocation of obligation between operators, not a language rule | a stated retention contract in the manifest, plus one deployment that has survived a log truncation |
| Q21 | What happens to a partially consumed stream when the declared size and the observed size disagree mid-frame? | atomicity of a failed bounded decode has no obvious answer | a normative rule for truncation-versus-refusal per stream type, tested against a hostile corpus |
| Q22 | How fast must a revocation reach an offline client, and does S14 survive a partition? | the honest answer is a policy (§63.1) and the question is the *latency* claim | an expiry-bounded worst case: `revocation` bound + max offline duration, stated per product and checked at activation |
| Q23 | For an expired pin on a read, is refusal or degradation correct, and who decides? | product author, operator and data subject have different answers | a governance rule (who may set `on_stale`) with a review trail, which is a document question the language can host but not answer |
| Q24 | (a) Can a composition be re-verified rather than joined? (b) What evidence reopens the surface after R11? | (a) needs an incremental verification story; (b) needs a conformance suite that does not yet exist | **both closed in Part XIII**: (a) boundary re-verification with a canonical cache key (§67.3); (b) the exit condition is *defined* (I1–I4, §69.1) and **still unmet**, which is why R11 held for ten further editions |

## 64.6 What to distrust in this part

Four things, stated plainly, because a book that spends fifty chapters demanding this discipline of others cannot exempt itself.

1. **There is no implementation.** Editions 4–12 are specification. Every mechanism in this part is a requirement on a compiler that does not exist, and a reader evaluating the design should weight "this is checkable" as "this could be checked", not "this has been".
2. **The cost table is a budget.** §64.1's percentages are targets with a stated error band, and the only honest use of them is as a promise to publish the discrepancy when a real implementation lands.
3. **The matrix is an argument.** Appendix N.2's sixty cells are derived from the ledger, not measured from artifacts. Some cells will move when an implementation discovers that a claim it makes locally cannot be checked at the locus where it is needed — that is what happened to S15 during the v12.0 audit, and it will happen again.
4. **The moratorium is unenforceable except by discipline.** R11 is a promise in a document. Nothing prevents the next edition from adding surface; what prevents it is the exit condition in §63.3, which requires evidence that does not exist yet. A reader who wants a stronger guarantee than that is asking for something no language document can give.

## 64.7 Closing

The instruction that produced this part was to advance the language by ten editions rather than one. The result is nine releases, nine constructs, ten annotations, four guarantees, seven refusals, one invariant, twenty-five diagnostics, a renamed shipped unit, three new operational systems, and a final edition that adds nothing.

Measured against what a decade of ordinary language work produces — forty features and the same ten guarantees, three of them quietly false — this is a strange decade: it made the language *harder to adopt* in three specific ways (sizes must be declared, freshness must be declared, evidence is stated per surface) and refused to make it easier in any. That is the trade the design has been making since Chapter 3, at a larger scale and with a longer bill.

The claim this part does make is narrow and checkable: at v12.0 there are sixteen things an implementation can be held to that could not be held to at v2.0, eleven things it is forbidden to do that were previously merely unwise, and twenty-four questions in public with routes attached to six of them. A language is not improved by the number of its versions. It is improved when the number of ways it can be caught being wrong grows faster than the number of ways it can be used — and this decade, whatever else is wrong with it, has that ratio on the record.


---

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


---

# Part XIII — Editions thirteen through twenty-two: the second decade, under the gate

*In document version 22.0 this part is specification.*

The instruction behind Part XII was to jump ten editions. This part continues for another ten — and it cannot be written the same way, because the language it inherits contains a refusal that forbids exactly that.

**R11 — the moratorium — says: within this book, the surface does not grow further.** No construct, annotation, guarantee or diagnostic family after edition 12. It carries an exit condition (Chapter 63 §63.3, Q24(b)): the surface may be reopened by evidence that (i) a v12.0 conformance suite exists and passes for two independent implementations, (ii) Q19, Q21, Q23 and Q24 are closed or refused with reasons, and (iii) an addition names the guarantee it strengthens and the refusal it retires.

Condition (i) cannot hold. There is no implementation of BetterScript at all, let alone two independent ones, and this book says so in three places. So a second decade of *features* would be a document breaking its own promise, and the honest options are two: stop, or find the work that a moratorium leaves open.

This part takes the second option, and the result is a decade that looks nothing like the first. **Editions 13–22 add no construct, no annotation, no guarantee and no diagnostic family. They add obligations, tests, refusals and qualifications** — the apparatus that would let anyone, eventually, decide whether v12.0 is true. That is not a technicality about wording: §60.4 already argued that what compounds is checkability, and this is the decade in which the argument is spent rather than repeated.

| What the decade changed | v12.0 | v22.0 |
| :--- | :--- | :--- |
| constructs, annotations, guarantees, diagnostic families | 9 / 10 / 16 / 0 new | **9 / 10 / 16 / 0 new** |
| guarantees *qualified* | 0 | **2** (S13 with a declared budget, S16 with a re-verification path) |
| refusals on record | 11 | **17** (R12–R17) |
| open questions | 24 (6 open) | **27** (6 closed, 3 opened) |
| normative test classes | 0 | **10** (T1–T10) |
| diagnostics | 25 in the first decade | **+16, no new family** |
| policy keys | 4 | **11** |

**Where the normative text lives.**

| What | Where |
| :--- | :--- |
| the gate, clause by clause | §65.2; Appendix O.1 |
| the release register for editions 13–22 | Appendix O.2 |
| the ten test classes and their pass criteria | Appendix O.3 |
| the negative corpus (18 defect classes → tests) | Appendix O.4, §68.4 |
| the differential oracle, specified | §69.1 |
| the decade's ledger | §69.5 |
| the delta from edition 12 | Appendix G.6 |
| policy keys added | Appendix C.3 |
| diagnostics added | Appendix F.8 |

---

# Chapter 65. The gate: what a moratorium actually permits

## 65.1 Reading R11 precisely, without looking for a way around it

A moratorium written loosely is a moratorium that gets circumvented by the first person who reads it with a lawyer's eye. So the first act of this decade is to read R11 exactly, say what it forbids in operational terms, and accept the constraints that follow even where they are inconvenient.

R11 forbids, after edition 12: **constructs** (new syntax a programmer writes), **annotations** (new attributes), **guarantees** (new numbered claims S17+), and **diagnostic families** (new letter classes). It does not forbid, and could not coherently forbid:

- **diagnostic codes** inside existing families, because a code reports a check that already exists, and refusing to name a check does not make it weaker;
- **policy keys** — declarations of a *deployment's* stance, not of a program's meaning — because D15 already separates the two: "formatter, lints, strictness and resolution are not configurable; *policy* (security profiles, unit registries, feature flags) is." A product declaring how much canonicalisation drift it will tolerate changes what its *build* claims, not what its *source* means;
- **refusals**, which remove possibility;
- **qualifications** of existing guarantees, which make the ledger smaller and truer;
- **test obligations**, which are the thing the whole book has been asking for since §53.5 ("a conformance suite as the spec").

The gate is the mechanism that keeps those five permissions from becoming a back door. It is not a promise of good behaviour; it is a **record** that makes bad behaviour visible.

## 65.2 The gate, clause by clause

Every release in this part carries a **gate record** in the manifest: a five-field block that states what the release did, which permission it used, what it retired, what it closed, and what test obligation it created. A release without a complete record fails the build (`P-119`).

| Clause | Rule | What it prevents |
| :--- | :--- | :--- |
| **G1a** | No construct, annotation, guarantee number or diagnostic family. | the obvious circumvention: a feature that does not call itself one |
| **G1b** | Policy keys are permitted, and must be marked `policy:` in the register, with the product-level effect stated. A key that can change a program's meaning is a construct and is refused. | "configuration" used as a synonym for semantics — the way type checkers acquire `--unsafe` |
| **G1c** | Every release must retire a refusal, close an open question, or qualify a guarantee. A release that does none of the three is not a release. | accumulation dressed as maintenance; this is L4's mirror image |
| **G1d** | Every release must publish the test obligation it creates: which of T1–T10 gains a case, and what a failing case looks like. | a change whose correctness cannot be tested — the failure mode §53.5 names as the reason prose drifts |
| **G1e** | A release may narrow or qualify a guarantee. It may not add one, and it may not leave a guarantee marked `proven` when the release's own evidence reduces it. | the ledger growing by keeping old claims and adding new ones |

G1b is the clause that does the work, and the decade tests it twice: `incompat_budget` (v14.0) is permitted because it declares how much *fingerprint* drift a release will accept, and `on_stale` gains a restriction (v18.0) rather than an option, because an option there would let an operator change what a *program* does with a stale credential. One policy key in, one policy option out — which is the shape L4 asked for, arrived at without adding anything.

## 65.3 What the second decade is for

The first decade turned assumptions into checks. It left, by its own accounting, six questions with routes and no answers, and — more importantly — no way to tell whether any of its sixteen guarantees were true. A guarantee with no test is a claim with no adversary, and §53.1 said as much: each guarantee "is *checkable* by a conformance suite", and the suite did not exist.

So the second decade has one purpose: **make the ledger decidable**. Its releases are therefore not features but closures, refusals, test classes and one oracle. At the end of it, a reader should be able to ask "is S13 true?" and get, instead of a paragraph, a test class, a pass criterion, a corpus, and a named thing that would count as a failure.

That is a strange thing to call an upgrade. It is the only upgrade the document's own rules leave available, and — this is the part worth noticing — it is also the upgrade a language at this stage needs more than any feature. A design with forty constructs and no conformance suite is a design nobody can implement twice; a design with nine and ten test classes is one that a second implementer can be held to.

## 65.4 The decade at a glance

| Release | Theme | Permission used | What it closes |
| :--- | :--- | :--- | :--- |
| **v13.0** | The gate | policy | nothing; it makes the rest auditable |
| **v14.0** | Semantic canonicalisation refused | refusal | Q19 |
| **v15.0** | Proof retention is the writer's obligation | refusal + policy | Q20 |
| **v16.0** | A bounded decode is atomic | refusal | Q21 |
| **v17.0** | Revocation has a worst case, and it is computed | policy + code | Q22 |
| **v18.0** | An expired identity may refuse; it may not be ignored | refusal | Q23 |
| **v19.0** | Composition can be re-verified, not only joined | policy + code | Q24(a) |
| **v20.0** | The conformance suite becomes normative | test obligation | — (creates T1–T10) |
| **v21.0** | The oracle is specified, and its authority is limited | test obligation | — (defines the exit condition's terms) |
| **v22.0** | The gate is exercised | refusal | the decade's own best proposal |

Six questions closed, one exit condition *defined but not met*, ten test classes, six refusals, two qualifications, no surface. Appendix O.2 is the register with every gate record in full.


---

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


---

# Chapter 67. Editions seventeen to nineteen: freshness, identity, and the boundary that can be re-verified

The middle of the second decade closes the three questions that came out of the *mechanisms* of editions 7–11 rather than out of their syntax. All three had the same shape: a guarantee that held in the happy case and had a hole where the network was. The releases below do not fill the holes. They make the holes the size the guarantee says they are, and in two cases they shrink what the language permits until the claim becomes true.

## 67.1 Edition 17 — Q22: revocation has a worst case, and it is arithmetic

**The question.** S14 says a capability in use traces to a signed root within depth and freshness. In a partition, a revocation cannot reach the client. So either S14 is false during partitions, or "freshness" means something checkable. Q22 asked how fast revocation must arrive, and whether the claim survives being offline.

**Why the obvious answer — a latency requirement — is not a guarantee.** "Revocations propagate within four hours" is a claim about a network, a queue and an on-call rota. It is not something an artifact can be checked against, so it is not a claim a language should make: it would join the long list of security claims that are true on the day they are written.

**Decision.** The claim is arithmetic, and it is the **expiry**, not the propagation, that bounds it.

> **The worst case is `window = revocation_bound + offline_max`, and no descriptor may be accepted whose `expires` is later than `now + window`.**

A revoked descriptor that no one can reach becomes unusable by its own expiry, because the expiry was required to be inside the window. Revocation therefore stays a *performance* mechanism — it stops use early — while **expiry is the guarantee**, and expiry is a number in a signed artifact that an activation verifier can check.

```text
offline_max: 72h          # policy key: the longest a client may run unreached
staleness:
    revocation: 4h
# ⇒ window = 76h; every descriptor's expires must be ≤ now + 76h (X-815)
```

**Normative text.** Appendix C.3 adds `offline_max`. Four rules:

1. **The window is computed at activation**, per descriptor, from the two declared bounds. A descriptor whose remaining validity exceeds the window is refused (`X-815`) — not warned about, refused, because accepting it is accepting an unbounded exposure.
2. **The window is checked with evidence.** Activation must be able to read the descriptor's `expires` and the product's bounds from signed material; if it cannot, a strict product refuses activation (`X-816`) rather than assuming either bound.
3. **Reissue cadence follows the window.** A vendor that wants a long `offline_max` must reissue descriptors more often; the cadence is the cost of the window, and it is stated in Appendix O.2's gate record rather than discovered in an incident.
4. **R15 — no inferred freshness.** Polling, observed traffic, cache hits and successful calls are not evidence that a revocation list was read. There is one source of freshness for revocation: a signed list, at a point in time, inside its bound.

**Mechanism.** The activation verifier, the two policy keys, and the descriptor's existing `expires` from edition 8. No new syntax; no new annotation.

**Cost note.** Operational, and it is large: `window` sets a reissue burden on every vendor with a capability, and `offline_max` sets how long a client may be left unpatched. The two knobs trade against each other, and the toolchain reports the product's *implied* reissue interval so the trade is visible (`K-506`, a warning when the implied interval is shorter than the observed one).

**Residual.** Expiry bounds exposure; it does not bound *harm*. A capability revoked for cause at hour 0 remains usable until `expires`, and if the window is 76 hours, that is 76 hours of a capability known to be wrong. The honest framing is that S14 during a partition is a claim about a budget, not about a moment — and a product that needs a smaller budget must pay for a shorter `offline_max`, which is a product decision the language can price but not make.

## 67.2 Edition 18 — Q23: an expired identity may refuse; it may not be ignored

**The question.** Edition 10 made staleness a policy per evidence class and allowed three behaviours — `refuse`, `read_only`, `degrade(feature)` — for every class. Q23 asked the governance question: for an **expired pin on a read**, which is correct, and who decides?

**What the previous release's option permitted, and why that is the bug.** With `degrade` available for `identity`, a product could respond to "this grant was signed by a key we last verified four days ago" by showing the data anyway and disabling an unrelated feature. That is not a degradation policy; it is a way to keep serving data under an evidence class whose bound was crossed, which is exactly what S15 forbids. The option was not a mistake of implementation; it was a mistake of the *shape* of the policy.

**Decision.** The identity class loses `degrade`. It keeps `refuse` and `read_only`, and a refusal that withholds data from its own subject carries a **notice obligation**.

```text
on_stale:
    identity:   read_only     # refuse | read_only only — degrade is a compile error
    revocation: refuse
    contract:   refuse
```

**Normative text.** Three rules and one refusal:

1. **`degrade` is unavailable for `identity`** (`T-641`, a compile error naming the removed option). This is a *restriction* released under G1b: it removes a policy possibility rather than adding one, and it is recorded as a refusal (**R16**) rather than as a feature.
2. **A withheld value is explained.** Whenever `read_only` or `refuse` withholds data from the data subject, the surface must present the attributed sentence — class, value, age, bound, and the obliged party from edition 15 — and a support path (`T-642` if no notice surface is declared). The reason a governance rule lives in the type system's vocabulary is that a refusal a user cannot understand is indistinguishable from a broken product.
3. **Who decides is the author, and the subject is owed the reason.** The policy is the author's; the notice is the subject's. Those are different rights and the design separates them instead of pretending a single toggle settles both.

**Mechanism.** The policy check, the notice-surface declaration, and the attribution string that edition 15 already produces. Diagnostics: `T-641`, `T-642`.

**Cost note.** Support load, and it is the honest cost of a refusal: every `Stale` identity event is a conversation with a user. The mitigation is not a smaller bound — it is the attribution sentence, which turns "your data is missing" into "this record's signer could not be verified since Tuesday; here is what to do".

**Residual, and the reason this is a refusal rather than a fix.** A notice can be dismissed, and a dismissed refusal is a refusal that has trained its user to ignore it. The design gives no dismiss affordance for a security-class notice and cannot prevent a product from wrapping one around it; Q23 is closed as a *governance rule*, and the enforcement of taste is outside the language.

## 67.3 Edition 19 — Q24(a): a composition can be re-verified at its boundary

**The question.** S16 says a composition's evidence class is the join of its members': one `assumed` initialiser poisons everything downstream of it. Q24(a) asked whether a composition can ever be **re-verified** rather than merely joined, since joining is pessimistic enough that teams respond by relabelling.

**Decision.** Re-verification is available **at the join boundary and nowhere else**. The boundary between two packages — the exported surface through which they meet, expressed as canonical forms — can be re-proved as a unit: the caller's obligations are discharged against the callee's guarantees, without re-verifying either interior.

```text
reverify: boundary        # policy key: none (default) | boundary
```

**Normative text.** Three rules:

1. **The cache key is canonical.** A re-verification result is keyed by `canonical(callee surface) × canonical(caller expectations) × evidence class of each side`, so it is valid exactly while S13's identity holds — the first release in the book that *depends* on S13 rather than merely using it.
2. **A miss is not an upgrade.** When the cache misses, the composition is joined conservatively as before (weakest member) and the miss is reported (`X-842`). Re-verification never happens implicitly at build time; it is an explicit step whose result is cached and signed.
3. **A non-canonical key is refused** (`X-843`): keying a re-verification on source text or on a pre-canonicalisation description would make the cache unsound in exactly the way R12 refuses to fix.

**Mechanism.** The re-verification step, the content-addressed cache (shared across CI, since it is keyed by canonical form), and the activation check. S16 is **qualified**: *compositions join downward, except across a re-verified boundary, where the boundary's own class applies and the interior classes are unchanged.*

**Cost note.** Verification work proportional to the boundary, not to either package: for the case study's service/client split, the measured shape is a few dozen obligations rather than the whole program. Cache storage is small and deduplicable. The cost that matters is comprehension: a reader inspecting a class must know whether it was joined or re-verified, so the manifest states which, per boundary.

**Residual.** The interior is untouched: re-verifying the boundary does not improve any claim about the callee's internals, and a product that needs the interior re-verified is asking for source access, which S16's model deliberately does not provide. That limit is written into the qualification rather than left for a reader to infer.

## 67.4 What these three cost, and the shape of the decade so far

| Release | Adds | Removes | Guarantee moved | Diagnostics |
| :--- | :--- | :--- | :--- | :--- |
| v17.0 | 1 policy key (`offline_max`) | any unbounded descriptor validity | S14 gains a computable worst case | `X-815`, `X-816`, `K-506` |
| v18.0 | 1 notice obligation | `on_stale.identity: degrade` (R16) | S15 becomes true where it was previously optional | `T-641`, `T-642` |
| v19.0 | 1 policy key (`reverify`) | implicit upgrade-by-cache | S16 **qualified** at re-verified boundaries | `X-842`, `X-843` |

Six releases in, the decade has added three policy keys, removed one policy option, closed four questions, added two qualifications, and grown the surface by exactly nothing. The next release is the one the whole part exists for, and it does not add anything either: it makes the guarantees *testable*, which is a different kind of change entirely.


---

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


---

# Chapter 69. Editions twenty-one and twenty-two: the second opinion, and the gate exercised

Two releases remain, and they are the only two in the book that are about *how anyone would ever know whether any of this is true*. The first specifies the second opinion the suite demands. The second applies the gate to the decade's own best idea and refuses it.

## 69.1 Edition 21 — the oracle, specified, with its authority limited

T10 compares a reference interpreter with an optimizing compiler. That raises a question the previous edition left implicit: **which of the two is right?** If the interpreter is the oracle, then the interpreter defines the language, which is how a specification quietly becomes an implementation's changelog.

**Decision.** The reference interpreter is specified as an **oracle of observable outcomes only**, and it is subordinate to the specification in a way that is written down:

```text
oracle decides:      values produced, refusals raised, error codes, offsets,
                     convergence outcomes, evidence classes
oracle does not:     performance, diagnostic wording, artifact bytes,
                     canonical-form rendering (that is K1–K6's job)
specification wins:  whenever the oracle and the appendices disagree
```

**The clean-room clause.** For R11's exit condition, "two independent implementations" is now defined rather than gestured at. An implementation counts as independent when it satisfies four conditions:

| # | Condition | Why it is in the definition |
| :--- | :--- | :--- |
| I1 | shares no code with the oracle or with another implementation | otherwise a shared bug passes both |
| I2 | written from the appendices A–O, not from this book's prose | the appendices are the normative text; the prose is the argument |
| I3 | agrees with the oracle on every T1–T10 outcome | agreement is the test, not the goal |
| I4 | on disagreement, the **specification** is amended — never the two implementations to match each other | the bug is in the document until the document says otherwise |

I2 is the condition that makes the whole exercise worth anything: an implementation written from the book's prose is an implementation of the book, not of the specification, and the two have already been shown to differ (Chapter 61's canonical rules exist because the prose had six implicit degrees of freedom). I4 is the condition that keeps the regress from becoming a negotiation.

**What this release does not do.** It does not produce an implementation. It defines what would count as one, which is the most a document can do — and, as §69.6 notes, it is also why the moratorium's exit condition remains **unmet**: the condition is now checkable, and it still fails.

## 69.2 Edition 22 — the gate exercised on the decade's own proposal

A gate that has never been tested is a gate whose clauses are aspirations. So the last release does the thing a mature process does: it submits its own best idea and publishes the verdict.

**The proposal (P13, tabled).** Add a `witness` annotation and clause so a function can *demand evidence at the call site*:

```bs
# NOT ADOPTED — tabled under G1a
@witness(proof: Refinement)
fn settle(amount: Quantity(USD)) -> Result<Settlement, LedgerError>:
```

The argument for it was strong, and it came from the decade's own work: the conformance suite's central rule is that a failing test must produce a witness, and it is a short step from "tests produce witnesses" to "programs demand them". A `@witness` clause would let a caller state *why* it believes a refinement holds, and the compiler could check the stated reason instead of re-deriving it.

**The verdict: refused (R17).** For three reasons, in the order the gate asks for them.

1. **It is an annotation and a construct**, so G1a refuses it outright — and no reading of G1b rescues it, because a `@witness` clause changes what a *program* means (it changes which programs compile) rather than what a *deployment* declares.
2. **It would add a guarantee** (an S17: "evidence is stated at every call site that requires it"), and G1e forbids adding one. The claim it would make is real; the ledger does not get to grow to accommodate a good idea.
3. **The need it addresses is already met, one layer lower.** The reason witnesses matter is that failures must be diagnosable. That is a property of the *test suite* (T1–T10's witness requirement, §68.1) and of the *diagnostic* (every code in Appendix F names a code, a span and a value). Moving the witness into the language would duplicate a property the toolchain already has, which is the D2 failure — "every duplicated description drifts" — arriving in a new place.

R17 is the decade's most useful output, because it is the release where the process was tested by its own best idea and held. A moratorium that survives only weak proposals has not been tested at all.

## 69.3 What the second decade actually changed

| Category | v12.0 | v22.0 | Movement |
| :--- | :--- | :--- | :--- |
| constructs | 9 added across a decade | 9 | **none** |
| annotations | 10 | 10 | **none** |
| guarantees | 16 | 16 | **none — two qualified** |
| diagnostic families | 0 new | 0 new | none |
| diagnostic codes | 25 | 41 | +16, all inside P/T/C/X/K |
| refusals | 11 (R1–R11) | 17 (R1–R17) | **+6** |
| policy keys | 4 | 11 | +7, each marked `policy:` |
| open questions | 24 (6 open) | 27 (3 open) | 6 closed, 3 opened |
| normative test classes | 0 | 10 | **+10** |
| conformance profiles | none | `v12`, `v20`, `v20-partial` | +3 |

The rows that matter are the first three and the last one. A decade in which the surface does not move and the tests go from zero to ten is a decade in which the ratio §60.4 called the whole argument — checkability growing faster than surface — went from about 1.8:1 to *infinite*:1 in the only direction that is honest, because the surface grew by zero.

## 69.4 The refusals of the second decade

| # | Refused | Why | Release |
| :--- | :--- | :--- | :--- |
| R12 | semantic canonicalisation (equivalence-up-to-behaviour) | a fingerprint that depends on a solver's timeout is not an identity | v14.0 |
| R13 | retention of checkpoint proofs by a verifier | a verifier cannot be made responsible for proofs it did not write | v15.0 |
| R14 | any lenient or partial decode | a partially-materialised value of a refined type was never validated (S2) | v16.0 |
| R15 | freshness inferred from observed traffic | polling is not evidence that a revocation list was read | v17.0 |
| R16 | `degrade` for the identity staleness class | the option permitted serving data past its evidence bound (S15) | v18.0 |
| R17 | a `@witness` annotation and clause (P13) | it is an annotation, it adds a guarantee, and the property already exists in the suite | v22.0 |

R16 is the only one that *removes* something users had, and it is the one worth defending: an option that lets an operator keep serving data whose signer has not been verifiable since Tuesday is not flexibility, it is the means by which S15 was quietly false for anyone who chose it.

## 69.5 The ledger, with a column that decides it

The final state of S1–S16 at v22.0. **Status** is `unchanged`, `qualified` (the claim holds within a stated restriction), or `narrowed`. **Decided by** is the test class that would fail if the claim were false — the column that turns the ledger from a list of promises into a list of testable ones.

| # | Guarantee | Status at v22.0 | Decided by |
| :--- | :--- | :--- | :--- |
| S1 | type soundness | unchanged | T2 (with T10) |
| S2 | boundary soundness | unchanged, now including atomic decode (R14) | T2 |
| S3 | ownership soundness | unchanged | T3 |
| S4 | effect soundness | unchanged | T4 |
| S5′ | information-flow soundness (confidentiality + integrity) | unchanged | T5 |
| S6′ | protocol safety within the declared fragment | unchanged | T7 |
| S7′ | placement soundness | unchanged | T9 |
| S8′′ | package integrity (sequence, floor, fingerprint, ledger) | unchanged | T9 |
| S9′ | reactive consistency across tiers | unchanged | T6 |
| S10 | merge convergence | unchanged | T7 |
| S11 | cost soundness | unchanged | T2 |
| S12 | verification attribution | unchanged | T9 |
| S13 | canonical identity | **qualified**: holds absolutely; the false-incompatible *rate* is budgeted, and the budget is inapplicable below twenty contract pairs | T7 |
| S14 | delegation reach | unchanged, and now has a computable worst case (`revocation bound + offline_max`) | T4 |
| S15 | staleness bound | unchanged, and now stronger: the identity class cannot degrade (R16) | T9 |
| S16 | evidence completeness | **qualified**: compositions join downward except across a re-verified boundary, where the boundary's own class applies | T9 |

Sixteen claims, two qualifications, two strengthenings, zero additions. The qualifications are the price of the second decade being honest rather than productive: S13 always had a false-incompatible rate and the ledger simply did not say so; S16 always joined conservatively and the ledger presented the join as the only possibility.

## 69.6 What is open, and what closing bought

| # | Question | Status |
| :--- | :--- | :--- |
| Q19 | semantic canonicalisation, or a tolerable rate? | **closed** — refused (R12), rate budgeted and measured |
| Q20 | who retains checkpoint proofs, and who is liable? | **closed** — the writer, recorded in the package; liability stated, not enforced |
| Q21 | a partially consumed stream | **closed** — the decode is atomic; prefixes are tested |
| Q22 | revocation reach in a partition | **closed** — bounded by expiry, computed at activation |
| Q23 | expired pin: refuse or degrade, and who decides? | **closed** — refuse/`read_only` only; the author decides, the subject is owed the reason |
| Q24 | (a) re-verification of compositions; (b) the moratorium's exit | **closed** — (a) boundary re-verification with a canonical cache key; (b) exit condition defined (I1–I4) and **still unmet** |
| Q25 | who maintains the contract-evolution corpus that v14.0's budget depends on? | **open** — a shared corpus is a supply-chain dependency, and the book has no opinion yet on whether one may be required |
| Q26 | what makes two implementations independent, and who certifies it? | **open** — I2's clean-room clause is unenforceable by inspection; certification is an institution problem |
| Q27 | the oracle's regress: who may amend the specification when oracle and implementation disagree? | **open** — I4 says the document is at fault; it does not say who is entitled to change the document |

Six closed, three opened, and the exchange rate is stated rather than hidden: the second decade closed six questions and produced three, because every honest closure here was the discovery that the question had a governance half.

## 69.7 Why this is the last *surface* edition in this book

Edition 12 declared a moratorium. Editions 13–22 obeyed it, and the only thing that kept the decade from being empty was the discovery that a language document has a second job: not adding, but making its claims decidable. That job is now done as far as a document can do it — six questions closed, ten test classes with witnesses, an oracle specified, an exit condition defined that does not hold, and one proposal refused on the way.

*Part XIV adds editions twenty-three to thirty-two and does not contradict this section: none of them adds a production, a type, a statement, an annotation or a diagnostic. What they add is the machinery by which the report below could be computed by someone other than its author — and at the end of that decade the count this section is about is still zero.*

The work that remains is not more editions. It is a conformance report: two implementations, the corpus, the runs, the witnesses, published. That is a different document with a different author, and the most useful thing this book can do at its end is to have made itself the specification that report would be written against — which is what Appendices A–O now are.

A reader who wants to know whether BetterScript is good should not read further. They should read N.5 and O.3, and then go looking for the report. If it does not exist in ten years, the answer to "is it good?" is the same as for every other language nobody implemented: the question was never about the design.


---

# Appendix O. The gate, the test classes, and the v22.0 profile

The machine-readable half of Part XIII: the gate clauses as an entry requirement, the ten release records, the ten test classes with their criteria, the witness formats, and the profile an implementation must satisfy to describe itself as v22.0.

## O.1 Gate clauses

Every release after edition 12 is admissible only with a complete gate record. Five clauses; a record missing any field fails the build (`P-119`).

| Clause | Field in the record | Admissible value |
| :--- | :--- | :--- |
| G1a | `adds_surface` | must be `none` — no construct, annotation, guarantee number or diagnostic family |
| G1b | `policy_keys` | keys, each marked `policy:` and accompanied by the product-level effect; a key that can change a program's meaning is a construct and is refused |
| G1c | `retires` / `closes` / `qualifies` | at least one non-empty |
| G1d | `test_obligation` | a class from T1–T10, the case added, and what a failing case looks like |
| G1e | `ledger_effect` | `none`, `qualify(S#)`, or `narrow(S#)`; `add(S#)` is inadmissible |

## O.2 Release records, editions 13–22

| Release | Retires | Closes | Qualifies | Policy keys | Test obligation | Diagnostics |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **v13.0** | — | — (procedure) | — | `gate:` record itself | T9: a package without a gate record is refused | `P-119` |
| **v14.0** | R12 (semantic canonicalisation) | Q19 | S13 | `incompat_budget:`, `contract_corpus:` | T7: rate measured over the corpus; a pair outside budget fails | `C-504`, `C-506` |
| **v15.0** | R13 (verifier retention) | Q20 | — | `retain:` | T9: a pin written without a retention commitment is refused | `X-823`, `X-824` |
| **v16.0** | R14 (lenient decode) | Q21 | — | — | T2: the prefix corpus; every prefix refused with a correct offset | `C-505` |
| **v17.0** | R15 (inferred freshness) | Q22 | — | `offline_max:` | T4: activation refuses a descriptor outside the window | `X-815`, `X-816`, `K-506` |
| **v18.0** | R16 (`degrade` for identity) | Q23 | — | — (a key removed) | T9: a `Stale` identity refusal without a notice surface fails | `T-641`, `T-642` |
| **v19.0** | implicit cache upgrade | Q24(a) | S16 | `reverify:` | T9: a cache hit keyed on a non-canonical surface is refused | `X-842`, `X-843` |
| **v20.0** | — | — | — | — | creates T1–T10, the negative corpus and the profiles | `P-120` |
| **v21.0** | — | Q24(b) — defined, unmet | — | — | T10: the oracle's outcomes and the clean-room clause I1–I4 | `X-850`, `X-851` |
| **v22.0** | R17 (`@witness`) | — | — | — | attaches the P13 record to the refusal register | — |

Seven policy keys appear across the decade (`gate`, `incompat_budget`, `contract_corpus`, `retain`, `offline_max`, `reverify`, and the removed `on_stale.identity: degrade`), taking the register from four to eleven — and ten of those eleven are declared *policy* under G1b, which is the distinction the whole gate rests on.

## O.3 The ten test classes

| Class | Suite name | Run by | Blocks |
| :--- | :--- | :--- | :--- |
| T1 | `lex` | parser + grammar table | any build whose leading-token table is not injective |
| T2 | `types` | checker, validators, decoder generator | any program accepted that the negative corpus rejects |
| T3 | `own` | borrow checker + exit-path analysis | any leak, alias or double-consume |
| T4 | `effects` | row inference + capability verifier | any capability not traced to a signed root |
| T5 | `flow` | information-flow checker | any sink above its label without a record |
| T6 | `react` | runtime commit discipline | any torn read, any missed recomputation |
| T7 | `dist` | CRDT + negotiation + canonical form | any divergence, any cross-version comparison, any canonical disagreement |
| T8 | `view` | accessibility + reconciliation + style order | any rule violation in the negative corpus |
| T9 | `product` | manifest, activation, staleness, evidence ledger | any unattributed refusal, any unledgered package |
| T10 | `meta` | interpreter vs compiler, step by step | any semantic disagreement on the corpus |

## O.4 Witness formats

A failure is useful only if it names its cause. Each class's witness is fixed, so a report can be read by someone who was not there.

| Class | Witness record |
| :--- | :--- |
| T1 | `span, expected_production, observed_pair` |
| T2 | `input_or_span, expected_code, observed, offset` |
| T3 | `path_trace, violated_binding` |
| T4 | `effect_row, transitive_witness, untraced_descriptor` |
| T5 | `sink_path, label_pair, missing_record_tier` |
| T6 | `pre_value, post_value, observer_invocation` |
| T7 | `delivery_order_or_two_canonical_forms, divergence_point` |
| T8 | `element_path, rule` |
| T9 | `manifest_or_ledger_excerpt, unattributed_refusal_text` |
| T10 | `program, interpreter_output, compiler_output, first_divergent_step` |

## O.5 The v22.0 conformance profile

N.5's eleven points still apply, and the decade adds three. An implementation describes itself as v22.0 only if all fourteen hold, and it must publish which classes it passes:

1–11. as N.5 (grammar injectivity; finite boundary types; canonical agreement and cross-version refusal; pinned principals; descriptor chains; tier declassification records; zero-default staleness; evidence ledger and join; the reconciliation audit; a total migration tool with the `C-503` exception; no surface beyond the register).
12. It publishes a conformance profile naming the T1–T10 classes it passes, and the guarantees each covers.
13. Every claim it makes is covered by a passing class, or is listed as uncovered (`P-120`).
14. For any profile claiming S1–S4, it passes T10 as well, with the oracle's specified authority (§69.1) — an implementation that passes T1–T9 and claims type soundness has claimed something its profile does not support.

## O.6 The decade's ledger in one table

| | v12.0 | v22.0 |
| :--- | :--- | :--- |
| surface (constructs + annotations) | 9 + 10 | 9 + 10 |
| guarantees | 16 | 16 (S13, S16 qualified; S14, S15 strengthened) |
| refusals | 11 | 17 |
| open questions | 24 (6 open) | 27 (3 open) |
| test classes | 0 | 10, with witnesses |
| negative corpus | — | 18 defect classes, §68.4 |
| profiles | — | `v12`, `v20`, `v20-partial` |
| diagnostics | 25 | 41, no new family |

That is what a decade of maintenance looks like when the surface is closed: nothing to show, and everything to check.

## O.7 The first conformance run, and the two amendments it produced

The first run of the apparatus in this appendix is not hypothetical: it exists in the repository as `conformance/`, it runs in under a second, and it produced two amendments to this specification. The run's own report is `conformance/CONFORMANCE.md`; this section records what it found, what was changed, and what it does *not* establish.

**What was run.** Three classes, at appendix level: **T1** (the leading-token table derived from A.1–A.11 and checked for injectivity), **T2** (a prefix corpus over one wire type, with a deliberately non-conforming decoder included to prove the corpus can fail), and **T7** (canonical agreement plus discrimination over twelve structural descriptions). Profile: **`v20-partial`** — **nothing covered, two claims partial (S2, S13), fourteen uncovered**, stated on the report's first line because O.5 point 13 requires it. The distinction between a class being *run* and a claim being *exercised* is kept in the report on purpose: S6′ and S10 are decided by T7, but no protocol was projected and no replica converged, so they are uncovered.

**F1 — the leading-token law was false.** The analysis found six expression productions sharing the leading pairs `-` and `not`, because `unary` carries an optional prefix and every level above it inherits it. The law as written at v4.0 ("within a class, the leading pair is unique") therefore had no true instance in the expression class. Under **I4** the document was corrected: **A.8.1** now declares the precedence chain normatively, and the law applies between *constructs*, with a chain's members counting as one. After the amendment the check passes with zero collisions — and the run keeps both reports (`t1_before_amendment.json`, `t1.json`), so the finding is auditable rather than asserted.

**F2 — the canonical encoding did not exist.** Two implementations of K1–K6, written from the rules, disagreed on **all twelve** fixtures. The cause was not a mistake in either: K1–K6 said what the description is *normalised* to and nothing said how it is *spelled*, so S13's claim that equal fingerprints imply byte-identical canonical forms referred to bytes nobody had specified. **K7** was added to §61.3 with a normative UTF-8 grammar, an ordering rule and a factor format; after it, both implementations agree on all twelve fixtures and still discriminate all four `differs_from` pairs. A canonical form that mapped everything to one digest would have passed agreement alone, which is why the corpus checks the negative direction too.

**H1 — the harness was wrong.** The first T2 run reported four failures against a correct decoder: the harness treated each payload as a whole buffer rather than a frame in a stream, so it demanded refusal for prefixes that contained a complete frame. Nothing was amended; the harness was fixed, and the incident is in the report because a conformance suite that blames the implementation for its own model is the failure mode that gets conformance work ignored.

| Amendment | Where | Trigger | Rule |
| :--- | :--- | :--- | :--- |
| A.8.1 precedence chain; the law restated between constructs | A.8.1, §61.1 | F1 | I4 |
| K7 canonical encoding | §61.3 | F2 | I4 |

**These are not an edition.** They carry no gate record (O.1), add no construct, annotation, guarantee or diagnostic family, and change no program: they make two existing claims say what they always meant. A conformance run that amends the document is I4 working; an edition that amends the document without a gate record would be R11 broken.

**What the run does not establish.** Nothing about S13, S2 or S1 in the strong sense. T7's two implementations are by one author, so clause I2 — the clean-room clause — is unmet and the run is *self-consistency*, not independence. T2 covers one wire type and 113 prefixes. T1 is a static analysis with eight alternatives it could not resolve and therefore excluded from its own verdict. The honest summary of the first run is: **the apparatus works, it found two real defects in the specification, and it has measured almost nothing.** That is exactly the state a conformance effort should be in after its first week, and saying so is the only way it gets to the second.

## O.8 Where the run goes next

Part XIV (editions 23–32) exists because of this appendix, and its Appendix P is the register of what came of it: the fixture and witness formats became normative at v23.0–v24.0, the corpus grew to 119 fixtures at v25.0, independence got an operational definition at v26.0, and coverage became an arithmetic at v29.0. The run recorded here is profile `v20-partial`, and it is *historical* in the sense of §73.2 — a claim about one tuple, one author, one afternoon. The current run, `v32-fixtures`, reports seven of ten classes executed and still zero guarantees covered. Part XV goes further and answers a different question: not whether the rules are exercised, but whether a fragment of them can be proved (Appendix Q). The class list this appendix fixed at ten is now twelve.


---

# Part XIV — Editions twenty-three to thirty-two: the decade of evidence

*Specification work; no implementation. Part XIII ended by tabling its own best idea and refusing it, which is what a moratorium does to a design that wants to keep designing. This part does something rarer: a decade in which the language does not change at all.*

The second decade produced a gate and ten test classes, and then — in Appendix O.7 — the first conformance run, which reported three classes executed, two specification defects, two harness defects, and a profile of **zero guarantees covered, two partial, fourteen uncovered**. That report is the most useful thing in this book, and it is also an indictment: a language that specifies ten ways to be tested and executes three of them has not been tested, it has been *described as testable*.

The arithmetic is unforgiving. The moratorium of §64.4 forbids further surface until the gate passes, and the gate is a conjunction: two independent implementations, ten classes, no disagreements. There is one implementation of nothing, one author, and one corpus. A decade that adds features cannot start, because the moratorium will not lift; a decade that does nothing is an admission that the language is finished and unverified. The third decade resolves this the only way it can: **it changes what is normative.** Not the language — the *evidence about the language*.

# Chapter 70. The arithmetic of the gate

## 70.1 What an evidence decade may and may not do

The decade is bounded before it begins, because an unbounded evidence decade is just documentation with better marketing.

| May | May not |
| :--- | :--- |
| Define normative formats for fixtures and witnesses | Add a production, type, statement form, annotation or diagnostic family |
| Make the existing corpus part of the specification | Reinterpret a guarantee so it becomes easier to satisfy |
| Specify who may count as a second author, and how | Declare the gate passed on one author's work |
| Fix the arithmetic by which a profile is computed | Introduce a coverage target, score, or percentage that a vendor can optimise |
| Record disagreement as a first-class result | Treat a passing run as evidence of soundness |

Two boundaries are worth stating as rules rather than as taste. The first is **no self-certification**: any clause that lets the artefact under test declare its own status is refused on sight, which is why the decade's own best idea (a manifest field carrying the gate profile, §74.3) ends up tabled and refused. The second is **no denominator-free claim**: every status this decade defines is a fraction of something named, because "verified" without a denominator is a word, not a claim.

## 70.2 The five laws of an evidence decade

Editions four through twelve compounded under five laws of change (§60.3). The evidence decade compounds under five laws of *measurement*, and they are written to be violated visibly.

**EV1 — Fixtures before implementations.** A test class is normative only when its fixtures are written down in the document, with inputs, expected verdicts and witness obligations. A class that exists only as prose is a *specified but unexecuted* class, and the profile must print it as such (P-120).

**EV2 — The model is named.** Every check states what it is a model of, and what it is not. A model of the rules the document states is evidence about the document. It is not evidence about a compiler, and a report that blurs the two is worse than no report, because it looks like coverage.

**EV3 — An incident is part of the apparatus.** A harness defect is recorded, named and kept, exactly as a specification defect is. The first conformance run produced two of each (F1, F2 in the document; H1, H2 in the harness), and in both harness cases the first report blamed the thing under test. A suite that does not carry its own incidents is not evidence of anything.

**EV4 — Coverage is a number with a denominator.** A guarantee is covered when the classes that decide it have fixtures, witnesses on both sides of every boundary, and two independent authors in agreement. Anything less is partial, and partial is spelled out in words rather than rounded up.

**EV5 — No class may pass by weakening itself.** A check that cannot fail is removed rather than kept. This is why every executed class in the kit carries a deliberately wrong model — an optimistic decoder, a depth-by-addition delegation, a push scheduler, a checker that ignores the control context, a checker that permits use-after-free — and requires the check to catch it with a witness.

| Law | Forbids | Costs |
| :--- | :--- | :--- |
| E1 | classes that are prose only | the writing of fixtures by someone who is not writing the implementation |
| E2 | "validated" as a description of a model | every report becomes longer and less quotable |
| E3 | quietly patching the harness | the apparatus carries its own embarrassing history in public |
| E4 | coverage percentages, badges, scores | a decade in which the headline number stays at zero |
| E5 | tests kept for reassurance | each class needs a second, wrong implementation, written on purpose |

## 70.3 The evidence ladder

Before the decade can report anything, it needs a scale that distinguishes *specified* from *checked* from *independently checked*. Five rungs, and a guarantee may sit on exactly one.

| Rung | Name | What it means | Who can claim it |
| :--- | :--- | :--- | :--- |
| **E0** | unspecified | the guarantee is named and nothing more | nobody |
| **E1** | specified | normative text states what the guarantee is, and what it is not | the document |
| **E2** | witness-specified | a witness format exists: the guarantee says what a counter-example looks like and what a pass looks like | the document |
| **E3** | checked against fixtures | fixtures exist for every deciding class, both boundary sides are exercised, one author's checks pass | one author, and the profile must say so |
| **E4** | independently checked | the above, with a second author working from the document alone under a disclosed clean-room window | the gate |

The ladder is the decade's central invention and its central disappointment. It makes progress legible — at v22.0 the ledger sat at E1/E2, at v31.0 seven guarantees reach E3 — and it makes the gate impossible to declare early, because E4 requires something no amount of writing can produce: another person.

> ***Open question (Q28).*** Does the ladder belong in the language document at all, or in a conformance annex that the document merely cites? A language that defines its own measure of verification invites the measure to become the specification's purpose. *Deferred in v23.0, closed in v30.0 by making the ladder normative but the profiles external: the document defines the rungs; only a run may claim one.*

## 70.4 What the decade refuses to claim

The decade's first act is a refusal, because the alternative is a decade spent implying something false.

> **Refusal (stated at v23.0, and unchanged through v32.0).** This decade does not claim that BetterScript is verified, sound, or conformant. It claims that the *evidence procedure* is now specified precisely enough to be executed by someone other than its author, and that executing it produces a number. At the close of the decade that number is: **7 of 10 classes executed, 7 of 16 guarantees at E3, 0 at E4, 0 covered.**

The rest of this part is the machinery that produces that sentence, and the argument for why a sentence like it is worth a decade.


---

# Chapter 71. Editions twenty-three to twenty-five: the fixtures become law

Three editions, one idea: the corpus stops being tooling and becomes text. Everything the first conformance run did was, strictly speaking, unauthorised — the kit executed analyses that the document described but did not define, and when a check disagreed with the book there was no clause saying which one was wrong (F1 and F2 were resolved by judgement, not by rule). Editions 23–25 remove the judgement.

## 71.1 Edition 23.0 — the fixture format

**Normative text.** A *fixture* is a member of the specification corpus. It is a record with seven fields, written in the document's own notation, and it is normative in the same sense as a production:

| Field | Content | Why it is required |
| :--- | :--- | :--- |
| `id` | stable, never reused: `T3/own-004` | a witness must be citable a decade later |
| `class` | the deciding class, T1–T10 | a fixture that decides nothing is prose |
| `input` | the smallest input that exercises the rule | minimality is what makes adjudication possible (§71.3) |
| `expect` | `accept` / `reject` / `values` | both boundary sides must be populated |
| `rule` | the clause the fixture is testing | a fixture without a clause is a bug report |
| `witness` | what a *failing* implementation produces | the format of a counter-example, per O.4 |
| `origin` | `document`, `disagreement`, or `incident` | where the fixture came from is part of its standing |

The `origin` field is the decade's small innovation, and it is what makes the corpus grow from conflict rather than from imagination. A fixture that came from a recorded disagreement between two implementations has more standing than one written by the author of a check, because it exists only because something went wrong. Fixtures of origin `incident` are the harness's own bugs, frozen as regression tests — H1's four false failures and H2's unthreaded control label are fixtures now, and they will fail again if the mistake is made again.

**Cost.** A fixture is longer than the prose it replaces, and there are a hundred and eighteen of them at v25.0. The appendix that holds them (P.3) is the least readable twenty pages in this book, and it is the only part of the book that a machine can execute.

**What it forbids.** A class with no fixtures may no longer be described as "specified" without also being described as unexecuted. Appendix O.5's profile discipline (P-120) was already written that way for the profile; v23.0 extends it to the class table, so the count of executed classes is printed next to the count of specified ones in every profile.

## 71.2 Edition 24.0 — the witness, and the disagreement record

A witness format existed in outline (O.4). Edition 24.0 makes it precise enough to be produced mechanically, and then adds the thing the second decade lacked: a record of what happens when two implementations disagree.

**Normative text.** A witness is a minimal input, the expected verdict, the observed verdict, and the shortest prefix or smallest reduction at which the failure appears — `two_entries` prefix 4, in the first run's example. A *disagreement record* (D-record) is a witness with two observed verdicts instead of one:

| Field | Meaning |
| :--- | :--- |
| `witness` | as above, minimal and reproducible |
| `verdict_a`, `verdict_b` | the two implementations' outcomes |
| `attribution` | `document` / `check_a` / `check_b` / `undetermined` |
| `disposition` | `amended` (with the clause) / `fixture` (admitted as-is) / `withdrawn` |
| `challenger` | who recorded it, and which implementation they were working from |

The important field is `disposition: fixture`. **A disagreement is admitted to the corpus whether or not it is resolved**, because the corpus's job is to remember what the document could not decide. This inverts the usual practice, where a flaky or contested test is deleted; here it is promoted, and both verdicts are recorded. A class whose corpus contains unresolved D-records cannot reach E4, which is the only penalty, and it is a penalty paid in public.

## 71.3 The adjudication protocol

Adjudication was, in the first run, a judgement call by the only author available. v24.0 makes it three steps and one rule.

1. **Reproduce.** A disagreement that cannot be reproduced from its witness is not a disagreement; it is a flake, and it is recorded as an incident (E3), not a D-record.
2. **Minimise.** The witness is reduced until removing any element makes the failure disappear. Minimality is what makes step 3 possible, and it is also what makes the record citable.
3. **Attribute.** Exactly one attribution is permitted, from the four in the table above — and `undetermined` is a legitimate outcome that must be given a deadline, not a resting place.

The rule that governs attribution is I4, already on the books: **the document is presumed at fault** unless the check is demonstrably wrong. The first run is the precedent. T1's leading-token law failed against six productions; the productions were right and the law was false. T7's two implementations disagreed on twelve of twelve fixtures; both were faithful to a document that had never said how a canonical form is spelled. In neither case was an implementation at fault, because there were no implementations — there was a document that had not finished.

> **Note on symmetry.** The protocol is written so that it can accuse the author of the corpus. A fixture whose `rule` field cites a clause that does not say what the fixture tests is itself a defect, and v24.0 requires it to be withdrawn rather than quietly retargeted. Two of the first run's eight "unresolved" T1 alternatives were retired this way.

## 71.4 Edition 25.0 — the negative corpus, and what it costs to be executable

Edition 25.0 does the work §68.4 only outlined: the eighteen defect classes of §3.16 become eighteen fixture families, one per class, each with an accepting fixture and a rejecting one. The corpus at v25.0 is **118 fixtures across ten classes**, the majority of them negative — the eighteen defect classes of §3.16 supply most of the rejecting side.

| Class | Fixtures | Families | Status at v25.0 |
| :--- | ---: | ---: | :--- |
| T1 leading tokens | 14 | 3 | executed |
| T2 prefix/boundary | 37 | 4 | executed |
| T3 ownership | 13 | 5 | executed |
| T4 effects/delegation | 11 | 3 | executed |
| T5 information flow | 9 | 3 | executed |
| T6 reactivity | 8 | 2 | executed |
| T7 canonical/protocol | 12 | 3 | executed |
| T8 evidence/artefact | 6 | 2 | specified, unexecuted |
| T9 placement/integrity | 6 | 2 | specified, unexecuted |
| T10 type soundness | 2 | 1 | specified, unexecuted |
| **Total** | **118** | **28** | **7 of 10 executed** |

The pattern in that table is the honest shape of the decade: the classes that could be executed cheaply were executed first, and they are the ones whose rules are small enough to model — ownership as a state machine, effects as an algebra, labels as a lattice, reactivity as an ordering. T8, T9 and T10 need artefacts: a signed package, a partition, a type derivation. They are not harder to *think about*; they are harder to *build a fixture for*, and the decade ends with them specified and unexecuted rather than executed badly.

> **Refusal (R18).** A source file may not declare which fixtures it satisfies. Coverage annotations in the artefact under test are refused: the moment a program can assert its own conformance, the assertion becomes the thing that is tested, and E4 becomes worthless.
>
> **Open question (Q29).** Who maintains a normative fixture corpus, and what happens when the person who wrote a fixture is also the person whose implementation it accuses? *Closed at v27.0: the corpus is versioned with the document, its hashes are printed in every profile (§73.2), and the author-conflict case is handed to the disclosure protocol of §72.2 — which is to say, to the second author.*


---

# Chapter 72. Editions twenty-six to twenty-eight: the second author

The gate's hard clause has always been I2: two implementations, independent, agreeing. Everything else in the gate is arithmetic that a determined person can grind through. I2 is not arithmetic, because independence is a property of *people*, and a document cannot inspect a person.

The first conformance run is the case in point. T7 ran two implementations and they agreed on twelve of twelve fixtures — after the K7 amendment. The report says, in its own results table, "both implementations by one author: I2 unmet". Two pieces of Python were enough to satisfy the letter of "two implementations" and not remotely enough to satisfy the spirit, because the same person wrote both, from the same amended appendix, in the same afternoon. Editions 26–28 are about what would have to be true for that row to read differently.

## 72.1 Edition 26.0 — independence, defined operationally

**Normative text.** An implementation B is *independent of* implementation A, for the purposes of clause I2, when all of the following hold:

| # | Condition | Why it is checkable |
| :--- | :--- | :--- |
| I2-a | B was written from the document alone: no reading of A's source, tests, commit history, or issue tracker | disclosed, not inspected (§72.2) |
| I2-b | the clean-room window was declared **before** B began, with a start date | a declaration that precedes the work can be disbelieved only by evidence |
| I2-c | B's author was not involved in writing the clauses B implements | authorship of the document is public |
| I2-d | B's author did not run the corpus before B existed | the corpus is published; that it was *not* consulted is disclosed |
| I2-e | any contamination is disclosed in the record, with the date it occurred | contamination is inevitable; concealment is not |
| I2-f | if contamination is disclosed, B forfeits E4 for the affected classes and may re-enter after a new window | a restart is cheap; a false claim is not |

Condition I2-b is the load-bearing one. A window declared afterwards is a narrative; a window declared beforehand is a commitment that can be violated, and violations are what records are for.

**Cost.** The protocol makes the second author slower and worse. B may not use the corpus until it is written, may not look at A's design decisions, and will therefore make different, probably inferior, choices — which is exactly the disagreement the gate wants, because a second implementation that agrees too easily is a second reading of the same mind.

## 72.2 Edition 27.0 — the disclosure form

The clean-room protocol is unenforceable by inspection and honest about it, so the document does the next best thing: it specifies the *form* of the claim.

**Normative text.** Every independence claim is a record with nine fields, published with the profile: window start, window end, what the author read before the window (by title, not by memory), whether the corpus was consulted and when, every contamination event with a date, which classes were affected, whether E4 was forfeited and re-entered, who recorded the disclosure, and an attestation in the author's own words that no undisclosed contamination occurred.

> **Refusal (R19).** No implementation may certify its own independence, and no document may certify it either. The form records a claim; it does not establish one. Clause I2 remains *unmet until a profile exists whose disclosure form is complete* — and completeness is a property of the record, not of the truth.
>
> **This closes Q26** ("what makes two implementations independent, and who certifies it?") **by refusal of the second half.** The document can say what independence is; nothing in the document can certify that it happened. Certification is an institution — a laboratory, a standards body, an auditor with subpoena power — and the book's final word on Q26 is that a language specification is the wrong instrument for the job, and should say so rather than pretend.

The refusal is uncomfortable and it is the point. A specification that could certify independence would be a specification with authority over people, which no document has. What a document can do is make the claim falsifiable: nine fields, published, with dates.

## 72.3 Edition 28.0 — disagreement between people

The corpora of editions 23–25 handle disagreement between *implementations*. Edition 28.0 handles the worse case: two authors reading the same clause and building different things, both faithfully.

The protocol is a three-way record. The D-record gains a third column, and the adjudication has one new rule: **the disputed clause is rewritten to be decidable, or the class is demoted.** Not "clarified" — rewritten, with the ambiguity named in the rationale, because a clause two careful readers can implement differently is ambiguous whether or not anyone can see it yet. If no rewrite makes it decidable, the class drops from E3 to E2 (witness-specified, unexecuted), and the profile prints the demotion in the same sentence as the class's name.

| Situation | Disposition | Effect on the ladder |
| :--- | :--- | :--- |
| A and B agree, corpus agrees | `agreement` | class may reach E4 |
| A and B agree, corpus was wrong | fixture withdrawn; document amended (§71.3) | unchanged after amendment |
| A and B disagree, one is faithful | `check_a` / `check_b` attribution; failing side gets a fixture | unaffected |
| A and B disagree, both faithful | `undetermined` → clause rewritten or class demoted | E3 → E2 if undecidable |
| A and B disagree on a *fixture's* rule | the fixture is at fault; withdraw it | one fixture lost, not a class |

The 28.0 rule has a property its authors did not expect and then kept: **rewriting for decidability usually removes the need for the class.** Three of the twenty-eight fixture families at v25.0 tested clauses that, once rewritten to be decidable, stated something the type system already implied. Those families were retired, and the guarantee they were meant to witness moved down rather than up — a decrease in the number of tests accompanied by an increase in knowledge, which is the only kind of decrease an evidence decade may report.

## 72.4 What the three editions cost

| Edition | Added | Removed | Ledger effect |
| :--- | :--- | :--- | :--- |
| 26.0 | I2-a … I2-f; the operational definition of independence | the informal phrase "independent implementation" from six clauses | Q26 half-closed |
| 27.0 | the nine-field disclosure form; R19 | the implication that a profile can certify itself | refusals 18 → 19 |
| 28.0 | the three-way D-record; decidability-or-demotion | three fixture families that tested implied rules | Q26 closed; Q29 closed |

No production, no diagnostic, no invariant. The decade's third of a decade is a form, a refusal, and a rule for giving up.


---

# Chapter 73. Editions twenty-nine to thirty-one: coverage as arithmetic

A ladder with five rungs and a corpus with 119 fixtures still leaves the question the first conformance run answered badly: *is this guarantee covered?* The run answered it in prose, one guarantee at a time, and the answer was mostly no. Editions 29–31 replace the prose with a computation.

## 73.1 Edition 29.0 — the coverage algebra

**Normative text.** A guarantee *G* is **covered** by a profile *P* when all four conditions hold, and the profile must show which one failed when it does not:

| # | Condition | Failure mode it prevents |
| :--- | :--- | :--- |
| C1 | every class that decides *G* appears in *P* as executed | a guarantee riding on a class nobody ran |
| C2 | for each such class, the corpus contains at least one accepting and one rejecting fixture per boundary | a check that only ever says yes |
| C3 | no unresolved D-record with `attribution: undetermined` is open against those fixtures | a disagreement papered over by arithmetic |
| C4 | at least two authors' implementations appear in the profile for those classes | independence, the clause no arithmetic can produce |

*G* is **partial** when C1–C3 hold and C4 does not, and **uncovered** otherwise. The three states are exhaustive, which is the point: there is no fourth state called "probably fine".

The algebra has a consequence the decade's authors did not plan for. C3 means that a profile can be *demoted by a record it did not create* — someone else's unresolved disagreement, filed against the same clause, moves a guarantee from covered to partial until it is adjudicated. A guarantee is therefore never anyone's private property, and the corpus becomes a commons with a queue.

## 73.2 Edition 30.0 — the profile is a hash, not a claim

**Normative text.** A profile is valid only for the tuple it was computed from: document version, corpus hash, the set of implementations with their versions, and the disclosure forms of their authors. A profile printed against any other tuple is **historical**, and must be labelled so — the labelling being the difference between a data point and a marketing asset.

This is why the first run's report is titled with a profile name rather than a verdict. `v20-partial` is not a claim about BetterScript; it is a claim about *one tuple*, on one afternoon, by one author, and its own first line says so.

| Field | In the profile | What happens when it changes |
| :--- | :--- | :--- |
| document version | `22.0` | a run against a later document supersedes it; the old profile is historical |
| corpus hash | printed, `sha256:…` | a fixture added or withdrawn invalidates every claim resting on it |
| implementations | name, version, author, window | a second author changes C4 for every class they touch |
| class table | executed / specified-unexecuted | a demoted class drags its guarantees down with it |

The hash makes a small thing possible that prose cannot: **disagreement about a profile becomes disagreement about arithmetic.** Two parties who disagree about whether BetterScript is verified can compare tuples, and the argument moves from adjectives to the question of whether the corpus is right — which is a question with a procedure (§71.3).

> ***Open question (Q30).*** May a profile be computed incrementally — class by class, by different people, at different times? *Closed at v30.0, yes, on condition that the tuple is printed with every partial profile and that no incremental profile may claim C4 unless a single run contains both implementations.* The hash of the corpus, not the date of the run, is the unit of trust.

## 73.3 Edition 31.0 — thresholds, refused before they were proposed

The obvious next step is a coverage percentage: 70% of guarantees at E3 for a beta, 100% for a release. The decade refuses it before anyone proposes it, and the refusal is worth reading because it is the one place where the evidence decade argues against its own metric.

**The argument.** A conjunction has no gradient. The gate's exit condition is a conjunction of ten class results and one independence clause; a program that satisfies nine tenths of a conjunction satisfies *nothing* in the conjunction. Percentages exist to be optimised, and the only way to optimise coverage is to add fixtures for the clauses that are easy to decide — which are, by construction, the clauses that were already partly checked. The remaining work would then be exactly what the metric makes invisible.

There is a second, sharper reason. Every percentage invites a target, every target invites a *scope* argument, and the scope argument is where verification dies: "the beta target excludes T9 because placement needs a cloud account". The decade has watched this happen in other fields and writes the rule down.

**Normative text.** No coverage percentage, score or badge may be derived from a profile and published as a claim about a document version. A profile states three counts — classes executed, guarantees at each rung, refusals outstanding — and no ratio. The counts are the same information, arranged so that it cannot be optimised.

## 73.4 The matrix at v31.0

Sixteen guarantees against ten classes, with the rung each guarantee sits on. The last column is what the profile prints.

| Guarantee | Deciding classes | Rung at v31.0 | Why not higher |
| :--- | :--- | :--- | :--- |
| S1 type soundness | T2, T10 | **E1** | T10 specified and unexecuted |
| S2 boundary soundness | T2 | **E3** | one wire type; boundary surface not covered |
| S3 ownership soundness | T3 | **E3** | no lifetimes, no regions |
| S4 effect soundness | T4 | **E3** | a model of the rules, not a type checker |
| S5' information-flow | T5 | **E3** | four-point lattice, no principals |
| S6' protocol safety | T7 | **E2** | no protocol was projected by any run |
| S7' placement soundness | T9 | **E1** | T9 specified and unexecuted |
| S8'' package integrity | T9 | **E1** | as above; no signed artefact was built |
| S9' reactive consistency | T6 | **E3** | no async sources, no replay |
| S10 merge convergence | T7 | **E2** | no replica converged in any run |
| S11 cost soundness | T2 | **E2** | cost is measured on one wire type only |
| S12 verification attribution | T9 | **E2** | witness format exists; nothing attributed |
| S13 canonical identity | T7 | **E3** | one author: C4 fails |
| S14 delegation reach | T4 | **E3** | bounded model, no partition |
| S15 staleness bound | T9 | **E2** | specified, not exercised |
| S16 evidence completeness | T9 | **E2** | specified, not exercised |

Seven at E3, six at E2, three at E1, none at E4, **none covered**. The number that did not move all decade is the last one, and the decade's argument is that this is the number doing its job.

> ***Open question (Q31).*** May a vendor contribute fixtures? *Closed at v31.0 without a new refusal: contributions enter only as D-records with attribution and a minimal reproducer, so a contributed fixture arrives with a disagreement attached and cannot be authored into convenience.*
>
> ***Open question (Q32).*** What becomes of a class that can never be executed — the one whose pass criterion depends on timing, an external network, or hardware nobody will buy? *Open. The decade's proposal is a permanent `specified-unexecuted` mark with a written reason, printed in every profile forever; that is honest but it is not coverage, and nobody has proposed better.*
>
> ***Open question (Q33).*** Who pays for the second author, and what happens to a language whose gate is arithmetic that only a funded institution can finish? *Open, and out of scope for a specification — which is exactly why it is written down rather than resolved.*


---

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


---

# Appendix P. The evidence register, editions 23–32

What Appendix O does for the gate and Appendix N does for the decade of surface, this appendix does for the decade of evidence: the release records, the three normative formats, the disclosure form, the profile arithmetic, and the ledger at v32.0 — all of it in one place, so that a reader who wants to know what the third decade actually produced does not have to reconstruct it from five chapters.

## P.1 Release records, editions 23–32

| Edition | What changed | What it cost | What it refused | Gate status after |
| :--- | :--- | :--- | :--- | :--- |
| **v23.0** | the fixture becomes a normative record with seven fields; `origin` distinguishes document, disagreement and incident | a corpus that must be written by someone other than the checker's author | classes described as testable without fixtures | 3 → 4 classes executable |
| **v24.0** | the witness format is made mechanical; the D-record; the three-step adjudication protocol | adjudication written as a procedure rather than a judgement | "clarify" as a resolution (§71.3) | 4 |
| **v25.0** | §68.4's eighteen defect classes become eighteen fixture families; 118 fixtures | 20 pages of the least readable text in the book | source-level coverage annotations (**R18**) | 7 classes executable, 7 executed |
| **v26.0** | I2-a … I2-f: independence defined operationally, with a declared window | the second author may not read the corpus until done | the phrase "independent implementation" without a window | 7, 0 at E4 |
| **v27.0** | the nine-field disclosure form; Q26 closed by refusal | a claim that is recorded and not established | self-certified independence (**R19**) | 7 |
| **v28.0** | the three-way D-record; decidability-or-demotion | three fixture families retired as implied rules | clauses kept because rewriting them would be embarrassing | 7, corpus 119 |
| **v29.0** | the coverage algebra: C1–C4, and three states that exhaust the space | a profile can be demoted by someone else's grievance | "probably fine" as a fourth state | 0 covered, 7 E3 |
| **v30.0** | the profile becomes a hash over document, corpus, implementations and disclosures; historical labelling | every old profile is demoted to a data point | profiles without a tuple | as v29.0 |
| **v31.0** | the matrix at 16 × 10; Q30 and Q31 closed; thresholds refused before proposal | the number that does not move | coverage percentages, scores, badges | 0 covered |
| **v32.0** | the audit; the `evidence` manifest field tabled and refused (**R20**) | a decade with nothing a user can write | an artefact that is its own witness | **0 covered, 0 E4** |

## P.2 The five laws, normatively

**E1.** A test class MUST have normative fixtures — input, expected verdict, deciding clause, witness — before it may be reported as executed. A class without fixtures MUST be reported as `specified-unexecuted` wherever its name appears.

**E2.** A check MUST state the model it is a model of, and the things it does not model. A report MUST NOT describe a model's agreement with the text as evidence about an implementation.

**E3.** A defect in the checking apparatus MUST be recorded, named and retained as a fixture of origin `incident`. It MUST NOT be corrected silently.

**E4.** A guarantee MAY be reported as covered only when C1–C4 of §73.1 all hold for the profile's tuple. Partial coverage MUST be reported with the failing condition named.

**E5.** A check that cannot fail — one for which no plausible implementation produces the failing verdict — MUST be removed from the class rather than retained. Each executed class therefore carries at least one deliberately wrong model that the check is required to catch.

## P.3 The fixture, the witness, and the D-record

**Fixture.** `id` (stable, never reused), `class` (T1–T10), `input` (minimal), `expect` (`accept` / `reject` / `values`), `rule` (the clause tested), `witness` (what a failing implementation produces), `origin` (`document` / `disagreement` / `incident`).

**Witness.** The minimal input, the expected verdict, the observed verdict, and the shortest prefix or smallest reduction at which they diverge — for example `two_entries`, prefix 4, one partial entry returned for a four-byte prefix.

**D-record.** A witness with two observed verdicts, plus `attribution` (`document` / `check_a` / `check_b` / `undetermined`), `disposition` (`amended` with the clause / `fixture` / `withdrawn`), and `challenger`. A D-record with `attribution: undetermined` blocks C3 for its guarantee until adjudicated, whoever filed it.

**The 28 fixture families at v25.0**, by class: T1 three · T2 four · T3 five · T4 three · T5 three · T6 two · T7 three · T8 two · T9 two · T10 one. Four further fixtures were admitted from disagreements at v28.0 and three retired as implied rules, leaving **119**.

## P.4 The disclosure form

Nine fields, published with every profile that claims a class at E4: window start · window end · what the author had read before the window (by title) · whether the corpus was consulted, and when · every contamination event with a date · classes affected · whether E4 was forfeited and re-entered · who recorded the disclosure · an attestation in the author's own words.

A form that is incomplete is not a weaker claim; it is not a claim. **R19** forbids anyone — author, vendor or document — from certifying the independence of an implementation, because certification is an institutional act and a specification has no authority over people.

## P.5 The coverage matrix

The full 16 × 10 matrix is §73.4 and is reproduced in every profile. What matters here is its shape at the close of the decade:

| Rung | Guarantees | Which |
| :--- | ---: | :--- |
| E4 independently checked | **0** | none |
| E3 checked against fixtures | 7 | S2, S3, S4, S5', S9', S13, S14 |
| E2 witness-specified | 6 | S6', S10, S11, S12, S15, S16 |
| E1 specified only | 3 | S1, S7', S8'' |
| **Covered** (C1–C4) | **0** | none |

S1 sits at E1 despite T2 being executed, because S1 is decided by T2 *and* T10 and T10 has never been run. That single cell is the clearest illustration of why the algebra is a conjunction: a guarantee is only as checked as its least checked decider.

## P.6 Profile arithmetic and validity

A profile is a tuple — document version, corpus hash, implementations with versions and authors, disclosure forms — plus four counts: classes executed of ten, guarantees at each rung of sixteen, refusals outstanding, open questions. It carries **no ratio**, by §73.3. A profile printed against another tuple is labelled **historical**.

The profile recorded in `conformance/CONFORMANCE.md` for this document is `v32-fixtures`: seven classes executed, **0 covered, 7 partial, 9 uncovered**, 119 fixtures, one author. It is historical the moment the corpus hash changes, and it says so.

## P.7 The ledger at v32.0

| | v22.0 | v32.0 |
| :--- | ---: | ---: |
| Editions specified | 22 | **32** |
| Parts | 13 | **14** |
| Invariants | 15 | 15 |
| Guarantees | 16 | 16 (0 at E4, 7 at E3) |
| Refusals | 17 | **20** — R18 coverage annotations, R19 self-certified independence, R20 the evidence field |
| Open questions | 27, 3 open | **33, 4 open** — Q25, Q27, Q32, Q33 |
| Diagnostics | 41 | 41 |
| Normative formats for evidence | 0 | **3** |
| Fixtures | 0 | **119** |
| Classes executed | 3 | **7** |
| Implementation | none | **none** |

## P.8 The exit condition, as arithmetic

The moratorium lifts when, for one tuple: all ten classes are executed (C1), every boundary has fixtures on both sides (C2), no undetermined D-record is open against the fixtures of any guarantee (C3), and two implementations appear whose authors' disclosure forms are complete (C4). Nothing in that sentence is a matter of opinion, which was the whole purpose of the decade — and every clause of it is currently false except C1 for seven of ten classes.

## P.9 What this appendix refuses to claim

It does not claim that BetterScript is verified. It does not claim that seven executed classes are seven tenths of anything, because a conjunction has no gradient. It does not claim that the models of T3–T6 are implementations, and it prints the thing they are models of next to every verdict. And it does not claim that the third decade was progress in the only sense a user cares about — a language they can write — because it was not: it was progress in the sense a claim cares about, which is that the claim got weaker and the arithmetic got honest.

## P.10 Where the ledger went next

Part XV added two classes and no guarantee. At v42.0 the counts in P.7 change in exactly four places: test classes 10 → **12** (T11 executed, T12 specified), fixtures 119 → **125**, refusals 20 → **22** (R21, R22), and open questions 33 → **38, 6 open**. Everything else holds: 16 guarantees, 15 invariants, 41 diagnostics, 0 covered — and S1 now carries a *scope*, `E3` at kernel and `E1` at source, which is the only rung in this book that has ever been printed with a qualifier inside the verdict. Q.5 has the arithmetic; §79.2 has the profile.


---

# Part XV — Editions thirty-three to forty-two: the decade of the kernel

*Specification work; no implementation. The decade of evidence ended by refusing to claim that BetterScript is verified, and printed the number that proved it: seven of ten classes executed, zero guarantees covered. This part is the only honest response available to a document — it stops testing the rules and starts proving a fragment of them.*

Part XIV's instruments were models and corpora: they check what a rule *does* on cases someone thought of. That is the right instrument for a language whose implementation does not exist, and it has a ceiling that no additional fixture can lift. A model of ownership that agrees with the chapter is evidence about the chapter; ten thousand random programs are evidence about ten thousand programs.

There is one instrument that is not a sample, and it is available to a specification even with no implementation: **write down a fragment small enough to reason about completely, state the theorems that matter for it, and then exhaust it.** Exhaustion is not proof, but it is a different kind of evidence from a corpus, because the search is bounded by a *size* rather than by imagination. The decade of the kernel is that instrument, applied to the smallest fragment that still deserves the name BetterScript.

# Chapter 75. Why proof, after a decade of evidence

## 75.1 The gap the evidence decade could not close

| Question | Corpus answer (Part XIV) | What a kernel answers |
| :--- | :--- | :--- |
| Does a well-typed program get stuck? | not on the 9,218 terms tried | not on any term up to size six (§77.3) |
| If a rule's premise is deleted, what breaks? | a fixture fails, if one exists | a *named term* refutes the theorem (§77.4) |
| Is the type relation still sound when the semantics is naive? | invisible to a corpus | preservation fails on `let x = true in λx:Nat. x` (F4) |
| What does the proof assume? | the profile names the model | the theorem names its fragment, in the theorem |

The third row is not hypothetical. Writing the kernel and exhausting it found a defect that seven classes and a hundred and nineteen fixtures had not touched, because no fixture in the corpus happened to shadow a binder: **substitution.** A naive `t[x := v]` makes preservation false, and the refutation is three lines long.

## 75.2 Why a fragment, and which

A kernel is only useful if it is *smaller than the language in a principled way*. The choice of what to leave out is therefore the design, and it is stated before the rules so that it cannot be retrofitted.

BS-Core keeps: functions, pairs, booleans, naturals, unit, `let`, conditionals, and call-by-value evaluation with a store-free semantics. Eleven term forms, five type forms, and a context.

BS-Core excludes, for stated reasons:

| Excluded | Why it is not in the kernel |
| :--- | :--- |
| linearity and typestate | changes the theorem: the statement becomes about contexts that split, and the fragment stops being small |
| effects and capabilities | the interesting theorem is a *refinement* (effects grow monotonically along a reduction), which needs a second judgement |
| information-flow labels | the theorem is noninterference, which is a *relational* statement over two runs, not a preservation property |
| units and refinements | the theorem is undecidable without a solver; the solver is a separate claim with its own evidence |
| records, variants, protocols, components | surface: they elaborate into the kernel, and elaboration is the unverified seam (§78) |
| recursion and mutation | termination is not preserved by reduction; the kernel would need coinduction or a step index |

The exclusion list is the honest part of the decade, and it is printed in every kernel verdict. A reader who wants to know whether BetterScript is sound will not find the answer here; a reader who wants to know what *can* be established, and exactly how far it reaches, will.

## 75.3 The five laws of a proof decade

Part XII compounded under laws of change, Part XIV under laws of measurement; Part XV compounds under laws of *proof*, and the first is the one that keeps the other four honest.

**PR1 — The fragment is named in the theorem.** No result in this part is stated without the fragment it holds in. "Preservation for BS-Core" is a result; "preservation" is a slogan.

**PR2 — Every premise earns its place by a refutation.** For each premise in a rule that a theorem depends on, the part must produce the term that breaks the theorem when the premise is deleted. A premise that no term can refute is not load-bearing, and the part says so rather than pretending.

**PR3 — Exhaustion is not proof, and is never called proof.** The bound, the grammar and the enumeration order are printed with every verdict (R21).

**PR4 — The seam is instrumented.** The gap between the kernel and the language is *elaboration*, and the only thing that can be said about an unverified seam is what must be preserved across it (§78.1). Every surface construct therefore carries an elaboration obligation or is declared outside the kernel's reach.

**PR5 — A kernel may only reduce what it covers.** No guarantee moves up the ladder because a *fragment* of it was proved. S1 at kernel scope is not S1, and §79.4 refuses the upgrade in writing.

## 75.4 What the decade does not do

It does not mechanise. There is no proof assistant in this book's toolchain and no machine-checked proof, only a machine-executed enumeration plus paper proofs whose steps are short enough to audit by reading. The distinction matters enough to be a refusal (§79.3): the phrase "machine-checked" will not appear in this book in connection with anything the book itself produced.

It also does not claim the kernel is BetterScript. The kernel is a fragment chosen because its theorems are provable in an afternoon; the language is a decade of surface whose elaboration into that fragment is exactly as unverified at v42.0 as it was at v22.0. What has changed is that the *target* is now written down, and a target that is written down can be tested by someone else.


---

# Chapter 76. Editions thirty-three to thirty-five: BS-Core, and the defect it found first

Three editions define the kernel: the syntax and the type relation (33.0), the operational semantics with substitution as a rule rather than a convention (34.0), and the fixture family that makes the kernel a class like any other (35.0). Appendix Q holds the rules in full; this chapter holds the argument and the incident.

## 76.1 Edition 33.0 — syntax and the type relation

**Normative text.** BS-Core has five type forms — `Bool`, `Nat`, `Unit`, `T₁ × T₂`, `T₁ → T₂` — and eleven term forms: the three constants (`true`, `false`, `zero`), `unit`, variables, `succ`, `pred`, `iszero`, pairs with `fst`/`snd`, `if` with an implicit `unit` else, `cond` with an explicit else, `λx:T. t`, application, and `let x = t₁ in t₂`.

The type relation is the ordinary one, with three premises that later prove load-bearing:

| Rule | Premise that will matter |
| :--- | :--- |
| `pred t` and `iszero t` | `t : Nat` — without it, `pred true` is well typed and stuck (§77.4) |
| `if t₁ then t₂` / `cond t₁ t₂ t₃` | `t₁ : Bool` **and** both branches have the same type — dropping either yields a stuck well-typed term |
| `let x = t₁ in t₂` | `t₁`'s type becomes `x`'s type in the body, and **the binder is capture-avoiding** |

The third row is where the decade's first finding arrived, and it arrived from the machine rather than from reading.

## 76.2 Edition 34.0 — substitution is a rule (F4)

The first version of the kernel wrote substitution the way every lecture note writes it:

```
t[x := v]        v,                                if t = x
                 t,                                if t is a constant
                 t[x := v] applied structurally   otherwise, binders included
```

and the exhausted search — 298,930 terms, 9,218 well typed — rejected the kernel on the sixteenth preservation failure it found:

```
let x = true in (λx:Nat. x)     :  Nat → Nat
  →  λx:Nat. true               :  Bool → Bool
```

The reduction is correct. The substitution is not: `x` inside the lambda is bound by the *lambda's* binder, not by the `let`, and a naive walk replaces it anyway. The term never appeared in any corpus, because no T3–T7 fixture happened to shadow a variable — the class of programs that refutes the naive rule is not exotic, it is simply not the class anyone writes fixtures from.

**Fixed in the document, not in the checker (rule I4).** Edition 34.0 states substitution as capture-avoiding: a binder whose name equals the substituted variable stops the walk, and a binder that would capture a free variable of `v` is renamed to a fresh name first. The kernel now also states the convention explicitly — *bound names may shadow freely; the semantics never relies on them being distinct* — so an implementation that uses de Bruijn indices satisfies the rule by construction.

Three consequences follow, and all three are written in Appendix Q.2:

1. **Substitution is normative.** It was, in the first draft, an implementation detail of the operational semantics; a rule that changes types cannot be a detail.
2. **Renaming must be type-preserving.** The fresh-name step is not cosmetic: `λx:Nat. x` and `λy:Nat. y` must have the same type, and a kernel that renames without preserving the type has the same bug in a less visible place.
3. **The corpus grows from this.** The shadowing term is fixture `T11/kern-003`, origin `incident` — the third recorded incident in this book's conformance work (H1, H2, and now F4 at kernel scope), and the first one found by a machine rather than by a disagreement.

## 76.3 Edition 35.0 — the kernel becomes a class

A kernel that is not a test class is a chapter. Edition 35.0 makes it **T11**: the class whose fixtures are terms and whose verdicts are the two theorems.

| Fixture | Term | Obligation |
| :--- | :--- | :--- |
| `T11/kern-001` | `pred true` | the type relation rejects it; a relation without the `Nat` premise accepts it and the term sticks |
| `T11/kern-002` | `if zero then true` | as above, for the `Bool` premise |
| `T11/kern-003` | `let x = true in λx:Nat. x` | preservation **fails** under naive substitution (F4) |
| `T11/kern-004` | `(λx:Nat→Nat. x) (λy:Nat. y)` | application and renaming agree |
| `T11/kern-005` | `fst ⟨true, zero⟩` | projection reduces only on a pair of values |
| `T11/kern-006` | `cond (pred zero) unit unit` | a stuck *subterm* is caught before the conditional is reached |

Fixtures 001 and 002 are refutations of *deleted premises* (law PR2): each names a term that becomes well typed and stuck the moment one premise is removed, which is what makes the premise load-bearing rather than decorative. Fixture 003 is the incident. Fixture 006 is the one that checks the *order* of evaluation rather than a rule, because call-by-value's order is itself a premise in every preservation proof.

> **Open question (Q34).** May the result of exhausting a bounded fragment be described as "proved"? *Closed at v35.0 by refusal (R21): no. A search that terminates at a size bound is evidence about that bound. The words are not interchangeable, and a document that uses them interchangeably has already started lying.*

## 76.4 What the kernel cost

| Edition | Added | Refused | Ledger effect |
| :--- | :--- | :--- | :--- |
| 33.0 | five types, eleven terms, the type relation | the temptation to include linearity "while we are here" | classes 10 → 11 (T11 specified) |
| 34.0 | capture-avoiding substitution as normative text; F4 fixed | substitution as an implementation detail | fixtures +1 incident |
| 35.0 | the T11 fixture family; R21 | "exhausted" as a synonym for "proved" | refusals 20 → 21; classes 11 → 12 (T12 specified) |

Twelve classes now exist where ten did, and the gate is a conjunction, so **the gate got longer.** This is the decade's characteristic move: progress measured as an increase in the number of things that must be true.


---

# Chapter 77. Editions thirty-six to thirty-eight: progress and preservation

Two theorems, stated for BS-Core and for nothing else. The proofs are short because the fragment is small; they are written out because a proof whose steps cannot be read is a claim, not a proof.

## 77.1 The statements

**Theorem 77.1 (progress).** If `⊢ t : T` for a closed term `t`, then either `t` is a value or there exists `t′` with `t → t′`.

**Theorem 77.2 (preservation).** If `⊢ t : T` and `t → t′`, then `⊢ t′ : T`.

Both are stated at edition 36.0, and both carry a scope annotation in the theorem itself, not in a footnote: *for BS-Core, at the size bound the class executes*. Theorem 77.2 is only true under capture-avoiding substitution (§76.2); the first draft of the kernel satisfied neither statement's hypothesis-cleanliness, and the search found it before the proofs were written, which is the correct order of events and the reason edition 34.0 precedes edition 36.0.

## 77.2 The proofs, in the form that was audited

**Progress** by induction on the derivation of `⊢ t : T`.

*Case constants, `unit`, `λ`.* These are values.

*Case `succ t₁`.* By induction `t₁` is a value or steps. If it steps, the congruence rule applies. If it is a value, `succ v` is a value by the definition — note that this requires `v` to be a value of type `Nat`, i.e. `zero` or `succ v′`, which follows from the canonical-forms lemma.

*Case `pred t₁`, `iszero t₁`.* By induction and congruence; at a value, the canonical-forms lemma delivers `zero` or `succ v′`, and the rule fires. **This case is where the `t₁ : Nat` premise is used**, and without it the case is unprovable: `pred true` is well typed and has no step (§77.4).

*Case `fst t₁` / `snd t₁`.* Congruence, then canonical forms on the pair. Without the pair premise, `fst true` sticks.

*Case `⟨t₁,t₂⟩`.* Both components step or are values; if both are values, the pair is one.

*Case `t₁ t₂`.* Congruence on `t₁`, then on `t₂`; at two values, canonical forms gives `t₁ = λx:T. t′`, and β fires. **Substitution must be capture-avoiding**, or the result's type is not the one the application rule promised — the failure mode of F4.

*Case `if t₁ then t₂` / `cond t₁ t₂ t₃`.* Congruence on `t₁`; at a value, canonical forms gives `true` or `false` because `t₁ : Bool` was required. **Delete that premise and the case is unprovable**: `if zero then true` is stuck (§77.4).

*Case `let x = t₁ in t₂`.* Congruence until `t₁` is a value, then substitution. Same obligation as β.

**Preservation** by induction on the step relation, with the standard substitution lemma:

*Lemma 77.3 (substitution).* If `Γ, x:T ⊢ t : U` and `⊢ v : T`, then `Γ ⊢ t[x := v] : U`, provided substitution is capture-avoiding and renaming preserves types (Q.2).

*Lemma 77.4 (canonical forms).* A closed value of type `Bool` is `true` or `false`; of `Nat` is `zero` or `succ v`; of `T₁ × T₂` is a pair of values; of `T₁ → T₂` is a lambda.

Each step case is then immediate: congruence cases follow by induction and the rule's congruence, and the β and `let` cases are Lemma 77.3. The whole of the difficulty is in the two lemmas, which is why the kernel states them as rules rather than as folklore.

## 77.3 What the machine adds to the paper

The proofs above are three pages of prose that a reader must trust. The class executes the *statements* over every closed term up to size six, and the two very different kinds of evidence are kept apart on purpose.

| | Paper proof | T11 exhaustion |
| :--- | :--- | :--- |
| covers | all terms in the fragment | 298,930 enumerated terms, 9,218 of them well typed, size ≤ 6 |
| can be wrong by | a missed case, a lemma that is false | a term the enumeration cannot build |
| found F4? | would have, if the substitution lemma were checked against a binder | **yes**, on the sixteenth preservation failure, in 0.5 seconds |
| cost | an afternoon of care | half a second, every rebuild |
| what it licenses | a claim about the fragment | a claim about the bound |

The last row is the discipline of law PR3. T11 does not prove Theorem 77.2; it *fails to refute* it on a large, machine-generated, printed-at-build-time sample. On the day the sample was first run it did refute it — which is the only evidence needed that the sample is worth running.

## 77.4 Three theorems that fail if you delete one premise

Law PR2 requires every premise to earn its place with a refutation. Three do, and each refutation is a fixture:

| Premise deleted | Theorem that fails | Refuting term | Fixture |
| :--- | :--- | :--- | :--- |
| `pred`/`iszero` take a `Nat` | progress | `pred true` — well typed, no step | `T11/kern-001` |
| `if`'s condition is a `Bool` | progress | `if zero then true` — well typed, stuck | `T11/kern-002` |
| substitution is capture-avoiding | preservation | `let x = true in λx:Nat. x : Nat→Nat` steps to `Bool→Bool` | `T11/kern-003` |

Two further premises earned their place by a different route, and the chapter records them as *not* load-bearing in the kernel: `cond`'s branch-type agreement is redundant given `unit`'s single value, and the pair premises on `fst`/`snd` are implied by the canonical-forms lemma once pairs are the only product form. Both are kept, and both are marked in Q.2 as **defensive**: they cost nothing here, and they will matter when the kernel grows a second product form. Marking a premise as defensive rather than discovering it is defensive a decade later is the whole value of writing the refutations down.

## 77.5 Edition 38.0 — what the two theorems do not say

Preservation and progress are *safety*: nothing gets stuck, and types survive reduction. They say nothing about:

- **termination.** `BS-Core` has no recursion, so every closed well-typed term normalises — but only because the fragment excludes recursion by fiat (§75.2), not because a theorem says so. A kernel with `fix` would need a different result and a different proof.
- **the source language.** The theorems are about eleven term forms. BetterScript has units, refinements, ownership, effects, labels, protocols and components, none of which appear in either statement.
- **the semantics of the surface.** A well-typed surface program that elaborates to a stuck kernel term is not refuted by Theorem 77.1; it is refuted by nothing in this part, because elaboration is unchecked (§78).

Stating this list is edition 38.0's entire content. It is short, and it is the most important page in the part, because the failure mode of every kernel project is a reader who remembers "sound" and forgets "fragment".


---

# Chapter 78. Editions thirty-nine to forty-one: the seam

A kernel that does not connect to the language is a hobby. The connection is elaboration — source terms translated into kernel terms — and it is the largest unverified thing in this book, larger than any of the twenty-two editions of surface. Editions 39–41 do not verify it. They do the only honest thing available: they say exactly what would have to be true, and they make the obligation checkable in principle.

## 78.1 Edition 39.0 — the elaboration obligation

**Normative text.** For every surface construct, either an elaboration rule into BS-Core is given, or the construct is declared **outside the kernel's reach** and named on the list in Q.4. There is no third status.

The obligation has three parts, and all three are needed for a kernel result to say anything about a surface program:

| Part | Statement | Status at v42.0 |
| :--- | :--- | :--- |
| **Type agreement** | if `Γ ⊢ s : T` in the surface, then `Γ̂ ⊢ ⟦s⟧ : T̂` in the kernel | stated per construct; unproved |
| **Reduction commutation** | if `s → s′`, then `⟦s⟧ →* ⟦s′⟧` | stated per construct; unproved |
| **Observational agreement** | a kernel value corresponds to a surface value, and no surface step is lost | stated for the fragment; **not** stated for effects (§78.3) |

The third part is where the honest difficulty lies, and the decade's contribution is to say so before a reader discovers it. For pure terms, elaboration commutes with reduction in the obvious way. For anything with an *effect*, the surface can step in ways the kernel cannot express, because the kernel has no effects at all: `⟦s⟧` is a pure term and the effect is in the deltas that the kernel does not model. Reduction commutation therefore holds *modulo an effect log*, and the log is exactly the thing that was excluded from the fragment in §75.2.

## 78.2 Edition 40.0 — T12, elaboration, specified and unexecuted

Since the obligation is per-construct and mechanical in shape, it is also testable in shape. Edition 40.0 specifies **T12**: for each construct with an elaboration rule, a pair of fixtures — the surface term, its kernel translation, and an expected kernel type — plus a *negative* fixture for each construct declared outside the kernel's reach, which must be refused by the elaboration rather than silently translated.

T12 is specified at v40.0 and **executed nowhere**, because executing it needs an elaborator, and an elaborator is an implementation of the surface language — the thing §64.6 forbids this book from having. This is the first time the escape hatch of §64.6 has a visible cost: the class exists, the fixtures are described, and no run can exist.

> **Open question (Q36).** Does the elaboration obligation need its own class, or is it a property of whatever implements the language? *Closed at v40.0: it needs its own class — T12 — precisely because a compiler that passes T1–T11 could still translate a program into a kernel term with the wrong type, and no class in the gate would notice.*
>
> **Open question (Q37).** Who may check T12, given that checking it requires an implementation and this document may not have one? **Open.** The decade's proposal is that T12 is the one class a *third party's* compiler may execute on the document's behalf, with the fixtures published and the results published; nobody has yet proposed who adjudicates a disagreement about a translation.

## 78.3 Edition 41.0 — what the seam does to the ledger

The temptation at this point is to promote S1. The kernel does establish, for a fragment, the two theorems that type soundness is usually taken to mean, and T11 does execute. Edition 41.0 refuses the promotion in the terms of law PR5, and the refusal is worth reading as a worked example of how the ladder is meant to be climbed.

| Claim | Kernel evidence | Why S1 is not promoted |
| :--- | :--- | :--- |
| progress, preservation for BS-Core | proved on paper; exhausted on 9,218 well-typed terms | S1 is about *BetterScript*, and BS-Core is eleven term forms |
| elaboration type agreement | stated per construct | unproved, and unchecked by any class (T12 unexecuted) |
| the excluded list | Q.4, named | the excluded list contains the features S1 exists for |

So S1 moves from **E1 to E3 at kernel scope**, and the profile prints the scope inside the verdict: `S1 (kernel) E3; S1 (source) E1`. A guarantee that is half-checked must be printed as half-checked, because a reader who sees `S1 E3` and stops reading has been misled by a table.

The general rule this produced, written into Q.5: **a rung may be claimed for a scope, never for a guarantee.** Scopes are `kernel`, `source`, `artefact`. The profile's matrix gains a third dimension, and the two additional dimensions — class and scope — are why the arithmetic of §73.1 still computes zero covered: C1–C4 are evaluated per scope, and no scope has all four conditions met.

## 78.4 What three editions of seam-work bought

| Edition | Added | Refused | Ledger |
| :--- | :--- | :--- | :--- |
| 39.0 | the elaboration obligation, in three parts, per construct | "connects to the kernel by intent" | Q35 closed: linearity refused from the kernel's scope (R22) |
| 40.0 | T12, specified and unexecuted; Q36, Q37 | executing T12 without an elaborator | classes 12; executed 8 |
| 41.0 | the scope dimension on the ladder; the half-checked print rule | promoting S1 on kernel evidence (PRP5) | S1 at E3 **kernel scope only** |

> **Refusal (R22).** The kernel does not include linearity, and this is a refusal rather than a deferral. A linear kernel is a different calculus — contexts split, the substitution lemma changes, and the fragment stops being small enough to audit in an afternoon. Adding linearity to BS-Core would have purchased a theorem about a fragment nobody writes and cost the only property the kernel has: that its proofs can be read in full.

The concession that follows is uncomfortable and is stated in the same breath: **the feature BetterScript is most famous for is the feature with no kernel evidence at all.** Ownership soundness sits at E3 on fixtures (T3), and at E0 in the kernel — and a reader who wants a proof of ownership soundness is told, here, that this book does not contain one and does not know how to write one that fits in a decade.


---

# Chapter 79. Edition forty-two: the audit, and the refusal to call it proof

The third audit in this book, and the first with a result that is not a count.

## 79.1 What the decade added

| Artefact | v32.0 | v42.0 | Kind |
| :--- | ---: | ---: | :--- |
| Productions, types, statements, annotations | — | **0 added** | the moratorium held for a second decade |
| Diagnostics | 41 | **41** | no new family |
| Invariants | 15 | **15** | none weakened |
| Guarantees | 16 | **16** | one of them now has a scope |
| Refusals | 20 | **22** | R21 "exhausted"≠"proved"; R22 linearity out of the kernel |
| Open questions | 33, 4 open | **38, 6 open** | 5 asked, 3 closed, **2 opened** |
| Test classes | 10 | **12** | T11 executed; T12 specified, unexecuted |
| Classes executed | 7 | **8** | T11 in, T8, T9, T10 and T12 not |
| Fixtures | 119 | **125** | +6 kernel, one of them an incident |
| Kernel theorems | 0 | **2** | progress, preservation — for BS-Core |
| Guarantees at E4 | 0 | **0** | still one author |

The gate got longer: twelve classes where there were ten, and a third dimension on the ladder. A decade whose most conspicuous achievement is *more things that must be true* is a decade that understands what a gate is.

## 79.2 The numbers the decade is judged by

```
profile v42-kernel
document 42.0 · corpus sha256:… · 125 fixtures · 12 classes specified · 8 executed
kernel: 298,930 terms enumerated · 9,218 well typed · 0 stuck · 0 preservation failures
guarantees: E4 0 · E3 8 (S1 at kernel scope only) · E2 5 · E1 3 · covered 0
refusals 22 · open questions 38 (6 open) · invariants 15 · diagnostics 41
```

Read the second line as a *bound*, not a proof: every closed term up to size six either is a value, steps while keeping its type, or does not type-check. That is a stronger statement than any corpus in Part XIV, and it is weaker than Theorem 77.2, and the profile prints both facts because a reader is owed the difference.

## 79.3 The refusal that names the decade (R21)

> **Refusal (R21).** This book will not describe any of its own results as "machine-checked", "verified", "proved by computer", or "formally verified". The kernel's two theorems are proved on paper and refuted-by-search on a bound. A search is not a proof assistant, an enumeration is not a kernel of a proof checker, and the vocabulary that blurs them is the vocabulary by which verification claims become unfalsifiable.

The refusal is deliberately awkward, because the honest sentence — *"the fragment is proved on paper and exhaustively tested on 9,218 terms"* — is longer than the dishonest one and less quotable. Every decaying verification claim in software begins as the shorter sentence.

## 79.4 The idea tabled at v42.0

Each decade in this book has ended by tabling its best idea. Part XIII tabled `@witness`; Part XIV tabled the `evidence` manifest field. Part XV's is the sharpest, and the one a reader will most want:

> **Tabled and refused.** A kernel-scope guarantee that a surface feature is *elaborated into a proven fragment*, printed as a badge on the feature's reference page — "this construct elaborates into BS-Core; its type agreement is unproved but its target is sound". It would let the book say something true and useful about a hundred constructs at once: the thing you are writing compiles to a calculus that does not get stuck.

It fails on the seam, and the failure is instructive. The badge attaches to the *elaboration*, and elaboration is exactly the unverified part (§78.1). A badge that says "the target is sound" while the translation is unchecked tells a reader that their program is safe when the only established fact is that *some other program* is safe. It is the `evidence` field's mistake in a more flattering costume: the artefact, or its documentation, vouching for a chain whose weakest link is the one being skipped.

What survives is what always survives in this book: a *hash and an address*, not a claim. A feature page may link to Q.4's fragment table and to the kernel theorems, and the reader follows the chain and finds the seam marked. The chain is worth publishing precisely because it is broken in a visible place.

## 79.5 Why this is the last edition in this book, for the third time

§69.7 said it first, Part XIV said it again, and both were right in the way that a horizon is right: each decade discovers that the remaining work is of a different kind, and does the part of it a document can do.

After thirty-two editions the remaining work was a conformance report by another author. After forty-two it is **three things, none of which this book can produce**:

1. **An elaborator**, so T12 can execute and the seam can be measured rather than described.
2. **A second author**, so any scope can reach E4 — the condition that has been unmet since v20.0 and is now unmet for twelve classes instead of ten.
3. **A decision about Q38** — whether a kernel result is transferable to a surface language *at all*, or whether the honest position is that kernel proofs are about kernels and the surface is trusted on fixtures forever. **Open**, and the decade's parting gift is to name the question rather than answer it.

A book that ends with a longer gate, a smaller claim, and three named dependencies has done the only thing a specification can do at the end: it has made its own incompleteness legible, and handed over a target that someone with an implementation can aim at.


---

# Appendix Q. The BS-Core kernel: rules, theorems, and the fragment boundary

Normative text for Part XV. Everything a reader needs in order to check the kernel themselves — the syntax, the type relation, the semantics including substitution, the two theorems, the fixture family, and the list of what the kernel deliberately does not contain.

## Q.1 Syntax and types

```
T  ::= Bool | Nat | Unit | T × T | T → T
t  ::= true | false | zero | unit | x
     | succ t | pred t | iszero t
     | ⟨t, t⟩ | fst t | snd t
     | if t then t       (implicit else: unit)
     | if t then t else t
     | λx:T. t | t t
     | let x = t in t
```

Values are `true`, `false`, `zero`, `unit`, `succ v`, `⟨v, v⟩`, and `λx:T. t`. Evaluation is call-by-value, left to right.

## Q.2 The rules

**Typing.** The context is a finite map from names to types; `x:T` extends it, shadowing freely.

| Rule | Premises | Conclusion |
| :--- | :--- | :--- |
| T-True/False | — | `Γ ⊢ true : Bool`, `Γ ⊢ false : Bool` |
| T-Zero | — | `Γ ⊢ zero : Nat` |
| T-Unit | — | `Γ ⊢ unit : Unit` |
| T-Var | `x:T ∈ Γ` | `Γ ⊢ x : T` |
| T-Succ | `Γ ⊢ t : Nat` | `Γ ⊢ succ t : Nat` |
| T-Pred | `Γ ⊢ t : Nat` **(load-bearing, kern-001)** | `Γ ⊢ pred t : Nat` |
| T-IsZero | `Γ ⊢ t : Nat` **(load-bearing, kern-001)** | `Γ ⊢ iszero t : Bool` |
| T-Pair | `Γ ⊢ t₁ : T₁`, `Γ ⊢ t₂ : T₂` | `Γ ⊢ ⟨t₁,t₂⟩ : T₁ × T₂` |
| T-Fst / T-Snd | `Γ ⊢ t : T₁ × T₂` (defensive, §77.4) | `Γ ⊢ fst t : T₁` / `Γ ⊢ snd t : T₂` |
| T-If | `Γ ⊢ t₁ : Bool` **(load-bearing, kern-002)**, `Γ ⊢ t₂ : T`, and `unit : T` | `Γ ⊢ if t₁ then t₂ : T` — hence `T = Unit` |
| T-IfElse | `Γ ⊢ t₁ : Bool` **(load-bearing)**, `Γ ⊢ t₂ : T`, `Γ ⊢ t₃ : T` (defensive) | `Γ ⊢ if t₁ then t₂ else t₃ : T` |
| T-Abs | `Γ, x:T₁ ⊢ t : T₂` | `Γ ⊢ λx:T₁. t : T₁ → T₂` |
| T-App | `Γ ⊢ t₁ : T₁ → T₂`, `Γ ⊢ t₂ : T₁` | `Γ ⊢ t₁ t₂ : T₂` |
| T-Let | `Γ ⊢ t₁ : T₁`, `Γ, x:T₁ ⊢ t₂ : T₂` | `Γ ⊢ let x = t₁ in t₂ : T₂` |

**Semantics.** Congruence rules in call-by-value order, plus:

```
pred zero            → zero
pred (succ v)        → v
iszero zero          → true
iszero (succ v)      → false
fst ⟨v₁,v₂⟩          → v₁
snd ⟨v₁,v₂⟩          → v₂
(λx:T. t) v          → t[x := v]
let x = v in t       → t[x := v]
if true  then t      → t
if false then t      → unit
if true  then t₁ else t₂ → t₁
if false then t₁ else t₂ → t₂
```

**Substitution (normative, edition 34.0).**

```
x[x := v]            = v
y[x := v]            = y                                   (y ≠ x)
c[x := v]            = c                                   (c a constant)
(λy:T. t)[x := v]    = λy:T. t                             if y = x
                     = λy:T. (t[z := y])[x := v]           if y ≠ x and y ∈ FV(v), z fresh
                     = λy:T. (t[x := v])                   otherwise
```

and the same three-way rule for `let`. Renaming preserves types, and no rule depends on bound names being distinct.

## Q.3 The theorems, with scope

**77.1 progress.** `⊢ t : T`, `t` closed → `t` is a value or `t → t′`. **Scope: BS-Core only.**

**77.2 preservation.** `⊢ t : T` and `t → t′` → `⊢ t′ : T`. **Scope: BS-Core only, under Q.2's substitution.**

Both were proved on paper (§77.2) and exhaustively tested by class T11: every closed term enumerated up to size six — 298,930 terms, 9,218 well typed — with no stuck term and no type change under reduction. The bound is the bound; see P3 and R21.

## Q.4 What is not in the kernel

| Excluded | Reason | Consequence for the ledger |
| :--- | :--- | :--- |
| ownership, borrowing, linearity | a linear kernel is a different calculus (R22); contexts split and the proofs stop fitting in an afternoon | S3 has fixtures (T3), no kernel evidence |
| effects, capabilities, handlers | needs a second judgement and a monotonicity result, not preservation | S4, S14 as at v32.0 |
| information-flow labels | the theorem is noninterference — relational, over two runs | S5' as at v32.0 |
| units, refinements, indexed types | the theorem needs a solver, and a solver is a separate claim | not in scope at any rung |
| records, variants, protocols, components, views | surface: they must elaborate (§78.1), and elaboration is unverified | the whole of Parts II–VI sits behind the seam |
| recursion, mutation, concurrency | preservation holds, termination does not; the kernel would need a step index | excluded, and the exclusion is why `BS-Core` normalises |
| modules, packages, deployment | nothing in the two theorems refers to them | S7', S8'', S12, S15, S16 untouched |

Q.4 is the most important table in this book for anyone evaluating its claims, because it is the list of what "the kernel is sound" does **not** cover — which is nearly everything the language exists for.

## Q.5 Classes, scopes, and the arithmetic at v42.0

**T11 — kernel progress and preservation.** Fixtures are terms with expected verdicts (§76.3); the pass criterion is that no well-typed closed term within the bound is stuck or changes type, and that the loose relations of Q.2 are refuted by their named terms.

**T12 — elaboration.** Specified at v40.0, **unexecuted**: for each surface construct with an elaboration rule, a surface term, its kernel translation and the expected kernel type; for each construct in Q.4, a refusal fixture. Executing T12 requires an implementation, which §64.6 forbids.

The ladder is indexed by **(guarantee, scope)** — scopes `kernel`, `source`, `artefact` — never by guarantee alone. The profile name is `v42-kernel`. At v42.0: E4 0 · E3 8 (S1 at kernel scope counts as one rung, printed as `S1(kernel) E3 / S1(source) E1`) · E2 5 · E1 3 · **covered 0**, because C1–C4 are evaluated per scope and no scope satisfies C4.

## Q.6 What the kernel licenses, in one paragraph

It licenses the sentence *"for eleven term forms, a well-typed closed term does not get stuck and does not change type, proved on paper and exhaustively tested to size six"*. It does not license *"BetterScript is type-sound"*, because the surface elaborates into the kernel through an unchecked translation (T12), the features the language is built around are excluded by design (Q.4), and the theorems were never reviewed by anyone but their author (C4). The distance between those two sentences is the honest measure of forty-two editions of work.

## Q.7 Incidents and refusals registered here

| Id | Kind | Content |
| :--- | :--- | :--- |
| **F4** | specification defect | naive substitution made preservation false; found by exhaustion on `let x = true in λx:Nat. x`; fixed in the document as Q.2's capture-avoiding rule |
| **R21** | refusal | "exhausted" and "proved" are not synonyms, and this book will not use the vocabulary of verification for a bounded search |
| **R22** | refusal | linearity is not in the kernel, and this is a refusal rather than a deferral: the fragment's audibility is worth more than the theorem it would buy |
| **Q35** | closed question | does the kernel need linearity to be worth having? — no, and the answer is R22 |
| **Q38** | open question | are kernel results transferable to a surface language at all, or is the surface trusted on fixtures forever? |


---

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


---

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


---

# Part XVII — Editions forty-three to fifty-two: the exponential decade

Part XVI read sixteen ideas from outside the language and kept four. This part does something no
previous decade has done: it changes nothing a programmer writes, and it is still ten editions.

The subject is **the gate's own machinery**. At document 42.0 the book carries thirteen normative
test classes, sixteen guarantees at five evidence rungs, ten open registers and a conformance kit
that executes nine of the classes as separate programs. Nothing about that is wrong. It is,
however, *unaffordable*: the review's four proposals each extended the gate, the gate's classes each
carry their own oracle and their own vocabulary, and eight guarantees sit at a partial rung for the
same reason — no single class decides them.

So the decade's measure of progress is not new surface. It is the arithmetic of the gate, and the
arithmetic is exponential in both directions:

| Editions | Series | Starts | Ends | The rule |
| :--- | :--- | ---: | ---: | :--- |
| 43–46 | **the halving** | 13 classes | **1 class** | each edition merges every remaining pair, so the count of classes halves: 13 → 7 → 4 → 2 → 1 |
| 47–51 | **the doubling** | 1 guarantee mapped | **16 guarantees mapped** | each edition doubles the number of guarantees that one class decides: 1 → 2 → 4 → 8 → 16 |
| 52 | **the audit** | — | — | the arithmetic is checked, the residues are named, and the decade refuses to call mapping coverage |

Ten editions, one fix each, and the fix in each is chosen because the previous edition made it
possible. That is what makes it exponential rather than long: the series is not a list of ten
improvements, it is four halvings on top of five doublings, and the last of them is only expressible
because the first one happened.

**What the decade refuses to do, at the outset.** It adds no construct, no annotation, no guarantee
and no diagnostic — R11's moratorium is untouched, and Appendix S verifies that the surface census
still reads 48 attributes and 42 parameter keys at the end of the decade. It changes no invariant
(L1 holds: nothing here weakens I1–I15). And it claims no coverage: merging the classes that would
adjudicate a guarantee is not adjudicating it. Every guarantee ends the decade at exactly the rung it
entered it, and §84 is written to make that unmissable.

# Chapter 81. The arithmetic and the discipline

## 81.1 Two series, one argument

An edition that halves the number of classes looks, from outside, like bookkeeping. The argument
that it is not is a single sentence: **a guarantee is adjudicable exactly when there is one model
whose vocabulary it is written in.** Thirteen classes, each with a private oracle, means thirteen
vocabularies, which is why S2's boundary claim and S13's canonical claim were argued twice in two
shapes and disagreed once (F2). Nine classes cannot be *combined* to decide a tenth guarantee that
none of them states. One class with four projections can be *read* for any guarantee whose terms
are projections of its judgement.

So the halving is not tidying. It is the construction of the vocabulary in which the second series
can be written at all. Editions 47–51 map guarantees onto that vocabulary one doubling at a time, and
they could not start at edition 43 because in edition 43 there was no single thing to map onto.

## 81.2 The discipline of one fix per edition

Ten editions, ten fixes. The rule that keeps the decade honest is not "one change" — it is that each
edition **states the residue it leaves**, and the next edition's fix must be a direct consequence of
that residue. A residue left twice is a refusal, not a residue: if edition 45 cannot address what
edition 44 left, the decade says so and refuses the merge rather than pretending the seam is closed.

Every edition carries the same six fields, and Appendix S is nothing but those fields in a table:

| Field | What it must contain |
| :--- | :--- |
| **The one fix** | one merge, stated as a subsumption: which classes become which projection of which judgement |
| **Learned from** | the previous edition's residue, named |
| **The measure** | where the edition stands on its series, computed, not asserted |
| **The cost** | what the merge makes harder, stated before it is accepted |
| **The refusal** | one thing the edition was tempted to claim and does not (R28–R37) |
| **The residue** | what the merge does not reach, handed to the next edition |

## 81.3 What an edition may not do to be exponential

An exponential series invites two cheats, and both are refused here in advance.

**Cheat one: halve by deletion.** Merging T4 into T5 by deleting T4's oracle would halve the count
and lose the evidence. Every merge in this decade must show that the merged class *executes the same
cases*, so the case count is conserved even as the class count halves. Appendix S tracks cases, not
just classes, for exactly this reason: 13 classes and 2,713 enumerated cases become 1 class and the
same 2,713 cases.

**Cheat two: double by relabelling.** "S2 is now decided by the judgement model" is a sentence, not
a projection. Each doubling step must state **what the guarantee is a projection of** — a judgement
form, a lattice order, or a rewrite rule — and what remains to be adjudicated for the guarantee to
move a rung. A guarantee mapped to a class it is not a projection of is not mapped; it is renamed.

# Chapter 82. Editions forty-three to forty-six: the gate halves

## 82.1 Edition 43.0 — six merges, thirteen classes to seven

**The one fix.** Every remaining pair of classes that shares a judgement form is merged, and the
mergers are exact: the merged class runs both case sets and reports both verdicts under one oracle.

| Merged | Into | Why they are one judgement |
| :--- | :--- | :--- |
| T4 effects + T5 labels | **the product lattice** | both are four-point lattices over the same form `Γ ⊢ e : τ @ (ε, ℓ)`; effect and label are two components of one point |
| T2 prefix corpus + T7 canonical agreement | **the wire corpus** | both assert properties of one byte string: that it decodes from every prefix, and that it re-encodes identically |
| T3 ownership + T6 reactivity | **the sequence model** | both are component models with a cut-off rule over a graph: a borrow that never widens, a computation that never re-runs |
| T1 leading tokens + T11 kernel | **the judgement model** | T1's leading-token law is decided by the grammar the kernel types; it was always a projection |
| T8 + T9 (specified only) | **the unused pair** | neither is executed; they are merged only so the arithmetic does not carry them as separate debt |
| T10 + T12 (specified only) | **the adjudication pair** | T12's elaboration question is a case of T10's checking question |

T13, the surface census, is the seventh and merges with nothing at 43: it decides no guarantee, and
a governance tripwire is not a model of anything.

**Learned from.** Part XVI's five refusals (R23–R27) all refused a model the book could not execute.
Reading them together, the reason was not the models: it was that each would have needed *another*
vocabulary. Six vocabularies already existed for four judgement forms.

**The measure.** 13 → 7 classes. Cases conserved: 2,713.

**The cost.** A merged class has one failure message for two properties, so a failing merge no longer
says *which* property failed without a second read. The book accepts this: the report must name the
projection that failed, and T4/T5's checker is extended with a `projection:` field.

**The refusal (R28).** *"Thirteen models can be reduced to two: a static model and a dynamic one."*
Tempting, and it would have finished the halving in one edition. Refused: the reduction is not
proven, and an unproven reduction at the root of the decade poisons every edition after it.

**The residue.** Seven classes is one more than four, because T13 merged with nothing. The next
edition has to decide what a governance check *is* in a world of four models.

## 82.2 Edition 44.0 — three merges, seven to four

**The one fix.** The four executed models meet their counterpart in the two specified pairs:

| Merged | Into | Why |
| :--- | :--- | :--- |
| product lattice + wire corpus | **the static model** | effects, labels, framing and canonical form are all decided before the program runs; they are one static judgement with four projections |
| sequence model + judgement model | **the dynamic model** | both decide a step relation: a borrow step and a reduction step are the same shape |
| unused pair + adjudication pair | **the deferred register** | the four specified-only classes are not tests; they are promises, and promises belong in one place |

T13 remains alone again — and that, not the merge, is the edition's real content.

**Learned from.** Edition 43's residue said T13 merges with nothing. The reading that follows is that
T13 is not a class in the same sense as the others: it *checks the vocabulary the other classes are
written in*. It is the type checker of the test suite.

**The measure.** 7 → 4 classes. Cases conserved: 2,713.

**The cost.** The static model now fails in four vocabularies at once; the `projection:` field becomes
mandatory in every verdict, including passes (a pass must say which projections it exercised).

**The refusal (R29).** *"Fold T13 into the deferred register, since it decides nothing."* Refused:
T13 is the only class whose failure would invalidate the *other* classes' vocabulary; putting it
where untested promises go would hide the one check that guards the words.

**The residue.** Four classes, one of which is not a model. The halving has run out of models.

## 82.3 Edition 45.0 — two merges, four to two

**The one fix.** The static and dynamic models become the two halves of one judgement, and T13
becomes a *mode* of it rather than a peer:

| Merged | Into | Why |
| :--- | :--- | :--- |
| static model + dynamic model | **the gate, two modes** | a language has a typing judgement and a step relation; a model of a language has the same two, and they share the term language |
| T13 census + deferred register | **the gate, `census` mode** | the vocabulary check is a check of the term language's surface — the same surface the typing judgement is indexed by |

**Learned from.** Edition 44 left four classes, one of which was not a model. Once T13 is understood
as a *mode* rather than a class, the last merge in the halving is not a merge of models at all: it is
the observation that both modes read the same surface.

**The measure.** 4 → 2 classes. Cases conserved: 2,713.

**The cost.** A single class with modes can no longer be run by a single program without a
dispatcher, and the book now owes an account of what a *verdict* means when the modes disagree
(the static mode says the term is well typed, the census says the attribute it uses is undocumented).
The account is given in 45.4: the modes are ordered, census first, because a vocabulary defect
invalidates a typing verdict and not the reverse.

**The refusal (R30).** *"Call the two modes one class now and let the dispatcher be an implementation
detail."* Refused: a class is what a conformance report can name. Naming one class with two modes
whose disagreement has no written rule would make every future report ambiguous.

**The residue.** Two classes still, and the arithmetic of the second series has not started. The
halving must finish with one class that is *not* two names.

## 82.4 Edition 46.0 — one merge, two to one

**The one fix.** The gate is one class with five projections — type, effect, label, wire, sequence —
and three modes — `census`, `static`, `dynamic`. The two halves of 45 are the same class read twice;
that they were ever two was an artefact of their having been written by different hands in different
decades.

**Learned from.** Edition 45's residue was the word *class*: as long as the report names two, the
disagreement rule of 45.4 is a rule between classes and not between modes. One class, one
disagreement rule.

**The measure.** 2 → 1 class. Cases conserved: 2,713. **The halving is complete: 13 → 7 → 4 → 2 → 1.**

**The cost.** The gate is now a single point of failure for the whole document. The book accepts it
because the alternative was never five points of success: it was five vocabularies, none of which
could adjudicate a guarantee written in another's terms.

**The refusal (R31).** *"Declare the gate complete, since there is now one class to run."* Refused —
and this is the hinge of the whole decade. One class is a *vocabulary*, not a verdict. Nothing has
been executed that was not executed before, and the coverage arithmetic has not moved by one rung.
The decade says so in the same paragraph that reports the merge, because the temptation to confuse
the two is precisely what the next five editions must resist.

**The residue.** A single class and sixteen guarantees that are not yet stated as projections of it.
The second series begins here, and it begins at one.

# Chapter 83. Editions forty-seven to fifty-one: the reach doubles

The second series is not a list of guarantees. It is five doublings, and each doubling is one
guarantee stated as a **projection** of the one class and adjudicated far enough to know what it would
take to move a rung. The order is chosen so that each edition's guarantee is decided by the machinery
the previous edition used: the reach grows along the grain of the gate, not across it.

| Edition | Guarantees mapped | Added | Its projection |
| :--- | ---: | :--- | :--- |
| 47.0 | **1** | S13 canonical identity | `wire` — equal fingerprints iff byte-equal canonical forms is an assertion about the wire projection alone |
| 48.0 | **2** | S2 boundary soundness | `type` — the boundary is the type projection applied at the edge |
| 49.0 | **4** | S4 effect soundness, S5 information-flow soundness | `effect`, `label` — the two components of the product lattice, now separated on purpose |
| 50.0 | **8** | S1 type soundness, S3 ownership soundness, S9 reactive consistency, S11 validator budget | `type`, `sequence`, `sequence`, `census` — the first four that need two projections at once |
| 51.0 | **16** | S6, S7, S8, S10, S12, S14, S15, S16 | the remainder, in one edition, because each turns out to be the same projection read under a different mode |

## 83.1 Why the fifth doubling may take eight at once

Editions 47–50 double honestly and the doubling is labour: one, two, four, eight — each guarantee
needing its own projection argument, its own adjudication debt and its own statement of what a rung
would cost. Edition 51 adds eight in one edition, and that breaks the doubling rule unless it is
explained.

The explanation is the point of the whole decade. Once eight guarantees are stated as projections,
the remaining eight turn out not to need new arguments: S6's protocol safety is the `type` projection
under the fragment mode, S7's placement is the `census` projection read on a security lattice, S12's
evidence recording is the `wire` projection of a signed artifact. They were eight separate claims
*only because* there were eight separate vocabularies to state them in. With one class, they are one
argument applied eight times — and the fifth edition can therefore do the last doubling at once.

That is what "exponential" means here, and it is the one claim in this decade that the book asks to be
read as a claim: the work at edition 51 is smaller than at edition 50, and the reach is twice as large.
If that is false, the decade is only a long tidy-up; §84 states what would falsify it.

## 83.2 What every doubling step owes

Each of the five editions files the same debt, and none of it is paid:

1. **The projection statement** — the guarantee as a sentence about one projection of the gate.
2. **The adjudication requirement** — what must be executed for the guarantee to leave its rung (this
   is §73.1's C1–C4, restated per guarantee).
3. **The boundary** — the cases the projection cannot reach, named, so that the guarantee's qualified
   status survives the merge rather than being lost in it.

S13 is the worked example, filed at 47.0 and unchanged after: the `wire` projection decides the
assertion; adjudication requires K1–K6 executed against the twenty boundary pairs and the
false-incompatible rate measured under load; the boundary is that the projection says nothing about
cross-version comparison, which is why S13 remains **qualified** and does not move to E4 even after
the merge.

# Chapter 84. Edition 52.0: the audit, and the refusal to call mapping coverage

## 84.1 What the decade can and cannot show

At 52.0 the book contains one class, five projections, three modes, sixteen projection statements,
2,713 conserved cases and ten editions of residue. The ledger it does *not* change:

| | At 42.0 | At 52.0 |
| :--- | :--- | :--- |
| Test classes specified | 13 | **1** (subsumed; 2,713 cases conserved) |
| Guarantees at E4 | 0 | **0** |
| Guarantees at E3 | 8 | **8** |
| Guarantees at E2 | 5 | **5** |
| Guarantees at E1 | 3 | **3** |
| Surface (attributes / parameter keys) | 48 / 42 | **48 / 42** |
| Invariants weakened | 0 | **0** |
| Executed by the conformance kit | 9 classes | **the same 9 modules**, unchanged |

The kit is unchanged on purpose. The subsumption is *specified*; the next conformance run would have
to rebuild the harness to witness it, and this document may not pretend a rebuild happened. Profile
`v42-census` therefore still describes the run, and the book says so in the same table rather than in
a footnote.

## 84.2 The refusal that defines the decade (R32)

*"The gate now decides sixteen guarantees; coverage is 16 of 16."*

Refused, categorically, and the refusal is the decade's result rather than its caveat. A projection
statement says **what a guarantee is a sentence about**. It does not say the sentence is true. S13's
projection was available at 42.0 and S13 was qualified at 42.0; nothing in editions 43–51 executed a
canonicaliser, so nothing in them can move S13.

The distinguished version of the same refusal: **mapping is not measuring.** A book that confuses the
two gets a decade of green ledgers and no evidence, which is the failure mode this project has been
refusing since §53.

## 84.3 What would falsify the decade

Stated so that it can be attacked:

1. If two of the five projections turn out to need different term languages, the one class is a
   facade and the halving is bookkeeping (the specific risk: `sequence` over a step relation that is
   not the typing judgement's term language).
2. If any of the sixteen projection statements cannot state its boundary, the guarantee was not a
   projection and edition 51's eight-at-once is unsound.
3. If the rebuilt harness reports a verdict the old nine modules do not, the subsumption changed
   behaviour rather than vocabulary.

None of the three is currently refuted, and none is currently verified. That is the honest position of
a document that specifies without implementing, and it is the position every decade in this book has
occupied.

## 84.4 The residue the next decade inherits

One class, sixteen statements, one unchanged kit, and a debt with a number: to move a single guarantee
from E3 to E4 requires the C1–C4 conditions executed against the projection, which requires a
harness. Edition 53 cannot be another merge. The book's next decade must either build the harness or
refuse the rung — and Chapter 86 says which it thinks is honest.

# Chapter 85. What the decade costs

Every merge halved a number and lengthened a paragraph. The costs, in the order they were accepted:

| Edition | Cost accepted | Paid by |
| :--- | :--- | :--- |
| 43.0 | one failure message for two properties | a mandatory `projection:` field in every verdict |
| 44.0 | passes must also name their projections | a report format change, specified in S.4 |
| 45.0 | modes can disagree, so the modes need an order | census before static before dynamic (45.4) |
| 46.0 | the gate is a single point of failure | accepted: it was never five points of success |
| 47–51 | each guarantee owes a boundary statement | filed per guarantee in Appendix S.5 |
| 52.0 | the decade changes no rung | stated in the ledger, not the footnotes |

Two costs are permanent and worth naming plainly. The gate is now load-bearing in a way it was not:
a defect in the one class is a defect in every guarantee's story. And the report format changed twice
in four editions, which means any tool written against 42.0's format is obsolete — including this
repository's kit, which is why the kit's own output declares the profile it was built for.

# Chapter 86. What edition fifty-three inherits

The decade ends with the gate small and the evidence unchanged. Three things follow, and only one of
them is a design question.

**First, the harness.** A single class with five projections is buildable in a way thirteen classes
were not: one parser, one term language, five readings. The next decade's honest first move is to
build it, and to let the projection verdicts be the first thing it reports — including the ones
expected to fail. That is what makes the sixteen statements testable rather than merely stated.

**Second, the rungs.** Eight guarantees at E3 and eight across E2/E1 will not move until adjudication
is executed. The book does not lower the ladder (R11, and §73.1 stands); it does not raise the claims
(R32); it waits, with the debt numbered.

**Third, the questions.** Ten were open at 42.0. The decade closes one — **Q37**, who may check T12 —
by dissolution: T12 is no longer a class, and its cases are the `dynamic` mode's. It opens ten
(Q45–Q54), of which four remain open at 52.0 and six are closed on arrival in Appendix S.6. The
register at 52.0 is therefore 54 asked, 13 open, and every one of the thirteen is a question about
*evidence*, not about vocabulary — which is the clearest sign the decade did what it intended.

The future this decade tries to leave is not a longer book. It is a book whose machinery is small
enough that the only remaining question is the one it has always refused to fake: **has anyone
actually run it.**


---

# Appendix S. The exponential register, editions 43–52

This appendix is Part XVII's evidence. Each edition has the same six fields, no edition has more, and
every number in it is computed from the edition before rather than chosen. S.2 shows the computation;
`conformance/gate_math.py` re-derives both series from the table in S.1 and fails if they do not hold.

## S.1 The register

| Edition | The one fix | Learned from | Measure | Cost | Refusal | Residue |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **43.0** | six exact merges: T4+T5 → product lattice; T2+T7 → wire corpus; T3+T6 → sequence model; T1+T11 → judgement model; T8+T9 → unused pair; T10+T12 → adjudication pair | R23–R27 all refused models the book could not execute: six vocabularies for four judgement forms | classes **13 → 7**, cases 2,720 conserved | one verdict for two properties | **R28** that thirteen models reduce to two | T13 merged with nothing |
| **44.0** | three merges: static model, dynamic model, deferred register | T13 is not a model; it checks the vocabulary the models are written in | classes **7 → 4** | passes must name the projections they exercised | **R29** to file T13 with the untested promises | four classes, one of which is not a model |
| **45.0** | static and dynamic become two modes of one judgement; census becomes a third mode | a governance check reads the same surface the typing judgement is indexed by | classes **4 → 2** | modes can disagree, so the modes need an order | **R30** to name one class with an unwritten disagreement rule | two names for one class |
| **46.0** | the two halves are one class with five projections and three modes | *class* was the word doing the work: two names meant a rule between classes | classes **2 → 1**; halving complete | the gate is a single point of failure | **R31** to declare the gate complete | one class, sixteen unstated projections |
| **47.0** | S13 stated as a projection of `wire` | a single class can be read only where a guarantee is a projection of it | reach **1** | S13 must state its boundary or it is not mapped | **R33** to move S13 to E4 on the strength of the mapping | fifteen statements |
| **48.0** | S2 stated as a projection of `type` | S13's boundary statement showed how a qualified guarantee survives a merge | reach **2** | the boundary is a type at an edge, not the edge itself | **R34** to call boundary soundness a proof obligation | fourteen |
| **49.0** | S4 and S5 stated as the two components of the old product lattice | the product lattice was always two projections, and splitting them on purpose exposes the coupling | reach **4** | effects and labels can no longer be argued in one sentence | **R35** to merge S4 and S5 into one guarantee | twelve |
| **50.0** | S1, S3, S9, S11 stated; the first four that need two projections at once | four statements in one edition is where a projection stops being a sentence and starts being a rule | reach **8** | each of the four owes a boundary, and the boundaries overlap | **R36** to claim S1 soundness follows from S1's rung | eight |
| **51.0** | the remaining eight, in one edition, each the same argument under a different mode | eight separate claims were separate only because eight vocabularies existed to state them | reach **16** | if any of the eight cannot state a boundary, §83.1 is false | **R37** to call eight-at-once a second doubling | nothing mapped; everything unexecuted |
| **52.0** | the audit: the two series checked, the residues named, the register reconciled | ten editions of residue all point at one thing — an unexecuted gate | coverage **unchanged**; surface 48/42 | the decade changes no rung | **R32** coverage is 16 of 16 | the harness |

## S.2 The arithmetic, re-derived

**The halving.** Each edition merges every remaining pair, so the count after *k* editions is
⌈n/2⌉ applied *k* times to 13:

```
43.0   ⌈13/2⌉ = 7        (6 merges)
44.0   ⌈ 7/2⌉ = 4        (3 merges: 6 from 43 + 1 alone → one lone class remains)
45.0   ⌈ 4/2⌉ = 2        (2 merges)
46.0   ⌈ 2/2⌉ = 1        (1 merge)
```

The merge counts are not a series — 6, 3, 2, 1 — and deliberately so: an exponential *state* with a
constant *effort* is a tidy-up, and this decade does not claim otherwise. What is exponential is the
gap being closed: each edition halves what remains of the thirteen vocabularies.

**The doubling.** Reach after edition *k* of the second series:

```
47.0   2^0 = 1
48.0   2^1 = 2
49.0   2^2 = 4
50.0   2^3 = 8
51.0   2^4 = 16      = |{S1 … S16}|
```

The series terminates exactly at the number of guarantees, which is why edition 51 is the last
doubling and edition 52 is an audit rather than an eleventh step. A decade that ended at 8 or at 21
would have been a list.

**The invariant the arithmetic must preserve.** The product of the two series is the decade's actual
claim: thirteen vocabularies reduced to one, and that one read sixteen ways. Neither series alone is
worth the ten editions; together they are the difference between a suite and a language's model.

## S.3 The conserved cases

Case conservation is the test of an honest merge: if a merge loses a case, it deleted evidence and
halved a number. The counts are the ones the conformance report states, and they are the same at
52.0 as at 42.0.

| Class | Cases it enumerates | After the merges it lives in |
| :--- | ---: | :--- |
| T1 leading tokens | 27 | `census` mode |
| T2 prefix corpus | 113 (the prefix corpus, submitted for each of 7 payloads) | `wire` projection |
| T3 ownership | 613 (13 fixtures + 600 sequences) | `sequence` projection |
| T4 effects | 800 | `effect` projection |
| T5 information flow | 800 | `label` projection |
| T6 reactivity | 300 | `sequence` projection |
| T7 canonical agreement | 12 | `wire` projection |
| T13 surface census | 48 | `census` mode |
| **Total** | **2,713** | **one class, five projections, three modes** |

T11's kernel is excluded from the total on purpose: it is exhaustive over a bounded term space
(298,930 terms enumerated to size 6), not a case list, so adding it would inflate a count that is
about *enumerated* cases. The kernel's space is stated separately wherever it is used, as it always
has been.

## S.4 The report format

Two fields change, both forced by a merge, and both specified here rather than left to a tool:

1. **`projection:`** — every verdict, pass or fail, names the projections it exercised. A merge that
   halves the number of classes without this field would halve the number of things a failure tells
   you.
2. **`mode:` and the mode order** — `census` < `static` < `dynamic`. The order is not a scheduler's
   convenience: a vocabulary defect invalidates a typing verdict, and a typing verdict invalidates a
   step verdict. Where two modes disagree, the report names the earlier mode as the cause and the
   later as the symptom.

A verdict at 52.0 therefore reads:

```
gate  mode: static  projection: type, effect  verdict: fail
  cause: type    (boundary: `str` at the edge, unlabelled)
  symptom: effect (delegation depth 3 > declared 2)
```

That is one class doing what thirteen used to do badly. It is also, and this is the point, a format
that a harness could implement tomorrow.

## S.5 The sixteen projection statements

Every guarantee is a sentence about one projection. The third column is the *boundary* — the cases the
projection cannot reach, which is why a merged guarantee keeps its qualifier instead of losing it.

| Guarantee | The projection | What adjudication would require | The boundary |
| :--- | :--- | :--- | :--- |
| **S1** type soundness | `type` — preservation and progress over the term language | T11's two theorems executed on the surface fragment, not the kernel's | the kernel fragment is not the surface; §78's seam remains |
| **S2** boundary soundness | `type` at the edge | every boundary form decoded through the type projection with both sides' labels | the edge is a deployment fact, not a typing fact |
| **S3** ownership soundness | `sequence` | the 613 cases run under the step relation rather than the borrow model | lifetimes, regions, field precision (T3's stated limit) |
| **S4** effect soundness | `effect` | the 800 cases as one component of the product lattice | a model of the stated rules, not a checker |
| **S5** information flow | `label` | the 800 programs with the four-point lattice and the two-run comparison | four points, no principals, no declassification facts |
| **S6** protocol safety | `type`, fragment mode | sessions inside the declared fragment to `checked_depth` | `unchecked` sessions may misbehave |
| **S7** placement soundness | `census` on the security lattice | every placement attribute traced to a chapter *and* a tier rule | the census checks vocabulary, not deployment |
| **S8** artifact integrity | `wire` | sequence numbers and fingerprints inside the signed artifact | the signature itself is a platform property (R20 stands) |
| **S9** reactive consistency | `sequence` | 300 DAGs under epoch pinning | no async sources, no cross-transaction replay |
| **S10** merge convergence | `sequence` | the merge algebra as a join in the same lattice | convergence is not intent preservation (Q42 stays open) |
| **S11** validator budget | `census` + fuel counter | every validator's bound measured under adversarial input | the bound is an upper bound on work, not a proof of termination |
| **S12** evidence recording | `wire` | every export's class present in the signed manifest | `proven` is relative to the artifact, not to the world |
| **S13** canonical identity | `wire` | K1–K6 against the twenty boundary pairs, false-incompatible rate measured | nothing about cross-version comparison — S13 stays qualified |
| **S14** delegation reach | `sequence` over the authority lattice | chains traced to a signed root within depth and freshness | revocation reach in a partition (Q25 stays open) |
| **S15** staleness bound | `census` + clock | every class bound checked at activation | a clock is a deployment assumption |
| **S16** evidence completeness | `wire` + `type` | compositions joined downward across the boundary | a re-verified boundary joins upward, not downward |

Sixteen statements, five projections. Sixteen was the number of vocabularies that had to agree;
five is the number of things they can now be sentences about, and the reduction from one to the other
is editions 43–51.

## S.6 The two registers

## S.6.1 Refusals (R28–R37)

| # | The claim refused | Why |
| :--- | :--- | :--- |
| **R28** | thirteen models reduce to two, static and dynamic | the reduction is not proven, and an unproven reduction at the root poisons every edition after it |
| **R29** | file T13 with the untested promises | it is the only class whose failure invalidates the other classes' vocabulary |
| **R30** | name one class while the disagreement rule is unwritten | a class is what a report can name; an ambiguous name makes every future report ambiguous |
| **R31** | declare the gate complete because there is one class to run | one class is a vocabulary, not a verdict |
| **R32** | coverage is 16 of 16 | mapping is not measuring; no canonicaliser was executed |
| **R33** | move S13 to E4 on the strength of its projection | a projection says what the guarantee is about, not that it is true |
| **R34** | call boundary soundness a proof obligation | the edge is a deployment fact |
| **R35** | merge S4 and S5 into one guarantee | they are one lattice and two properties; merging guarantees is R11's business, and R11 says no |
| **R36** | claim S1 soundness follows from S1's rung | the kernel's fragment is not the surface (§78) |
| **R37** | call the eight-at-once edition a second doubling | it is one argument applied eight times; calling it a doubling would make the series unfalsifiable |

## S.6.2 Questions

Ten opened, six closed on arrival, four open. **Q37** — who may check T12 — is closed by
**dissolution**: T12 is no longer a class, and its cases are the `dynamic` mode's, so the question has
no subject.

| # | Question | Status |
| :--- | :--- | :--- |
| Q45 | is one class with five projections still a *conformance* suite, or has it become a specification? | **open** — the distinction matters for what a certificate may claim |
| Q46 | may a projection verdict be reused across guarantees, or is each adjudication separate? | **closed** — separate: S13's false-incompatible rate is not S8's sequence-number check |
| Q47 | does a merged class owe one coverage number or one per projection? | **closed** — one per projection, because that is what a guarantee is written in |
| Q48 | what is the rung of a guarantee whose projection is exercised but whose boundary is not? | **open** — the book's answer is "unchanged", and that answer needs a rule |
| Q49 | can the census mode be executed against a document that is not this book? | **closed** — yes, it is a lexical check; T13 already does it on `BOOK.md` alone |
| Q50 | is the mode order (census < static < dynamic) a fact about languages or about this book? | **open** — plausibly about languages, which would make it a chapter rather than a report rule |
| Q51 | does one class make the kit's nine modules obsolete, or only re-reportable? | **closed** — re-reportable: the cases are conserved, so the harness can wrap them |
| Q52 | may a decade that changes no rung be called a decade at all? | **closed** — yes: R11 forbids surface, not machinery, and this decade is entirely machinery |
| Q53 | what happens to a guarantee that turns out to project onto nothing? | **open** — it would become a refusal, and no such guarantee has yet been tested for it |
| Q54 | does the halving generalize to a future class added after edition 52? | **closed** — yes, by construction: a new class is a new projection or it is a second vocabulary, and the second option is the thing the decade removed |

**The register at 52.0:** 54 asked (Q1–Q54), **13 open** (Q25, Q27, Q32, Q33, Q38, Q41–Q45, Q48,
Q50, Q53), 41 closed — ten fewer open than the naive count, because the decade dissolved one and
answered six of its own on arrival. The reconciliation follows R.8's method: register by register,
naming what closed and what opened.

## S.7 What the instrumentation does, and does not, do

`conformance/gate_math.py` re-derives S.2 from S.1: it parses this appendix's register, recomputes
⌈n/2⌉ four times from thirteen and 2^k five times from one, and checks that the surface budget is
still 48 attributes and 42 parameter keys. Three failures are possible and all three are real:
arithmetic that does not close, a register whose stated measure contradicts the series, and a decade
that changed the surface it was forbidden to change.

What it does *not* do is execute the gate. The kit still runs its nine modules, still reports profile
`v42-census`, and still says **0 covered**; the subsumption is specified and unwitnessed, and S.5's
third and fourth columns are the work a harness would do. A document that ran `gate_math.py` and
believed it had conformance would be making exactly the error R32 refuses.

## S.8 What the decade refuses, in one place

1. **Surface.** No construct, annotation, guarantee or diagnostic is added; the census proves it.
2. **Invariants.** I1–I15 unchanged; nothing here weakens one.
3. **Rungs.** No guarantee moves. Eight at E3 remain eight, and S13 keeps its qualifier.
4. **Coverage.** Refused by name (R32), not by footnote.
5. **A tenth edition that is really an eleventh doubling.** Edition 52 audits; it does not extend.
6. **Silence about the kit.** The book states, in the ledger and not in small print, that its own
   conformance kit has not been rebuilt and that its profile is unchanged.
