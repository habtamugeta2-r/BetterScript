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
