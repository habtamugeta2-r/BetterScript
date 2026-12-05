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
