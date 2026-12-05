# Appendix O. The gate, the test classes, and the v22.0 profile

The machine-readable half of Part XIII: the gate clauses as an entry requirement, the ten release records, the ten test classes with their criteria, the witness formats, and the profile an implementation must satisfy to describe itself as v22.0.

## O.1 Gate clauses

Every release after edition 12 is admissible only with a complete gate record. Five clauses; a record missing any field fails the build (`P-119`).

| Clause | Field in the record | Admissible value |
| :--- | :--- | :--- |
| G1a | `adds_surface` | must be `none` — no construct, annotation, guarantee number or diagnostic family |
| G1b | `policy_keys` | keys, each marked `policy:` and accompanied by the product-level effect; a key that can change a program's meaning is a construct and is refused |
| G1c | `retires` / `closes` / `qualifies` | at least one non-empty |
| G1d | `test_obligation` | a class from T1–T10, the case added, and what a failing case looks like |
| G1e | `ledger_effect` | `none`, `qualify(S#)`, or `narrow(S#)`; `add(S#)` is inadmissible |

## O.2 Release records, editions 13–22

| Release | Retires | Closes | Qualifies | Policy keys | Test obligation | Diagnostics |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **v13.0** | — | — (procedure) | — | `gate:` record itself | T9: a package without a gate record is refused | `P-119` |
| **v14.0** | R12 (semantic canonicalisation) | Q19 | S13 | `incompat_budget:`, `contract_corpus:` | T7: rate measured over the corpus; a pair outside budget fails | `C-504`, `C-506` |
| **v15.0** | R13 (verifier retention) | Q20 | — | `retain:` | T9: a pin written without a retention commitment is refused | `X-823`, `X-824` |
| **v16.0** | R14 (lenient decode) | Q21 | — | — | T2: the prefix corpus; every prefix refused with a correct offset | `C-505` |
| **v17.0** | R15 (inferred freshness) | Q22 | — | `offline_max:` | T4: activation refuses a descriptor outside the window | `X-815`, `X-816`, `K-506` |
| **v18.0** | R16 (`degrade` for identity) | Q23 | — | — (a key removed) | T9: a `Stale` identity refusal without a notice surface fails | `T-641`, `T-642` |
| **v19.0** | implicit cache upgrade | Q24(a) | S16 | `reverify:` | T9: a cache hit keyed on a non-canonical surface is refused | `X-842`, `X-843` |
| **v20.0** | — | — | — | — | creates T1–T10, the negative corpus and the profiles | `P-120` |
| **v21.0** | — | Q24(b) — defined, unmet | — | — | T10: the oracle's outcomes and the clean-room clause I1–I4 | `X-850`, `X-851` |
| **v22.0** | R17 (`@witness`) | — | — | — | attaches the P13 record to the refusal register | — |

Seven policy keys appear across the decade (`gate`, `incompat_budget`, `contract_corpus`, `retain`, `offline_max`, `reverify`, and the removed `on_stale.identity: degrade`), taking the register from four to eleven — and ten of those eleven are declared *policy* under G1b, which is the distinction the whole gate rests on.

## O.3 The ten test classes

| Class | Suite name | Run by | Blocks |
| :--- | :--- | :--- | :--- |
| T1 | `lex` | parser + grammar table | any build whose leading-token table is not injective |
| T2 | `types` | checker, validators, decoder generator | any program accepted that the negative corpus rejects |
| T3 | `own` | borrow checker + exit-path analysis | any leak, alias or double-consume |
| T4 | `effects` | row inference + capability verifier | any capability not traced to a signed root |
| T5 | `flow` | information-flow checker | any sink above its label without a record |
| T6 | `react` | runtime commit discipline | any torn read, any missed recomputation |
| T7 | `dist` | CRDT + negotiation + canonical form | any divergence, any cross-version comparison, any canonical disagreement |
| T8 | `view` | accessibility + reconciliation + style order | any rule violation in the negative corpus |
| T9 | `product` | manifest, activation, staleness, evidence ledger | any unattributed refusal, any unledgered package |
| T10 | `meta` | interpreter vs compiler, step by step | any semantic disagreement on the corpus |

## O.4 Witness formats

A failure is useful only if it names its cause. Each class's witness is fixed, so a report can be read by someone who was not there.

| Class | Witness record |
| :--- | :--- |
| T1 | `span, expected_production, observed_pair` |
| T2 | `input_or_span, expected_code, observed, offset` |
| T3 | `path_trace, violated_binding` |
| T4 | `effect_row, transitive_witness, untraced_descriptor` |
| T5 | `sink_path, label_pair, missing_record_tier` |
| T6 | `pre_value, post_value, observer_invocation` |
| T7 | `delivery_order_or_two_canonical_forms, divergence_point` |
| T8 | `element_path, rule` |
| T9 | `manifest_or_ledger_excerpt, unattributed_refusal_text` |
| T10 | `program, interpreter_output, compiler_output, first_divergent_step` |

## O.5 The v22.0 conformance profile

N.5's eleven points still apply, and the decade adds three. An implementation describes itself as v22.0 only if all fourteen hold, and it must publish which classes it passes:

1–11. as N.5 (grammar injectivity; finite boundary types; canonical agreement and cross-version refusal; pinned principals; descriptor chains; tier declassification records; zero-default staleness; evidence ledger and join; the reconciliation audit; a total migration tool with the `C-503` exception; no surface beyond the register).
12. It publishes a conformance profile naming the T1–T10 classes it passes, and the guarantees each covers.
13. Every claim it makes is covered by a passing class, or is listed as uncovered (`P-120`).
14. For any profile claiming S1–S4, it passes T10 as well, with the oracle's specified authority (§69.1) — an implementation that passes T1–T9 and claims type soundness has claimed something its profile does not support.

## O.6 The decade's ledger in one table

| | v12.0 | v22.0 |
| :--- | :--- | :--- |
| surface (constructs + annotations) | 9 + 10 | 9 + 10 |
| guarantees | 16 | 16 (S13, S16 qualified; S14, S15 strengthened) |
| refusals | 11 | 17 |
| open questions | 24 (6 open) | 27 (3 open) |
| test classes | 0 | 10, with witnesses |
| negative corpus | — | 18 defect classes, §68.4 |
| profiles | — | `v12`, `v20`, `v20-partial` |
| diagnostics | 25 | 41, no new family |

That is what a decade of maintenance looks like when the surface is closed: nothing to show, and everything to check.

## O.7 The first conformance run, and the two amendments it produced

The first run of the apparatus in this appendix is not hypothetical: it exists in the repository as `conformance/`, it runs in under a second, and it produced two amendments to this specification. The run's own report is `conformance/CONFORMANCE.md`; this section records what it found, what was changed, and what it does *not* establish.

**What was run.** Three classes, at appendix level: **T1** (the leading-token table derived from A.1–A.11 and checked for injectivity), **T2** (a prefix corpus over one wire type, with a deliberately non-conforming decoder included to prove the corpus can fail), and **T7** (canonical agreement plus discrimination over twelve structural descriptions). Profile: **`v20-partial`** — **nothing covered, two claims partial (S2, S13), fourteen uncovered**, stated on the report's first line because O.5 point 13 requires it. The distinction between a class being *run* and a claim being *exercised* is kept in the report on purpose: S6′ and S10 are decided by T7, but no protocol was projected and no replica converged, so they are uncovered.

**F1 — the leading-token law was false.** The analysis found six expression productions sharing the leading pairs `-` and `not`, because `unary` carries an optional prefix and every level above it inherits it. The law as written at v4.0 ("within a class, the leading pair is unique") therefore had no true instance in the expression class. Under **I4** the document was corrected: **A.8.1** now declares the precedence chain normatively, and the law applies between *constructs*, with a chain's members counting as one. After the amendment the check passes with zero collisions — and the run keeps both reports (`t1_before_amendment.json`, `t1.json`), so the finding is auditable rather than asserted.

**F2 — the canonical encoding did not exist.** Two implementations of K1–K6, written from the rules, disagreed on **all twelve** fixtures. The cause was not a mistake in either: K1–K6 said what the description is *normalised* to and nothing said how it is *spelled*, so S13's claim that equal fingerprints imply byte-identical canonical forms referred to bytes nobody had specified. **K7** was added to §61.3 with a normative UTF-8 grammar, an ordering rule and a factor format; after it, both implementations agree on all twelve fixtures and still discriminate all four `differs_from` pairs. A canonical form that mapped everything to one digest would have passed agreement alone, which is why the corpus checks the negative direction too.

**H1 — the harness was wrong.** The first T2 run reported four failures against a correct decoder: the harness treated each payload as a whole buffer rather than a frame in a stream, so it demanded refusal for prefixes that contained a complete frame. Nothing was amended; the harness was fixed, and the incident is in the report because a conformance suite that blames the implementation for its own model is the failure mode that gets conformance work ignored.

| Amendment | Where | Trigger | Rule |
| :--- | :--- | :--- | :--- |
| A.8.1 precedence chain; the law restated between constructs | A.8.1, §61.1 | F1 | I4 |
| K7 canonical encoding | §61.3 | F2 | I4 |

**These are not an edition.** They carry no gate record (O.1), add no construct, annotation, guarantee or diagnostic family, and change no program: they make two existing claims say what they always meant. A conformance run that amends the document is I4 working; an edition that amends the document without a gate record would be R11 broken.

**What the run does not establish.** Nothing about S13, S2 or S1 in the strong sense. T7's two implementations are by one author, so clause I2 — the clean-room clause — is unmet and the run is *self-consistency*, not independence. T2 covers one wire type and 113 prefixes. T1 is a static analysis with eight alternatives it could not resolve and therefore excluded from its own verdict. The honest summary of the first run is: **the apparatus works, it found two real defects in the specification, and it has measured almost nothing.** That is exactly the state a conformance effort should be in after its first week, and saying so is the only way it gets to the second.

## O.8 Where the run goes next

Part XIV (editions 23–32) exists because of this appendix, and its Appendix P is the register of what came of it: the fixture and witness formats became normative at v23.0–v24.0, the corpus grew to 119 fixtures at v25.0, independence got an operational definition at v26.0, and coverage became an arithmetic at v29.0. The run recorded here is profile `v20-partial`, and it is *historical* in the sense of §73.2 — a claim about one tuple, one author, one afternoon. The current run, `v32-fixtures`, reports seven of ten classes executed and still zero guarantees covered. Part XV goes further and answers a different question: not whether the rules are exercised, but whether a fragment of them can be proved (Appendix Q). The class list this appendix fixed at ten is now twelve.
