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
