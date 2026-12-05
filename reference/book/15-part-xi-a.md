# Part XI — The third edition: closing the open questions

*This part was written as a proposal; in document version 2.0 it is accepted for the third edition.* Everything before it documents BetterScript as the two published editions define it. What follows takes the twelve open questions collected in Chapter 53, §53.3, and closes them in the only form that counts for a language: normative text, an enforcement mechanism, a migration path, a cost note, and a statement of what the change does not fix.

**Where the normative text lives.** Part XI carries the argument; the constructs it defines are specified — and should be implemented from — in the appendices, indexed by Appendix M:

| What | Where |
| :--- | :--- |
| productions, keywords | Appendix A.10, B.1 |
| annotations | Appendix C |
| capability descriptors | Appendix D.2 |
| diagnostics (all families; the edition-3 additions in F.6) | Appendix F |
| the delta from edition 2, guarantee by guarantee | Appendix G.4 |
| the construct map | Appendix J.3 |

A proposal whose normative text exists only in prose is a proposal that will be implemented three ways. That is why the text below the argument is written as specification, and why this edition moved it into the appendices rather than leaving it here.

It is written in the book's own voice because that is the form a language proposal has to take to be reviewable. A reader who disagrees with a proposal should be able to point at the paragraph that is wrong, not at the paragraph that is vague.

---

# Chapter 54. How a language changes

## 54.1 The proposal form

A language accumulates features the way a city accumulates buildings: each one individually defensible, the sum eventually unliveable. The discipline that prevents this is not taste — taste does not survive a committee — but a *form*: every accepted change must arrive with the same six fields filled correctly, so that review is comparison rather than argument.

| Field | The question it answers | Failure if omitted |
| :--- | :--- | :--- |
| **Decision** | What is now true that was not true before? | the change is a preference, not a proposal |
| **Normative text** | What must an implementation do? | the feature is implemented differently in every compiler |
| **Mechanism** | What enforces it — a check, a runtime, a manifest? | the guarantee degrades to a convention |
| **Compatibility class** | Who must change their source, and when? | users discover the break at upgrade time |
| **Cost note** | What does it cost in compile time, artifact size, diagnostics, and runtime? | the feature is added to the language and paid for by every later feature |
| **Residual** | What does it *not* fix, and against which adversary? | the guarantee is believed beyond its reach — the failure mode Chapter 1 named |

The last two fields are the ones that get dropped in real language design, and they are the two that decide whether a design is still trustworthy after a decade. Chapter 53's risk register says as much: every language that has failed on security failed not by having no security model but by having one that its reviewers believed to be larger than it was.

## 54.2 The four compatibility classes

Every proposal is classified before it is argued. The classification is mechanical, which is the point: it must be possible for a tool to decide it, not for an advocate to assert it.

**A — Additive.** No edition-2 program changes meaning, and no edition-2 program that compiled stops compiling, except for *new* diagnostics in situations that were previously undefined or unsound. The test is a differential one: the edition-2 conformance corpus compiles under the new rules, and every program's observable trace is identical to its trace under the old rules. If a program in the corpus was relying on undefined behavior, its removal from the corpus is itself a documented act.

**M — Migration.** Some accepted programs require an annotation or a rewrite. The rewrite must be *total*: for every affected program the migration tool either produces a compiling program or a diagnostic that names the exact decision the programmer must make. A migration class change ships with the tool, a two-release window, and a flag that restores the old behaviour while marking the artifact `unverified` in its trust ledger (§59.3).

**E — Edition-breaking.** An accepted program's meaning changes. This may only happen in a new edition, and the proposal must name the invariant or rationale it replaces, not merely the syntax it changes. The invariants of Chapter 3 are permanent in the sense that they are not to be *weakened by exception*; they are not permanent in the sense of never being restated. A change that requires a restatement says so.

**R — Refused.** The question is answered with "no", in writing, with the reason, and it comes off the open list. A refusal is a result. It can be reopened with new evidence, which means: with a mechanism, a cost note, and a residual — the same six fields. "It would be nice" is not evidence.

> The failure mode this classification prevents is the *silent third class*: changes that are described as additive by their authors and experienced as migration by their users. A change is additive only if the differential test passes, and the differential test is run by the conformance suite (§53.6), not by the author.

## 54.3 The invariant review

§3.15 groups the fourteen invariants: the epistemic group (2, 5, 11, 12) is about what a program knows versus merely asserts; the authority group (3, 4, 6, 13, 14) is about who may do what, where; the interface group (1, 10) and the environmental group (7, 8, 9) stand around them. Every proposal in this part is reviewed against the group it touches, and the review is recorded:

| Proposal | Invariant touched | Effect |
| :--- | :--- | :--- |
| P1 tier-pinned epochs (Q1) | 8 distributed, 14 placement | clarifies 14; strengthens reactive consistency across tiers |
| P2 contract fingerprints (Q2) | 12 data contracts, 13 server production | mechanism for a rule that existed as prose |
| P3 difference-logic relations (Q3) | 2 one type system, 5 safe boundaries | enlarges the decidable fragment without weakening 2 |
| P4 integrity axis (Q4) | 6 privacy by construction | *adds* an axis; confidentiality unchanged |
| P5 capability descriptors (Q5) | 4 explicit effects and authority | extends the authority set without ambient grants |
| P6 key event logs (Q6) | 6 privacy, 11 honest guarantees | makes a claimed property (rotation) checkable |
| P7 sealed specialization (Q7) | 1 clarity, 11 honest guarantees | deferred: it cannot yet be made observationally invisible |
| P8 monotone aggregates (Q8) | 7 local-first, 8 distributed | bounds a maintenance problem the spec left open |
| P9 typed catalogues (Q9) | 1 clarity, 10 native web quality | removes two ambient defaults |
| P10 `@verify` and the trust ledger (Q10) | 11 honest guarantees | turns a per-module claim into a per-function record |
| P11 protocol fragments (Q11) | 8 distributed, 11 honest guarantees | *narrows* a claim to what is checked |
| P12 enforced validator cost (Q12) | 5 safe boundaries, 11 honest guarantees | turns reported cost into an enforced bound |

Two of these deserve emphasis before the detail. **P11 narrows a claim**, which is the direction reviews resist and should not: the specification currently implies that all session-typed protocols are deadlock-safe, and that is true only for the fragment that can actually be checked. And **P4 adds an axis rather than a level**, which is why it is possible without weakening anything: confidentiality is unchanged, and trustworthiness is a second dimension the existing lattice could not express.

## 54.4 The triage

<!--FIGURE: triage | Figure 54.1 — Triage of the twelve open questions: what ships additively, what needs a migration tool, what stays conditional, and what is refused. -->

Of the twelve questions in §53.3, ten are closed here: five additively, five by migration. One is closed in part (Q8, for monotone aggregates only, with the non-monotone case refused). One stays open deliberately (Q7), with the condition that would close it written down. Alongside them, three things are refused that were never on the list but would be proposed by anyone reading this part: an ambient capability grant, locale-implicit sorting, and arithmetic beyond difference logic.

That distribution is not an accident of the material. It reflects a general rule about mature languages: the cheap answers were taken long ago, so the remaining improvements are either small, or expensive, or refusals. A proposal programme that closes everything additively is not ambitious; it is avoiding the questions.

## 54.5 Two things this part will not do

**It will not add features to make the language feel larger.** Every proposal here closes a question the specification itself raised. None of them adds a construct for its own sake; where a new construct appears — a `@tier` annotation, a `catalogue` declaration, a `cost:` budget — it exists because without it the closure would be a convention rather than a check.

**It will not weaken a guarantee in order to simplify an implementation.** Where the current design overclaims, the proposal narrows the claim and says so in the guarantee ledger (§59.3). That is the opposite move from weakening the guarantee quietly, and it is the move §53.1 exists to make possible: a ledger can only be revised honestly if it is written down.

---

# Chapter 55. Authority: capabilities, identity, and integrity

Three of the twelve questions are about authority: how a platform introduces a resource class the language did not anticipate (Q5), how an identity survives the compromise of its key (Q6), and whether the information-flow lattice can distinguish "this came from an authenticated source" from "this came from a form" (Q4). They belong together because they share a failure mode: each is a place where a system *claims* authority or provenance it does not actually possess.

## 55.1 Capability opening (Q5)

### The question, restated

The capability set is closed: `Net`, `Storage`, `Clock`, `Random`, `Gpu`, `Npu`, `Identity`, `Clipboard`, `Notify`, and the rest of Appendix D. A closed set is a security property — every ambient power in the platform has a name, and the name is in the specification where a reviewer can find it. It is also a wall: a genuine new resource (a vendor peripheral, a payment terminal, a scientific instrument, a hardware security module) cannot be granted, so it must be smuggled behind `Net` or `Files`, where the authority it actually carries is invisible to the checker.

That smuggling is the problem to solve. The naive fix — let anyone declare a capability — re-creates ambient authority under a new name, because the declaration *is* the grant.

### The proposal

A capability nominal may be introduced only by a **capability descriptor**, a signed module distributed with the toolchain, and every descriptor must name where its authority comes from.

```bs
@capability Hsio
    scope: host "vendor.example.com/hsio-v2"
    grant_source: OsGrant(entitlement: "com.vendor.hsio")
    ops: [open, configure, close]
    attenuation: [rate, ttl, recipient]
    audit: grant, deny, revoke
```

The four normative rules:

1. **Only a descriptor may introduce a nominal.** Application modules MUST NOT declare a capability. They MAY declare a *facade* — an ordinary function that requires an existing capability — which is how a library wraps a device API without gaining the right to invent one.
2. **Every descriptor names a `grant_source`.** The permitted forms are `OsGrant(entitlement)`, `OperatorGrant(principal)` — an operator with a signed policy document — and `ProxyOf(existing_capability)`. There is no syntax for a capability with no source. This is the whole point: the language can express *narrowing an authority that already exists in the environment*, and cannot express *creating* one.
3. **Applications only narrow.** `attenuate` (Chapter 20) is unchanged; a facade may attenuate further, never widen. Monotonicity is checked exactly as it is for handlers.
4. **The artifact verifier checks the descriptor.** At verification time (Chapter 45), each capability nominal in a product's `requires:` set must resolve to a descriptor whose digest appears in the signed toolchain bundle. An unknown descriptor fails verification with `X-441`, and a product verified with `--allow-unsigned-capability` is recorded as `unverified` in its trust ledger — the artifact still runs, but no consumer can mistake it for a verified one.

### Why this does not re-create ambient authority

The dangerous version of this feature is a declaration that says "this capability exists"; the implementation then has to decide where its authority comes from, and the natural implementation is a global permission table — the exact structure capability systems exist to avoid. The proposal forecloses that by making the source *syntactic*. A descriptor cannot be written without naming an OS entitlement, an operator principal, or an existing capability. There is no default, no `ambient: true`, and no fallback when the source is unavailable: `grant_source` resolution failure is a typed error at first use, not silent elevation.

The second control is audit. Descriptor-driven grants are logged at grant, deny, and revoke with the source recorded, so the question "how did this process obtain authority over the instrument?" has an answer that does not require reading the application's source.

### Cost, and the residual

- **Compile time:** negligible; descriptor resolution is name resolution plus a digest lookup.
- **Diagnostics:** one new family, `C-3xx`; four conformance tests in the negative direction (declaration without source, application-declared nominal, `ProxyOf` chain that widens, revocation that strands a child).
- **Artifact size:** one descriptor digest per capability in the manifest, roughly 200 bytes.
- **Residual:** an operating-system entitlement that is granted too broadly re-creates ambient authority *below* the language. The language cannot fix that, and must not pretend to. What it can do is make the boundary visible: the descriptor is a signed statement of which entitlement the program is asking the platform for, and that statement is in the manifest where an infra reviewer can diff it.

***Open question* (new, Q13).** A descriptor is a trusted-input problem: whoever can sign descriptors can name capabilities. The signing authority for the toolchain bundle is therefore a single point of compromise for the whole capability model, and the specification does not yet say whether descriptors can be delegated to a vendor's own key while remaining revocable. The design intent is a two-level signature — toolchain root signs a vendor key, vendor signs descriptors, revocation list in the manifest — but that is one paragraph of intent, not a specification.

## 55.2 Identity that survives key compromise (Q6)

### The question, restated

Chapter 21 leaves open whether a `did` rotates with its key or is stable across rotation. Both designs are defensible and they are not compatible:

- **Per-key DIDs** make verification trivial — a signature verifies against the DID that signed it — and make identity unstable, so every stored reference to "the same party" breaks at rotation.
- **Per-principal stable DIDs** make references stable and require a key history, so verification now has to answer "which key was valid when this was signed?", which the current design has no mechanism for.

### The proposal: a key event log with pre-rotation

The identity is the genesis key's hash; the *current* key is whatever the log says it is.

```bs
did:bs:z6Mkf3…            # inception event hash — stable forever

KeyEvent =
    Inception { key: K0, next_commit: H(K1), nonce }
  | Rotate    { prior: Seq, reveal: K1, next_commit: H(K2), sigs: [K0, K1] }
  | Checkpoint{ prior: Seq, digest: H(0..prior), sigs: [Kn] }
  | Deactivate{ prior: Seq, sigs: [Kn] }
```

Four rules:

1. **Pre-rotation commitment is mandatory.** `Inception` commits to the hash of the *next* key before that key exists. A rotation reveals the committed key and commits to the following one. The consequence is the property that makes this design worth its cost: a compromised current key cannot forge future rotations, because it cannot produce the key that was committed to before the compromise. This is the pre-rotation construction from the key-event-log literature, and it is the single most valuable sentence in this section.
2. **Verification is against the log, not against the DID.** `verify(log, signature)` walks the chain from inception, checking each event's signatures and commitments. Resolution returns the latest event; historical resolution is `did_at(seq)`.
3. **Audit records pin a sequence number.** A record that says "operator X approved this" MUST store `(did, seq)`, typed as `Pinned<Principal>`, not a bare `did`. A bare DID in an audit record means "whoever holds that identity now", which is precisely the claim an auditor is not making.
4. **Chains are checkpointed and bounded.** Every 256 rotations a `Checkpoint` event commits to the log prefix, so verification from a trusted checkpoint is O(k) rather than O(n). A product manifest declares `max_events` (default 10 000); a chain exceeding it fails resolution with `I-207` rather than consuming unbounded work at a trust boundary — the same discipline §56.4 applies to validators.

### Migration

Per-key DIDs become inception events with `seq = 0`; the identity is derived from the existing key, so nothing is reissued. Audit records written before the change are rewritten by `bs migrate --identity` to `Pinned<Principal>` at the sequence they were written under, which the old per-key DID already encodes. The rewrite is total: every old record maps to exactly one pinned value.

The two-release window matters here more than elsewhere. During it, a bare `did` in an audit record is accepted with a warning and recorded as `unpinned` in the trust ledger, so a consumer can see that an observation was made under the old rule.

### Cost, and the residual

- **Verification cost:** O(events) since the last trusted checkpoint; with checkpoints, O(256) worst case, cached per DID.
- **Storage:** one log per principal, roughly 300 bytes per rotation plus signatures.
- **Residual:** compromise of *both* the current and the committed next key. Pre-rotation raises the bar from "steal one key" to "steal this key now, and also that key later, without the legitimate holder noticing a rotation they did not perform" — a much narrower window, and the checkpoint log makes attempted forgeries visible. The residual is not zero, and the guarantee ledger (§59.3) says so. And identity is not authorisation: a valid log proves control of a key, not that the holder should be allowed to do the thing they are asking to do.

## 55.3 Integrity as the second axis (Q4)

### The question, restated

The label lattice of Chapter 17 is one-dimensional: `Public < Internal < Secret`. It answers "who may see this?" and cannot answer "should I believe this?". Both questions are security-relevant, and conflating them produces the two classic errors:

- Treating *validated* data as *trusted* data. A value that passed a schema check is well-formed, not authentic; a value that came from an authenticated channel is authentic, not well-formed.
- Treating the *absence* of a secret as safety. A string from a form has no confidentiality problem and every integrity problem: it can carry markup, a bidi override, a path traversal, or a SQL fragment.

The specification notices the second problem and addresses it locally — `markup` requires a sanitizer, interpolation of `str` never produces markup (Chapter 32) — but the local rule does not generalise: every new sink re-derives it, and a sink that forgets is a vulnerability the type system does not catch.

### The proposal: a product lattice

A label is a pair `(C, I)`:

| Axis | Levels | Order | Question |
| :--- | :--- | :--- | :--- |
| Confidentiality `C` | `Public < Internal < Secret` | as today | who may see it? |
| Integrity `I` | `Untrusted < Validated < Trusted` | ascending trust | should I believe it? |

The flow rules are asymmetric on purpose, and the asymmetry is the content of the proposal:

- A **sink** declares what it requires: `C_req` (the most secret it may receive) and `I_req` (the least trustworthy it may receive).
- A value may flow to the sink iff `C_src ≤ C_req` **and** `I_src ≥ I_req`. Confidentiality is a ceiling; integrity is a floor.

Joining two values — arithmetic, concatenation, record construction, `if` merge — takes the **join** on confidentiality and the **meet** on integrity. This single rule is what makes the axis useful: concatenating a `Validated` template with an `Untrusted` field yields `Untrusted`, so a partially-trusted value cannot be laundered by composition. Today, both operands are `str` and the provenance is gone.

### Validation *is* promotion

The unification that makes this cheap to adopt: the language already has validators (Chapter 14) and refinements (Chapter 22), and a validator that proves a refinement is exactly the evidence that raises integrity. So:

```bs
type Email = str where matches(EMAIL_RE)

fn subscribe(raw: str<Untrusted>) -> Result<Subscriber, FormError>
    uses []
    # the boundary validator for Email promotes Untrusted → Validated
    let email: Email<Validated> = validate(raw)
```

No new machinery: the promotion is emitted wherever a boundary validation already is. Sanitizers are registered descriptors of the same shape as capability descriptors (§55.1) — a sanitizer is a *trusted module that claims to promote* — so an application cannot write `trust_me(x) -> str<Trusted>` and have it believed. `Trusted` is reserved for authenticated channels: a signature check, a capability-mediated read from a store the program itself wrote, or an explicit operator decision.

Declassification becomes directional, which is the change that makes audits meaningful:

```bs
declassify(patient_name, to: Public, reason: "billing letter", audit: log)   # C ↓
attest(sig_verified_blob, as: Trusted, evidence: "KMS sig, key 0x41", audit: log)  # I ↑
```

Both produce audit records; the records are different, because the questions differ. Today both are `declassify`, and a reviewer reading the log cannot tell a disclosure from an assertion.

### Why this closes a real class

The class it closes is *injection by omission*: a new sink is added (a raw HTML passthrough, a shell argument, a filename, a template string) and it does not re-derive the sanitizer rule, so untrusted data reaches it. With the axis, the sink declares `I_req: Validated`, and every path that does not pass a promotion is a compile error at the sink, not a vulnerability after review. The existing `markup` rule becomes a special case rather than the only case.

It also gives bidi and homograph handling a home: interpolating a `str<Untrusted>` into a bidi context must be wrapped in an isolate (Chapter 58), and the isolate insertion is an integrity rule, not a view-layer convention.

### Cost, migration, and residual

- **Cost:** the lattice doubles in size (six points instead of three); join/meet are two lattice operations instead of one. Type-checking time is within measurement noise on the corpus, but the label sets stored per binding roughly double, which matters for memory in the checker, not in artifacts.
- **Migration (M):** boundary `str` is now `Untrusted`, so existing code that passes boundary data to a `Validated` sink fails to compile. The rewrite is total — insert the sanitizer or validator the code was already calling, or add an explicit `attest` with evidence — and `--lenient-integrity` restores the old behaviour while marking the artifact `unverified`. This is the most disruptive proposal in this part, and the honest reason to accept it anyway is that the disruption is *the same work* a security review would demand, moved earlier and made mechanical.
- **Residual:** integrity is not correctness. A `Trusted` value can be wrong; an authenticated channel can carry a lie. The axis says where a value came from and what has been checked about it, nothing more. And side channels (§17.5) are untouched: this is a type system for data flow, not for timing.
- **Conformance:** promotion without a registered sanitizer → compile_fail; join of `Validated` and `Untrusted` used at a `Validated` sink → compile_fail; `declassify` on integrity (wrong direction) → compile_fail; a validator whose refinement fails at runtime → `Err`, no promotion, no partial value.

## 55.4 What authority gains

Taken together the three proposals do one thing rather than three: they make authority and provenance **syntactic**. A capability has a written source. An identity has a written history. Trust in a value has a written evidence trail. In each case the alternative — a permission table, a "the DID is the key", a sanitizer everyone remembers to call — is a structure whose correctness lives in reviewers' heads.

That is worth the migration cost, because the three failure modes it removes are the three that survive code review: the smuggled capability, the stale identity reference, and the sink that forgot.
