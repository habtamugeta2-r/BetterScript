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

<!--FIGURE: compat | Figure 37.1 — Connection-time negotiation, whose default verdict is refusal. -->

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
