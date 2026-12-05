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
