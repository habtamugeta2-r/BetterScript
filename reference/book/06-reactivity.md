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

<!--FIGURE: reactive | Figure 23.1 — Sources, derived values and observers across a transaction boundary. -->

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
