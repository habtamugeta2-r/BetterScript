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

<!--FIGURE: placement | Figure 41.1 — Partitioning one source project into client, worker, edge and server artifacts. -->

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
