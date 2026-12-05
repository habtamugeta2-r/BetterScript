# Chapter 67. Editions seventeen to nineteen: freshness, identity, and the boundary that can be re-verified

The middle of the second decade closes the three questions that came out of the *mechanisms* of editions 7–11 rather than out of their syntax. All three had the same shape: a guarantee that held in the happy case and had a hole where the network was. The releases below do not fill the holes. They make the holes the size the guarantee says they are, and in two cases they shrink what the language permits until the claim becomes true.

## 67.1 Edition 17 — Q22: revocation has a worst case, and it is arithmetic

**The question.** S14 says a capability in use traces to a signed root within depth and freshness. In a partition, a revocation cannot reach the client. So either S14 is false during partitions, or "freshness" means something checkable. Q22 asked how fast revocation must arrive, and whether the claim survives being offline.

**Why the obvious answer — a latency requirement — is not a guarantee.** "Revocations propagate within four hours" is a claim about a network, a queue and an on-call rota. It is not something an artifact can be checked against, so it is not a claim a language should make: it would join the long list of security claims that are true on the day they are written.

**Decision.** The claim is arithmetic, and it is the **expiry**, not the propagation, that bounds it.

> **The worst case is `window = revocation_bound + offline_max`, and no descriptor may be accepted whose `expires` is later than `now + window`.**

A revoked descriptor that no one can reach becomes unusable by its own expiry, because the expiry was required to be inside the window. Revocation therefore stays a *performance* mechanism — it stops use early — while **expiry is the guarantee**, and expiry is a number in a signed artifact that an activation verifier can check.

```text
offline_max: 72h          # policy key: the longest a client may run unreached
staleness:
    revocation: 4h
# ⇒ window = 76h; every descriptor's expires must be ≤ now + 76h (X-815)
```

**Normative text.** Appendix C.3 adds `offline_max`. Four rules:

1. **The window is computed at activation**, per descriptor, from the two declared bounds. A descriptor whose remaining validity exceeds the window is refused (`X-815`) — not warned about, refused, because accepting it is accepting an unbounded exposure.
2. **The window is checked with evidence.** Activation must be able to read the descriptor's `expires` and the product's bounds from signed material; if it cannot, a strict product refuses activation (`X-816`) rather than assuming either bound.
3. **Reissue cadence follows the window.** A vendor that wants a long `offline_max` must reissue descriptors more often; the cadence is the cost of the window, and it is stated in Appendix O.2's gate record rather than discovered in an incident.
4. **R15 — no inferred freshness.** Polling, observed traffic, cache hits and successful calls are not evidence that a revocation list was read. There is one source of freshness for revocation: a signed list, at a point in time, inside its bound.

**Mechanism.** The activation verifier, the two policy keys, and the descriptor's existing `expires` from edition 8. No new syntax; no new annotation.

**Cost note.** Operational, and it is large: `window` sets a reissue burden on every vendor with a capability, and `offline_max` sets how long a client may be left unpatched. The two knobs trade against each other, and the toolchain reports the product's *implied* reissue interval so the trade is visible (`K-506`, a warning when the implied interval is shorter than the observed one).

**Residual.** Expiry bounds exposure; it does not bound *harm*. A capability revoked for cause at hour 0 remains usable until `expires`, and if the window is 76 hours, that is 76 hours of a capability known to be wrong. The honest framing is that S14 during a partition is a claim about a budget, not about a moment — and a product that needs a smaller budget must pay for a shorter `offline_max`, which is a product decision the language can price but not make.

## 67.2 Edition 18 — Q23: an expired identity may refuse; it may not be ignored

**The question.** Edition 10 made staleness a policy per evidence class and allowed three behaviours — `refuse`, `read_only`, `degrade(feature)` — for every class. Q23 asked the governance question: for an **expired pin on a read**, which is correct, and who decides?

**What the previous release's option permitted, and why that is the bug.** With `degrade` available for `identity`, a product could respond to "this grant was signed by a key we last verified four days ago" by showing the data anyway and disabling an unrelated feature. That is not a degradation policy; it is a way to keep serving data under an evidence class whose bound was crossed, which is exactly what S15 forbids. The option was not a mistake of implementation; it was a mistake of the *shape* of the policy.

**Decision.** The identity class loses `degrade`. It keeps `refuse` and `read_only`, and a refusal that withholds data from its own subject carries a **notice obligation**.

```text
on_stale:
    identity:   read_only     # refuse | read_only only — degrade is a compile error
    revocation: refuse
    contract:   refuse
```

**Normative text.** Three rules and one refusal:

1. **`degrade` is unavailable for `identity`** (`T-641`, a compile error naming the removed option). This is a *restriction* released under G1b: it removes a policy possibility rather than adding one, and it is recorded as a refusal (**R16**) rather than as a feature.
2. **A withheld value is explained.** Whenever `read_only` or `refuse` withholds data from the data subject, the surface must present the attributed sentence — class, value, age, bound, and the obliged party from edition 15 — and a support path (`T-642` if no notice surface is declared). The reason a governance rule lives in the type system's vocabulary is that a refusal a user cannot understand is indistinguishable from a broken product.
3. **Who decides is the author, and the subject is owed the reason.** The policy is the author's; the notice is the subject's. Those are different rights and the design separates them instead of pretending a single toggle settles both.

**Mechanism.** The policy check, the notice-surface declaration, and the attribution string that edition 15 already produces. Diagnostics: `T-641`, `T-642`.

**Cost note.** Support load, and it is the honest cost of a refusal: every `Stale` identity event is a conversation with a user. The mitigation is not a smaller bound — it is the attribution sentence, which turns "your data is missing" into "this record's signer could not be verified since Tuesday; here is what to do".

**Residual, and the reason this is a refusal rather than a fix.** A notice can be dismissed, and a dismissed refusal is a refusal that has trained its user to ignore it. The design gives no dismiss affordance for a security-class notice and cannot prevent a product from wrapping one around it; Q23 is closed as a *governance rule*, and the enforcement of taste is outside the language.

## 67.3 Edition 19 — Q24(a): a composition can be re-verified at its boundary

**The question.** S16 says a composition's evidence class is the join of its members': one `assumed` initialiser poisons everything downstream of it. Q24(a) asked whether a composition can ever be **re-verified** rather than merely joined, since joining is pessimistic enough that teams respond by relabelling.

**Decision.** Re-verification is available **at the join boundary and nowhere else**. The boundary between two packages — the exported surface through which they meet, expressed as canonical forms — can be re-proved as a unit: the caller's obligations are discharged against the callee's guarantees, without re-verifying either interior.

```text
reverify: boundary        # policy key: none (default) | boundary
```

**Normative text.** Three rules:

1. **The cache key is canonical.** A re-verification result is keyed by `canonical(callee surface) × canonical(caller expectations) × evidence class of each side`, so it is valid exactly while S13's identity holds — the first release in the book that *depends* on S13 rather than merely using it.
2. **A miss is not an upgrade.** When the cache misses, the composition is joined conservatively as before (weakest member) and the miss is reported (`X-842`). Re-verification never happens implicitly at build time; it is an explicit step whose result is cached and signed.
3. **A non-canonical key is refused** (`X-843`): keying a re-verification on source text or on a pre-canonicalisation description would make the cache unsound in exactly the way R12 refuses to fix.

**Mechanism.** The re-verification step, the content-addressed cache (shared across CI, since it is keyed by canonical form), and the activation check. S16 is **qualified**: *compositions join downward, except across a re-verified boundary, where the boundary's own class applies and the interior classes are unchanged.*

**Cost note.** Verification work proportional to the boundary, not to either package: for the case study's service/client split, the measured shape is a few dozen obligations rather than the whole program. Cache storage is small and deduplicable. The cost that matters is comprehension: a reader inspecting a class must know whether it was joined or re-verified, so the manifest states which, per boundary.

**Residual.** The interior is untouched: re-verifying the boundary does not improve any claim about the callee's internals, and a product that needs the interior re-verified is asking for source access, which S16's model deliberately does not provide. That limit is written into the qualification rather than left for a reader to infer.

## 67.4 What these three cost, and the shape of the decade so far

| Release | Adds | Removes | Guarantee moved | Diagnostics |
| :--- | :--- | :--- | :--- | :--- |
| v17.0 | 1 policy key (`offline_max`) | any unbounded descriptor validity | S14 gains a computable worst case | `X-815`, `X-816`, `K-506` |
| v18.0 | 1 notice obligation | `on_stale.identity: degrade` (R16) | S15 becomes true where it was previously optional | `T-641`, `T-642` |
| v19.0 | 1 policy key (`reverify`) | implicit upgrade-by-cache | S16 **qualified** at re-verified boundaries | `X-842`, `X-843` |

Six releases in, the decade has added three policy keys, removed one policy option, closed four questions, added two qualifications, and grown the surface by exactly nothing. The next release is the one the whole part exists for, and it does not add anything either: it makes the guarantees *testable*, which is a different kind of change entirely.
