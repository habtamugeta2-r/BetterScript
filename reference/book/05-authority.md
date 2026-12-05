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

<!--FIGURE: caps | Figure 20.1 — Handler trees, monotonic narrowing, revocation, and the handler kinds available uniformly. -->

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
