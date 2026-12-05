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

<!--FIGURE: pipeline | Figure 44.1 — The compiler pipeline as the specification's four logical phases, inside the production system. -->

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

<!--FIGURE: verify | Figure 45.1 — The ten-step activation path and its fail-closed fallback. -->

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
