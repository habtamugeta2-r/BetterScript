# Part XIII — Editions thirteen through twenty-two: the second decade, under the gate

*In document version 22.0 this part is specification.*

The instruction behind Part XII was to jump ten editions. This part continues for another ten — and it cannot be written the same way, because the language it inherits contains a refusal that forbids exactly that.

**R11 — the moratorium — says: within this book, the surface does not grow further.** No construct, annotation, guarantee or diagnostic family after edition 12. It carries an exit condition (Chapter 63 §63.3, Q24(b)): the surface may be reopened by evidence that (i) a v12.0 conformance suite exists and passes for two independent implementations, (ii) Q19, Q21, Q23 and Q24 are closed or refused with reasons, and (iii) an addition names the guarantee it strengthens and the refusal it retires.

Condition (i) cannot hold. There is no implementation of BetterScript at all, let alone two independent ones, and this book says so in three places. So a second decade of *features* would be a document breaking its own promise, and the honest options are two: stop, or find the work that a moratorium leaves open.

This part takes the second option, and the result is a decade that looks nothing like the first. **Editions 13–22 add no construct, no annotation, no guarantee and no diagnostic family. They add obligations, tests, refusals and qualifications** — the apparatus that would let anyone, eventually, decide whether v12.0 is true. That is not a technicality about wording: §60.4 already argued that what compounds is checkability, and this is the decade in which the argument is spent rather than repeated.

| What the decade changed | v12.0 | v22.0 |
| :--- | :--- | :--- |
| constructs, annotations, guarantees, diagnostic families | 9 / 10 / 16 / 0 new | **9 / 10 / 16 / 0 new** |
| guarantees *qualified* | 0 | **2** (S13 with a declared budget, S16 with a re-verification path) |
| refusals on record | 11 | **17** (R12–R17) |
| open questions | 24 (6 open) | **27** (6 closed, 3 opened) |
| normative test classes | 0 | **10** (T1–T10) |
| diagnostics | 25 in the first decade | **+16, no new family** |
| policy keys | 4 | **11** |

**Where the normative text lives.**

| What | Where |
| :--- | :--- |
| the gate, clause by clause | §65.2; Appendix O.1 |
| the release register for editions 13–22 | Appendix O.2 |
| the ten test classes and their pass criteria | Appendix O.3 |
| the negative corpus (18 defect classes → tests) | Appendix O.4, §68.4 |
| the differential oracle, specified | §69.1 |
| the decade's ledger | §69.5 |
| the delta from edition 12 | Appendix G.6 |
| policy keys added | Appendix C.3 |
| diagnostics added | Appendix F.8 |

---

# Chapter 65. The gate: what a moratorium actually permits

## 65.1 Reading R11 precisely, without looking for a way around it

A moratorium written loosely is a moratorium that gets circumvented by the first person who reads it with a lawyer's eye. So the first act of this decade is to read R11 exactly, say what it forbids in operational terms, and accept the constraints that follow even where they are inconvenient.

R11 forbids, after edition 12: **constructs** (new syntax a programmer writes), **annotations** (new attributes), **guarantees** (new numbered claims S17+), and **diagnostic families** (new letter classes). It does not forbid, and could not coherently forbid:

- **diagnostic codes** inside existing families, because a code reports a check that already exists, and refusing to name a check does not make it weaker;
- **policy keys** — declarations of a *deployment's* stance, not of a program's meaning — because D15 already separates the two: "formatter, lints, strictness and resolution are not configurable; *policy* (security profiles, unit registries, feature flags) is." A product declaring how much canonicalisation drift it will tolerate changes what its *build* claims, not what its *source* means;
- **refusals**, which remove possibility;
- **qualifications** of existing guarantees, which make the ledger smaller and truer;
- **test obligations**, which are the thing the whole book has been asking for since §53.5 ("a conformance suite as the spec").

The gate is the mechanism that keeps those five permissions from becoming a back door. It is not a promise of good behaviour; it is a **record** that makes bad behaviour visible.

## 65.2 The gate, clause by clause

Every release in this part carries a **gate record** in the manifest: a five-field block that states what the release did, which permission it used, what it retired, what it closed, and what test obligation it created. A release without a complete record fails the build (`P-119`).

| Clause | Rule | What it prevents |
| :--- | :--- | :--- |
| **G1a** | No construct, annotation, guarantee number or diagnostic family. | the obvious circumvention: a feature that does not call itself one |
| **G1b** | Policy keys are permitted, and must be marked `policy:` in the register, with the product-level effect stated. A key that can change a program's meaning is a construct and is refused. | "configuration" used as a synonym for semantics — the way type checkers acquire `--unsafe` |
| **G1c** | Every release must retire a refusal, close an open question, or qualify a guarantee. A release that does none of the three is not a release. | accumulation dressed as maintenance; this is L4's mirror image |
| **G1d** | Every release must publish the test obligation it creates: which of T1–T10 gains a case, and what a failing case looks like. | a change whose correctness cannot be tested — the failure mode §53.5 names as the reason prose drifts |
| **G1e** | A release may narrow or qualify a guarantee. It may not add one, and it may not leave a guarantee marked `proven` when the release's own evidence reduces it. | the ledger growing by keeping old claims and adding new ones |

G1b is the clause that does the work, and the decade tests it twice: `incompat_budget` (v14.0) is permitted because it declares how much *fingerprint* drift a release will accept, and `on_stale` gains a restriction (v18.0) rather than an option, because an option there would let an operator change what a *program* does with a stale credential. One policy key in, one policy option out — which is the shape L4 asked for, arrived at without adding anything.

## 65.3 What the second decade is for

The first decade turned assumptions into checks. It left, by its own accounting, six questions with routes and no answers, and — more importantly — no way to tell whether any of its sixteen guarantees were true. A guarantee with no test is a claim with no adversary, and §53.1 said as much: each guarantee "is *checkable* by a conformance suite", and the suite did not exist.

So the second decade has one purpose: **make the ledger decidable**. Its releases are therefore not features but closures, refusals, test classes and one oracle. At the end of it, a reader should be able to ask "is S13 true?" and get, instead of a paragraph, a test class, a pass criterion, a corpus, and a named thing that would count as a failure.

That is a strange thing to call an upgrade. It is the only upgrade the document's own rules leave available, and — this is the part worth noticing — it is also the upgrade a language at this stage needs more than any feature. A design with forty constructs and no conformance suite is a design nobody can implement twice; a design with nine and ten test classes is one that a second implementer can be held to.

## 65.4 The decade at a glance

| Release | Theme | Permission used | What it closes |
| :--- | :--- | :--- | :--- |
| **v13.0** | The gate | policy | nothing; it makes the rest auditable |
| **v14.0** | Semantic canonicalisation refused | refusal | Q19 |
| **v15.0** | Proof retention is the writer's obligation | refusal + policy | Q20 |
| **v16.0** | A bounded decode is atomic | refusal | Q21 |
| **v17.0** | Revocation has a worst case, and it is computed | policy + code | Q22 |
| **v18.0** | An expired identity may refuse; it may not be ignored | refusal | Q23 |
| **v19.0** | Composition can be re-verified, not only joined | policy + code | Q24(a) |
| **v20.0** | The conformance suite becomes normative | test obligation | — (creates T1–T10) |
| **v21.0** | The oracle is specified, and its authority is limited | test obligation | — (defines the exit condition's terms) |
| **v22.0** | The gate is exercised | refusal | the decade's own best proposal |

Six questions closed, one exit condition *defined but not met*, ten test classes, six refusals, two qualifications, no surface. Appendix O.2 is the register with every gate record in full.
