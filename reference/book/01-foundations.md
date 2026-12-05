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

<!--FIGURE: trust | Figure 4.1 — The four roles of the product model and the trust boundary between factory and device. -->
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
