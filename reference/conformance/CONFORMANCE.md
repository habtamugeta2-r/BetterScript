# The conformance run

**Profile: `v42-census`.** 9 of the thirteen classes were run. **0 of the sixteen guarantees are covered, 8 are partial, 8 are uncovered** - and this report says so on its own first line, because Appendix O.5 point 13 makes a profile that hides its gaps a conformance failure (`P-120`).

What this is: eight classes executed - a static analysis of the grammar, a prefix corpus, a canonical-form differential, four *models* (ownership, effects, labels, reactivity) checked against the rules the book states, and a *kernel* (BS-Core) whose progress and preservation statements are exhausted over every closed term up to size six. What it is not: a conformance report for an implementation of BetterScript, because no implementation exists, clause I2 is still unmet for every class that needs two authors, and the kernel covers eleven term forms out of a language of sixty-nine chapters (Appendix Q.4).

Three profiles, one direction. `v20-partial`: three classes, 2 partial. `v32-fixtures`: seven classes, 7 partial - editions 23-25 made the fixtures normative, so models that used to be prose became checks. `v42-kernel`: eight classes, 8 partial - editions 33-42 added a proved-and-exhausted kernel fragment, which moved S1 to E3 *at kernel scope only*, because the seam between the kernel and the language is elaboration and elaboration is unchecked (T12 unexecuted). Not one guarantee has ever been covered, because coverage needs two independent authors and there is still one.

## Results

| Class | Verdict | Scope | Limit stated by the tool |
| :--- | :--- | :--- | :--- |
| T1 lexical / leading tokens | **PASS** | 27 leading pairs across annotation, declaration, expression | 8 alternatives unresolved and excluded |
| T2 prefix corpus | **PASS** | 7 payloads, 113 prefixes | one wire type; no multi-frame resynchronisation |
| T3 ownership | **PASS** | 13 fixtures, 600 random sequences, independent oracle | no lifetimes, no regions, no field precision |
| T4 effects and delegation | **PASS** | 6 laws, 800 cases; depth-by-addition model caught | a model of the stated rules, not a type checker |
| T5 information flow | **PASS** | 5 lattice laws, 800 programs, noninterference by two-run comparison | four-point lattice, no principals, no declassification facts |
| T6 reactivity | **PASS** | 300 random DAGs, ordering + cut-off; push scheduler glitches 47 times | no async sources, no cross-transaction replay |
| T7 canonical agreement | **PASS** | 12 fixtures, agreement + discrimination | both implementations by one author: I2 unmet |
| T13 surface census (governance) | **PASS** | 48 attributes, 42 parameter keys, every attribute traced | decides no guarantee: a tripwire on the vocabulary, not a test of the language |
| T11 kernel (progress, preservation) | **PASS** | 298930 terms enumerated to size 6, 9218 well typed; both theorems refutable by named terms | a fragment: no linearity, effects, labels, units, recursion; exhaustion is not proof (R21) |

## What the run found

| # | Finding | Amendment | Rule |
| :--- | :--- | :--- | :--- |
| F1 | the leading-token law was false for the expression class: every precedence level inherits unary's optional prefix, so six productions shared '-' and 'not' | A.8.1 declares the precedence chain; the law now reads 'injective between constructs, with a chain's members one construct' | I4 - the document was corrected, not the tool |
| F2 | the canonical encoding was never specified: K1-K6 said what is normalised, nothing said how it is spelled, so two implementations disagreed on all 12 fixtures | K7 added to section 61.3: a normative UTF-8 grammar, ordering, and factor format | I4 |
| F5 | twenty of forty-eight attributes in Appendix C.1 had no traceable chapter - nineteen rows cited nothing at all, and one row packed two attributes into a single cell - so traceability's claim of section-by-section coverage was false for two fifths of the language's vocabulary | each attribute now cites the chapter that defines it, chosen by evidence (mention count, excluding the ledger chapter) rather than by guess, and the merged row was split; the corrected count is the declared budget | I4 |
| F4 | naive substitution made preservation false: `let x = true in lam x:Nat. x` has type Nat->Nat and stepped to a term of type Bool->Bool; sixteen preservation failures, all of the same shape | Q.2 states capture-avoiding substitution as normative text, with the fresh-name rule and the type-preservation requirement on renaming; the term is fixture T11/kern-003 | I4 |
| H2 | the label checker re-initialised the control-context label on every recursive call, so it accepted exactly the implicit-flow programs the rule exists to reject; the first T5 report showed noninterference failures with no explanation | nothing - the environment label is threaded through the recursion now; the witness program is written down in t5_labels.implicit_flow_witness() so it cannot silently disappear again | n/a |
| H1 | the first T2 harness modelled the payload as a whole buffer rather than a frame in a stream, and produced four false failures (trailing bytes, refused-but-correct payloads) | nothing - the harness was wrong; recorded because a suite that blames the implementation for its own model is the failure mode that discredits conformance work | n/a |

The two specification findings were resolved by amending the **document** (A.8.1, K7) rather than the tools, which is what I4 requires and what a language document rarely survives. The two harness findings are recorded for the opposite reason: in both, the first report blamed the thing under test, and in both the model was at fault. That is the failure mode that discredits conformance work, and a suite that does not carry its own incidents is not evidence of anything.

## Coverage of the ledger

| Guarantee | Claim | Decided by | Status in this run |
| :--- | :--- | :--- | :--- |
| S1 | type soundness | T2, T10, T11 | **partial** — kernel scope only: progress and preservation for BS-Core, proved on paper and exhausted over 298,930 terms (9,218 well typed) to size six. The source scope is untouched: elaboration is unchecked (T12 unexecuted) and the features S1 exists for are outside the fragment (Q.4) |
| S2 | boundary soundness | T2 | **partial** — atomic decode tested on one wire type, 113 prefixes; the boundary surface is not covered |
| S3 | ownership soundness | T3 | **partial** — five ownership rules over 13 fixtures and 600 random operation sequences; no lifetimes, no regions, no field precision |
| S4 | effect soundness | T4 | **partial** — six algebraic laws over a capability model, 800 cases; a model of the stated rules, not a type checker |
| S5' | information-flow soundness | T5 | **partial** — four-point lattice, 800 programs, noninterference by two-run comparison; no principals, no declassification facts |
| S6' | protocol safety (declared fragment) | T7 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S7' | placement soundness | T9 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S8'' | package integrity | T9 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S9' | reactive consistency | T6 | **partial** — ordering and cut-off over 300 random DAGs; no async sources, no cross-transaction replay |
| S10 | merge convergence | T7 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S11 | cost soundness | T2 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S12 | verification attribution | T9 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S13 | canonical identity | T7 | **partial** — agreement and discrimination over 12 fixtures; clause I2 (clean-room) unmet, so this is self-consistency, not independence |
| S14 | delegation reach | T4 | **partial** — the depth-never-grows law is checked, and the model that composes depth by addition is caught; revocation is checked as a monotone reach |
| S15 | staleness bound | T9 | **uncovered** — the class was not run (or was run and did not exercise the claim) |
| S16 | evidence completeness | T9 | **uncovered** — the class was not run (or was run and did not exercise the claim) |

## What was tested, in full

- **T1**: the grammar of Appendices A.1–A.11 is parsed, the leading-token table is derived, and injectivity is checked per context class. 27 leading pairs; 2 plumbing productions skipped; 8 alternatives unresolvable by static analysis and excluded from the verdict.
- **T2**: seven payloads of one wire type, every prefix submitted (113 cases). The conforming decoder passes; the deliberately optimistic one is caught with a witness (`two_entries` prefix 4 returns one partial entry), which is how the corpus proves it has discriminating power.
- **T3**: thirteen fixtures the chapter argues from - move-then-use, two mutable borrows, move while borrowed, double drop, leak, self-move - plus 600 random operation sequences, each decided twice: by an incremental state machine and by an oracle that replays the whole history. 0 disagreements. A checker that permits use-after-move is caught on 2 fixtures.
- **T4**: six laws on the capability model - join laws, monotone attenuation, composition of successive attenuation (intersection, not union), delegation depth never growing, revocation dominating and staying stable, effect closure - over 800 cases. The model that composes delegation depth by addition is caught, which is the whole point: a law no plausible mistake can violate is not worth stating.
- **T5**: five lattice laws and 800 generated programs. Noninterference is checked the only way that means anything: two runs agreeing on public inputs and differing on secret inputs must agree on every public observation. 87 accepted programs, 0 noninterference failures. The witness program `if h { out = lo }` is written down, and the checker that ignores the control-context label leaks on it.
- **T6**: 300 random DAGs, each transaction compared against a full recompute in topological order, with cut-off verified as *reuse only when every dependency kept its value*. The push scheduler - recompute each node once, when first told a dependency changed - returns stale values in 47 of 300 trials.
- **T11**: BS-Core written twice over - as a type relation and as a call-by-value semantics - then *exhausted*: 298930 closed terms enumerated, 9218 well typed, none stuck, none changing type under reduction. Three premises earn their place by refutation (`pred true`, `if zero then true`, and the shadowing term that broke naive substitution). The loose relations are kept so the check is seen to fail.
- **T7**: twelve structural descriptions, four `same_as` pairs and four `differs_from` pairs. Agreement is checked between two implementations; discrimination is checked because a canonical function that maps everything to one value would otherwise pass agreement.

## What this run licenses

Nothing beyond the table above, and the table is careful about the difference between *checked* and *covered*. It does **not** establish S13: canonical identity needs cross-implementation agreement (T7 with I2 satisfied), and both implementations here are by one author, working from one amended appendix, on one corpus. It does not establish S2 either: one wire type and 113 prefixes is a demonstration of the method, not coverage of the boundary surface.

Nor do the four models establish S3, S4, S5' or S9'. Each is a model of the *rules the book states*, checked over generated cases - evidence about the text, not about a compiler. A model can be wrong in the same direction as the text it was written from, and this report has no way to detect that. That is what clause I2 exists for, and it is why the profile still reads zero covered.

The three things that would move the profile, in order of value: a second author for T7's implementation B (which alone converts self-consistency into independence); T8, T9 and T10 as executed classes rather than specified ones; and the remaining payload types for T2 from the case study's wire contracts. Editions 23-25 made the fixtures normative and bought four classes; the gate itself still needs a second reader.
