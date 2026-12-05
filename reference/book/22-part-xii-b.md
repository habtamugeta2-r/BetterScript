# Chapter 61. Editions four to six: the surface, the size, and canonical identity

The first three releases after edition 3 are about *ground*: the rule that keeps the surface from growing into ambiguity (v4.0), the type that lets cost be stated at all (v5.0), and the canonical form that makes identity checkable rather than asserted (v6.0). None of them adds a feature a programmer would ask for. All three are prerequisites for the last four releases, which is exactly the dependency the batching argument (§60.1) is supposed to expose.

## 61.1 Edition 4 — the lexical-orthogonality law

Chapter 53 lists twelve open questions and none of them is about syntax, which is why this release arrived from outside the register — from a review of the drafts that produced this book (`CORPUS-REVIEW.md`, proposal 1). The observation there was that the language had begun to acquire pairs of constructs distinguished only by a later token: `state … at tier` and `state … at device`, `@budget` and `@budget(size)`, `sync` and `sync durable`. Each pair is defensible alone. Together they mean that a reader cannot know what a declaration does until the end of a line, which is the clarity invariant 1 states and the layout rules in Chapter 5 were designed to protect.

**Decision.** Lexical orthogonality becomes a *law of the grammar*, not a style preference: **every construct is identified by its leading token pair, and the mapping from leading token pair to production is injective.** Where two constructs would share a leading pair, one is renamed, merged, or removed — never disambiguated by context, and never left to the reader's memory.

**Normative text.** Appendix A.11 states the rule and gives the leading-token table; each production carries its leading pair as an annotation in the grammar. A parser must be able to select the production from the first two tokens plus the enclosing context class (`declaration`, `statement`, `expression`, `annotation`). Context *classes* are four; within a class, the leading pair is unique.

*Amended at v22.0:* injectivity holds **between constructs**, and a declared precedence chain's members are one construct (A.8.1). The original wording — unique within a class, without that clause — was false for the expression class, because `unary`'s optional prefix makes six precedence levels share `-` and `not`. The first conformance run found it; Appendix O.7 records the amendment.

**Mechanism.** Two, and they are different kinds of thing:

1. *A generated table.* The leading-token table is derived from the grammar file by the toolchain and checked for injectivity at build time. A grammar edit that introduces a collision fails the grammar build, not the user's build — the rule is enforced where grammars are edited.
2. *A formatter that prints the discriminating token on the declaration line.* The canonical form puts `at tier` on the `state` line rather than at the end of a wrapped continuation, so a wrapped declaration cannot hide its kind.

The diagnostics that follow are new and cheap: `L-104` (leading token pair is ambiguous within a class — raised when the grammar file is edited), `L-105` (declaration whose discriminating token appears after a line break — a formatter error, never a user-facing one).

**Compatibility class: A.** Every edition-3 program remains valid. Two spellings are normalised by the formatter and nothing else changes.

**Cost note.** Compile time: nil at the user's build, since the table is generated from a grammar that is already parsed. Artifact size: nil. Diagnostics: two new codes, both toolchain-facing. The real cost is *design*: the language loses the ability to add a construct that is a variation of an existing one without giving it a name. That is the point — the `@budget` family in edition 10 is a single annotation with an argument rather than four annotations, and it is one annotation because this law existed when it was designed.

**Residual.** Orthogonality constrains *tokens*, not *meaning*. Two constructs with distinct leading pairs can still overlap semantically (`let mut` and `state` do, deliberately, Chapter 7 §7.3). The law cannot detect that, and the design record (Appendix L, D5) is the mechanism that covers it.

**What it closes.** Proposal 1 of the corpus review, which was deferred there as needing a fourth-edition decision. This is that decision, and it is the only one of the three deferred proposals that arrives in the first three releases; the other two are editions 11 and 11 (§63.2), because both need the artifact vocabulary that only arrives with the package.

## 61.2 Edition 5 — the `Size` index, and why cost needed a type

Edition 3's P12 bounds a validator's work with a declared budget and a fuel counter (guarantee S11). It works, and it left a hole that Q16 named: a budget that bounds work *proportional to input size* needs the size, and the size has to be in the type, or the bound is either wrong or vacuous. The refusal that follows from getting this wrong is well known from every decoder ever written: a length field read from the payload, trusted, and multiplied.

**Decision.** A boundary type may carry a **declared maximum size**, written as an index: `str<256>`, `Bytes<4096>`, `table<Block by id, max: 50000>`. The index is a compile-time constant, part of the structural description (Chapter 37), and therefore part of the contract fingerprint. Cost expressions may refer to it, and `@budget(size)` declares that a validator's work is a function of the declared size rather than a constant.

```bs
type Slug = str<64>

type ImportRequest = {
    slug: Slug,
    payload: Bytes<1048576>,
    entries: table<Entry by key, max: 20000>,
}

@budget(size: payload)
fn validate_import(req: ImportRequest) -> Result<Validated, ImportError>:
    # the static bound is 2·|payload| + 3·|entries| + 64 instructions,
    # computed from the declared maxima; the fuel counter at run time
    # may only be *lower* than the bound, never higher.
```

**Normative text.** Appendix A.11 adds the index production to the type grammar; Appendix C.2 adds `@budget(size)`. Three rules:

1. **A boundary type must be finitely sized.** Every type reachable from a boundary declaration has a declared maximum, either written or inherited from the product's `limits:` manifest block. A boundary type with no finite size is a compile error (`T-617`).
2. **A size is never read from the payload.** Decoding is bounded by the *declared* maximum, and a payload that declares or implies a larger one is rejected before allocation (`R5`).
3. **A cost expression is a polynomial over declared sizes with non-negative coefficients.** It is computed statically and attached to the generated validator; S11's fuel counter is derived from it rather than chosen by hand.

**Mechanism.** The compiler's size analysis (a fixpoint over the type graph, since a `table` of a `Bytes<4096>` is a product), the static cost algebra from P12, and the manifest `limits:` block that supplies the default for boundary types that do not declare their own.

**Compatibility class: A + M.** Source is compatible: an unannotated boundary type inherits the product default (`limits: default 1 MiB`), and `bs migrate --to edition 5` writes the inherited maxima into the source, listing every site it touched so a reviewer can raise the ones that carry larger payloads legitimately. Stored data is unaffected, because the size index is a *decoding* constraint, not a stored field. This is the release where the "one ladder" law (L3) first earns its keep: without the manifest default, the tool would have to guess a cap, and a guessed cap is a data-loss bug.

**Cost note.** Compile time: the size fixpoint is linear in the type graph and runs once per compilation unit; the estimate in Chapter 64 is a 2–4% increase on boundary-heavy modules and under 1% on the case study in Chapter 52. Artifact size: each generated validator grows by the bound computation, roughly 40 bytes per sized field. Runtime: allocation is bounded before it happens, which is a *saving* against the edition-3 behaviour on hostile input, and the reason to accept the annotation burden. Diagnostics: `T-617` (unbounded boundary type), `T-618` (cost expression refers to a size not in scope), `K-504` (declared size is below the observed maximum in the fixture corpus, a warning).

**Residual.** Declared sizes are *policy*, and a policy that is too small is a denial of service performed by the author on their own product. The tool reports the maximum observed in fixtures, and nothing can decide the right cap but the product. **R5** refuses the alternative — inferring the size from the payload — because that alternative is the vulnerability. Q21 stays open on the narrow question of what a decoder does when the actual size and the declared maximum disagree in the middle of a stream: refusal at the boundary is settled, but a partially-consumed stream has no obvious atomic answer.

## 61.3 Edition 6 — canonicalisation becomes normative

Chapter 37 computes compatibility from the pair of structural descriptions, and Part XI's P2 makes the description's hash the contract fingerprint. Both rest on an assumption nobody had specified: that two compilers describing the same type produce the same bytes. They will not. Field iteration order, unit rendering (`m/s` versus `m·s^-1`), whether a default is recorded as present, how a refinement's predicate is printed, how an empty row is spelled — six independent choices, each invisible in review, each capable of changing the fingerprint without changing the contract.

The consequence is not cosmetic. A fingerprint that differs for the same contract is a *false incompatible*, which refuses a deploy; a fingerprint that matches for two different contracts is a *false compatible*, which is corruption (Appendix L, D11). Q15 named the gap: the canonicalisation must be specified and versioned with the language.

**Decision.** The canonical form is normative, numbered, and shipped with the language: `canon_version: 3` in the manifest. Fingerprints are computed over the canonical form and over nothing else.

**Normative text.** The six rules K1–K6 below define the canonical-form function, and §63.2's matrix states which of them the artifact records. (A.11 records only that these are not productions; the rules themselves are here, because a canonicalisation rule is not grammar. The identifiers are written `K1`–`K7`, without a dot, to keep them distinct from Appendix K's sections `K.1`–`K.8`.)

| # | Rule | Why it is a rule and not a detail |
| :--- | :--- | :--- |
| K1 | Fields and variants ordered by code point; source order is not part of the description | moving a field is not a change (Ch. 37 already requires this) |
| K2 | Quantities normalised to base dimensions, with the display unit recorded in a separate, non-hashed slot | `m/s` and `m·s⁻¹` are one type; a changed display unit is a UI decision, not a contract change |
| K3 | An absent field with a default and an explicitly-defaulted field canonicalise identically | the wire cannot distinguish them (Ch. 37, §37.5) |
| K4 | Refinement predicates printed in the canonical AST form of §56.1's difference-logic fragment | the printed source text of a predicate is not a stable description |
| K5 | Principal and checkpoint encodings canonicalised to the *pinned* form, not the current one | a contract that names a principal must not change because the principal rotated (v7.0, §62.1) |
| K6 | Empty rows, empty sets and empty tables carry an explicit bottom marker | the empty-collection ambiguity is where four of the six bugs in the drafts began |
| K7 | **The encoding is normative** (see below) | K1–K6 say what is *normalised*; without K7 they do not say how it is *spelled*, and two implementers cannot produce the same bytes |

**K7 — the canonical encoding (amended at v22.0).** The canonical form is a UTF-8 string with no whitespace, no byte-order mark and no locale dependence:

```ebnf
canon        = record_c | quantity_c | uid_c | option_c | str_c | bytes_c
             | pinned_c | enum_c | row_c ;
record_c     = "record(" , name , "){" , { field_c } , "}" ;
field_c      = name , ":" , presence , ":" , default_c , ":" , canon ;
presence     = "required" | "optional" | "defaulted" ;
default_c    = "-" | canon ;                  (* a default is a value: normalised like one *)
quantity_c   = "quantity(" , dims , ";" , factor , ";" , shape , ")" ;
dims         = base , { "+" , base } , "/" , base , { "+" , base } ;   (* "1" if empty *)
factor       = ...,                          (* shortest round-tripping decimal, *)
                                             (* at most 12 significant digits,     *)
                                             (* no trailing zeros: 1, not 1.000000 *)
shape        = "scalar" | "vec2" | "vec3" | "vec4" ;
uid_c        = "uid(" , name , ")" ;
option_c     = "option(" , canon , ")" ;
str_c        = "str(" , [ refine_c ] , ")" ;
bytes_c      = "bytes(" , int , ")" ;
pinned_c     = "pinned(" , did , ";" , int , ")" ;
enum_c       = "enum[" , variant , { "|" , variant } , "]" ;
row_c        = "row[" , [ effect , { "|" , effect } ] , "]" | "row[⊥]" ;
```

Ordering is K1's (code points), so `record(Block){anchor:optional:-:option(uid(Block))id:required:-:uid(Block)…}` is the canonical spelling of the case study's `Block`, independent of the order the fields were written in.

Why this is an amendment and not a feature: S13 has always claimed that equal fingerprints imply byte-identical canonical forms. Until K7 there was no specification of those bytes, so the claim named an object that did not exist — a conformance run cannot pass a claim about bytes nobody defined. The first run against two implementations (Appendix O.7) produced twelve disagreements, every one of them a rendering choice, and under rule I4 the document was corrected rather than the implementations.

**Mechanism.** `bs fingerprint --explain` prints the canonical form, the hash, and the canon version, and refuses to compare across versions (`C-501`). The compiler emits the canonical form into the artifact, so a peer can re-derive it and compare locally without trusting the sender's digest. The gate is the conformance suite's cross-implementation case: two independent implementations must agree on the canonical form of every type in Appendix J.3's construct index — which is the first test in this book that cannot be satisfied by one compiler agreeing with itself.

**Guarantee S13 — Canonical identity.** *Two structural descriptions have equal fingerprints if and only if their canonical forms are byte-identical, and a fingerprint computed under one `canon_version` never compares equal to one computed under another.*

**Compatibility class: M.** Stored fingerprints from edition 5 are re-derived at first read; `bs migrate --to edition 6` recomputes them and reports every stored value whose contract changed *because the canonical form corrected a description it had previously rendered loosely* — a small set, and the only place in the ten releases where the tool's output is "these two things you believed compatible are not."

**Cost note.** Compile time: canonicalisation is per distinct type, cached by content; the appendix's rule set is cheap. Artifact size: the canonical form is emitted, roughly 4–9% of an artifact's metadata, which is the price of a peer being able to check rather than trust. Diagnostics: `C-501` (cross-version comparison), `C-502` (canonical form differs from the sender's digest — a security-relevant refusal, not a warning). Runtime: none after negotiation.

**Residual, and the reason Q19 opens.** Canonicalisation is over *descriptions*, not over behaviour. Two descriptions that differ in a way that cannot affect any compiled program — a redundant refinement that the solver already implies, two spellings of the same row — still hash differently, and the verdict is a false incompatible. The refusal **R6** is to hide this: there is no "close enough" mode, no fuzzy digest, no cross-canon comparison. Q19 records the real question: whether a *semantic* canonicalisation is decidable, and if it is not, whether the false-incompatible rate is low enough to live with. Part XI's P11 chose "narrow the claim and state the residual"; edition 6 does the same.

## 61.4 What these three releases cost together

The three migrations above share one property that matters more than any of them: **none requires a semantic decision from the programmer except the size caps.** The tool writes maxima, re-derives fingerprints, normalises spellings, and reports. The judgement calls — which payloads are legitimately large, which two fingerprints you are willing to be told are incompatible — arrive as diagnostics, and Appendix M's review checklist applies to them exactly as it applies to a proposal.

The compounding is visible in a small way here: L1 (leading-token injectivity) is what makes `str<256>` parseable as one construct rather than as a comparison; the `Size` index is what makes edition 10's `@budget(size)` statable; `canon_version` is what makes edition 11's package evidence checkable at all. Three releases, and each of the next three leans on two of them.
