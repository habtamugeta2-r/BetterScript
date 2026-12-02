# BetterScript — the audit record

**How to read this file.** It is a log, not a summary: each section records the state of the document *at the time it was written*, and later sections do not rewrite earlier ones. §1 audits document v2.0 and its numbers are v2.0's numbers; §14 audits the completeness of the site and the figures and describes document v42.0. For the current state, read `README.md` — its headline and build rows are regenerated from the sources by `conformance/figures.py`, so they cannot drift.

**Scope of §1 (document v2.0).** One complete pass over all 20 source files (59 chapters, 11 parts, 13 appendices, ~92,600 words), looking for three classes of defect: things that are *wrong* (broken tables, dangling cross-references, colliding identifiers), things that are *inconsistent* (a rule with two names, a claim with two versions), and things that were *left undone* when Part XI was added as a proposal.

**Result.** 13 findings, all closed. The document is now version **2.0**: the third edition stopped being a proposal and became part of the specified language, with normative text in the appendices rather than only in prose.

---

## 1. Method

An audit that is only reading is an audit of whatever the reader happened to notice. This one was mechanical first, editorial second.

| Check | What it looks for |
| :--- | :--- |
| Structure | chapters 1–59 present, no gaps, no duplicates; parts I–XI; appendices A–M |
| Section numbering | every `N.k` / `A.k` contiguous from 1 within its chapter or appendix |
| Cross-references | every `Chapter N`, `Ch. N`, `§N.M`, `§A.M`, `Appendix X` resolves |
| Figures | every `Figure N.M` in prose has a marker and a file; no orphans |
| Identifiers | every diagnostic id in prose appears in Appendix F; no id carries two meanings |
| Attributes | every `@attribute` in code appears in Appendix C |
| Tables | header and body column counts agree (ignoring escaped pipes) |
| Code fences | balanced, correct language tag |
| Assets | the reading edition references no external file |
| Prose | stale counts, version strings, duplicated words, trailing whitespace, doubled rules |

Cross-references are the reason to write this down: `§1.5`, `§1.6`, `§1.7`, `§2.5`, `§2.6` are *specification* section numbers quoted from the published editions (they appear in Appendix G and J), not book sections. A mechanical checker reports them as dangling; a human pass has to know the difference. That distinction is the one false positive in the whole run.

## 2. Findings and fixes

### 2.1 Identifiers (the largest defect class)

**Finding 1 — 25 ids used but not catalogued.** Appendix F was titled "representative" and had drifted: the accessibility family `A-103` … `A-108`, `A-111`, `A-112`, `A-201`, `A-202`, `A-204`, `A-205` were defined in Chapter 32's tables and Appendix K but never entered in the catalog, and the edition-3 families did not exist at all.

*Fixed:* Appendix F is rewritten as a complete catalog, grouped into five families with a legend table and an indexed F.6 for the edition-3 additions. All 80 identifiers the book names are now catalogued; the single apparent exception, `P-256`, is the NIST curve.

**Finding 2 — one rule, two prefixes.** The ownership class had been duplicated: `L-207` in Chapter 15 and `O-320` in Appendix F were the same rule ("two overlapping mutable paths into the same table"), as were `L-301` in Chapter 16 and `O-301` ("linear value not consumed").

*Fixed:* the ownership class is `O`; `L` is reserved for lenses. Both prose sites now use the `O` ids, and the change is recorded at the foot of Appendix F so a reader who has the older id can follow it.

**Finding 3 — edition-3 ids collided with established families.** Part XI had invented identifiers in letters that were already taken: `E-4xx` for refinement errors when `E` is effects, `P-3xx` for placement when `P` is parse, `V-441` for artifact verification when `V` is the view layer, `L-2xx` for catalogue diagnostics when `L` is lenses, and `A-3xx` for a validator budget when `A` is accessibility.

*Fixed* by reassigning each to the family it belongs to, in the prose and in Appendix M:

| Was | Is | Why |
| :--- | :--- | :--- |
| `E-471`, `E-472`, `E-509` | `T-471`, `T-472`, `T-509` | refinements and proofs are types |
| `P-311`, `P-318` | `X-311`, `X-318` | placement is the manifest/artifact class |
| `V-441` | `X-441` | verification is the artifact class |
| `L-210`, `L-212` | `G-210`, `G-212` | catalogues are the globalisation class |
| `A-3xx` (budget) | `K-503` | cost is the performance class |

**Finding 4 — a family was missing altogether.** The catalogue and identity work needed families that did not exist.

*Fixed:* `C` (capability descriptors), `G` (catalogues, locales, collation) and `I` (identity and key history) are introduced in the legend and populated: `C-311` … `C-314`, `I-207`, `G-210` … `G-213`, plus `F-503` … `F-505`, `R-604`, `R-605`, `S-604`, `X-442`, `X-805`, `X-806`, `E-404`, `K-503`.

### 2.2 Rendering defects

**Finding 5 — two rows in Appendix B.2 broke the table.** The symbol reference lists `|x|` (closure parameters) and `|` (pattern alternative) as table cells, with unescaped pipes. In the rendered HTML and PDF those rows split into extra columns, pushing "8" into the wrong place.

*Fixed:* pipes escaped (`\|x\|`, `\|`), and a table-column checker was added to the audit so this cannot recur silently.

**Finding 6 — a doubled horizontal rule** before Appendix J, left by an earlier edit.

*Fixed.*

**Finding 7 — trailing whitespace** on one line of `04-type-system-b.md`.

*Fixed.*

### 2.3 The third edition was specified in prose only

This is the finding that justified a major version. Part XI argued for twelve changes and Appendix M tracked them, but nothing normative existed: a reader implementing the language had no grammar, no keyword list, no attribute list, no capability form, no diagnostics, and no edition delta. A proposal whose normative text lives only in argument leaks three implementations.

*Fixed by adding:*

| Where | What was added |
| :--- | :--- |
| **Appendix A.10** | full productions for `@capability`, `catalogue` / `plural`, `aggregate`, `streamed T`, `state … at tier`, `attest`, `cost:` budgets, label arguments; four lexical notes on which words are reserved and which are contextual |
| **Appendix B.1** | the six new reserved keywords, plus the contextual words (`monotone`, `support_index`, and the CLDR plural categories) with the rule that keeps `let one = 1` legal |
| **Appendix B.2** | label arguments, the `≤` budget bound, and the `FSI`/`PDI` isolates that are emitted but never written |
| **Appendix C** | eleven attribute rows, and `@verify` rewritten from "(open question)" to its two real modes |
| **Appendix D.2** | capability descriptors: the descriptor form, the three `grant_source` kinds, the five rules, and the two ids that enforce them |
| **Appendix F** | the complete catalog, the family legend, and F.6 mapping every new id to its proposal |
| **Appendix G.4** | the second → third edition delta, area by area, with the class and the location of the normative text |
| **Appendix J.3** | ten construct-index rows for the new syntax |
| **Appendix J.5** | claims audit for the edition-3 guarantees: what each covers, what it does not, and where the bound is written |

### 2.4 Internal contradictions

**Finding 8 — twelve chapters said "open" about questions that Part XI closes.** Chapter 17 called integrity labels "a plausible future addition"; Chapter 20 said capability extension was "the obvious future direction"; Chapter 2 left placement undefined. Chapter 53.3 simultaneously said Part XI closes ten of them. Both could not be true.

*Fixed:* every one of the twelve in-text notes now ends with its disposition — `→ Closed in edition 3 (P4, §55.3)`, `→ Still open in edition 3 (P7, §56.2)`, `→ Partly closed in edition 3 (P8, §57.3)` — and the register in §53.3 carries the same marker on every numbered item. A reader who arrives at a question from any direction now learns where it landed.

**Finding 9 — the guarantee ledger had two versions and no pointer between them.** §53.1 states S1–S10 as current; §59.3 revises them and adds S11–S12.

*Fixed:* §53.1 now says explicitly that this is the ledger as editions 1 and 2 state it, names the four strengthened, one narrowed, and two added, and points at §59.3 for the revision.

**Finding 10 — Chapter 2 said the document covers two editions.** After Part XI that was wrong.

*Fixed:* §2.1 gains a paragraph distinguishing the two *published* editions from the third, which exists only in this book, and stating that nothing in the reconciliation changes because of it.

**Finding 11 — the claims audit stopped at edition 2.** J.4 audited every guarantee-like statement in the published editions and nothing from Part XI.

*Fixed:* J.5 audits the edition-3 claims with the same test J.4 applies — no claim is broader than the mechanism that enforces it.

**Finding 12 — document metadata.** The front matter asserted v1.1 and named two editions; the PDF cover said "covers the web edition and the product edition"; Part XI opened with "This part is a proposal, not a description"; there was no document history.

*Fixed:* version 2.0, a three-row document history with the rule for what makes a major version major, a "where the third edition lives" table in the front matter, an amended Part XI preamble with the same table, and a cover line that names all three editions.

**Finding 13 — Appendix D had no section structure** while its new content needed one.

*Fixed:* D.1 is the closed set (the existing table), D.2 is descriptor-defined capabilities.

## 3. Verification

| Check | Result |
| :--- | :--- |
| Chapters | 59, sequential, no gaps, no duplicates |
| Parts / appendices | 11 parts (I–XI), 13 appendices (A–M) |
| Section numbering | contiguous in every chapter and appendix |
| Cross-references | no dangling `Chapter`, `§`, or `Appendix` reference |
| Figures | 9 markers, 9 files, 9 in-text references, no orphans |
| Diagnostic ids | 80 used, 80 catalogued (`P-256` is the NIST curve, not a diagnostic) |
| Attributes | every `@attribute` in code is in Appendix C |
| Tables | 139 tables, 0 column mismatches |
| Code fences | balanced in all 20 files |
| Reading edition | no external fonts, scripts, images or stylesheets |
| Print edition | 297 pages, 581 PDF bookmarks, cover and front matter consistent |

## 4. What this pass deliberately did not do

- **It did not re-argue any chapter.** The prose of Parts I–X is unchanged except for the twelve disposition markers, the Chapter 2 note, the §53.1 pointer, and the J.5 addition.
- **It did not close Q13–Q18.** The six questions that Part XI opened are still open; closing them would be a fourth-edition programme, and the register is honest about it.
- **It did not promote P7.** Specialization stays deferred with its closing condition in §56.2; nothing in this pass makes trace equivalence decidable.
- **It did not add figures.** The nine figures are the total; the edition-3 material is table-shaped, not diagram-shaped.
- **It did not touch the identity system** (`brand/`, `brand-sheet.html`), which is versioned separately as v1.0.

The one thing that remains uncomfortable is the size of the delta a reader faces at v2.0: a document that was a commentary on two published editions is now also a specification of a third. The mitigation is structural rather than rhetorical — the third edition is always signposted (Part XI for the argument, Appendices A.10 / B / C / D.2 / F.6 / G.4 / J.3 / J.5 for the text, Appendix M for the register), and §2.1 says plainly that editions 1 and 2 are unaffected.

## 5. The presentation pass (after the audit)

Publishing the book as a website forced a second look at how it *renders*, as opposed to what it says. Five defects were found; none of them changed a word of the argument.

| # | Defect | Where | Fix |
| :--- | :--- | :--- | :--- |
| 14 | **Inline SVG lost its styles in the PDF.** Each figure's CSS was scoped to `#fig-name` so a diagram could not restyle the page. WeasyPrint cannot resolve a selector that needs an ancestor from the surrounding HTML, so it dropped the rule set: every box in every figure printed solid black, and the wide figures were clipped to their intrinsic width. | `build_pdf.py`, all 9 figures | The print build now *flattens* `.cls{…}` rules into presentation attributes and ships no `<style>` and no classes inside an SVG. All nine figures render with correct fills, strokes and scaling. |
| 15 | **Text overflowed or collided in five diagrams.** `reactive` had a label sitting on the transaction-boundary rule and a footnote running off the canvas; `placement` had a 118-character partition line running past the edge and a red annotation crossing the Client box; `verify` had three clipped footnote lines and three failure paths crossing the step labels; `caps` had two lines overrunning their boxes; `compat` had a clipped refusal note. | `diagrams/*.svg` | Annotation blocks rewrapped to the canvas; failure paths rerouted into the gutter between the step list and the fallback box; the X-801 note became a full-width red box with a connector to the offending placement; observation boxes widened. A width estimator now flags any text run that would pass the viewBox. |
| 16 | **The brandmark vanished in dark themes.** The mark's ink was hard-coded to `#16181d`, which is invisible on `#0f1218`. | `build.py`, `build_site.py` | The mark is inlined with `fill="currentColor"`, so it follows the page ink in both themes; the accent dot keeps `#1f5f8b`, which is part of the identity. |
| 17 | **The site generator split pages inside code fences.** `# ` at the start of a line is a comment in BetterScript *and* a level-1 heading in Markdown, so seven pages were created out of snippets (`# architect's view`, and others), and the front-matter page lost its `h1`. | `build_site.py` | The splitter now tracks fenced blocks; a level-1 heading that is not a chapter, appendix or part is folded back into the previous page as an `h2`; the front matter gets a proper title block. 84 pages instead of 97. |
| 18 | **A regex stripped width and height from shapes, not just from the canvas.** `\swidth="\d+"\sheight="\d+"` also matched inside `<rect>`, so the mark's stem and accent dot disappeared on the site. | `build_site.py` | Dimensions are removed from the `<svg>` opening tag only. |

Verification after this pass: 84 pages, 0 dead internal links, client-side search returns ranked hits over `search.json` (24 hits for *capability attenuation*, first hit Chapter 20), no JavaScript errors on any page shell, and the PDF is unchanged at 297 pages and 581 bookmarks with all nine figures now legible in print.

## 6. What came in from the corpus drafts (2026-12-02)

An external corpus of earlier drafts of this language — four overlapping documents, presented as a `v6` → `v7` → `v8` lineage and then as a merged, version-free rewrite — was read in full against the book. The corpus and the book describe the same language from different angles, and the corpus contains five things worth having. Two of them were adopted; three are recorded here as proposals, because adopting them would change the shape of the argument rather than fix a defect.

**Adopted.**

| # | Item | Where it landed |
| :--- | :--- | :--- |
| 19 | **No single view of enforcement.** The book states fourteen invariants (Ch. 3), ten guarantees S1–S10 (§53.1), and a set of refusals (§53.2) — but nothing that puts them on one page by *when* each defect class is eliminated. The corpus's "correctness ladder" is exactly that table. It is a synthesis, not a new claim: every row is already stated in the chapter it names. | New §3.16, "The correctness ladder": 18 defect classes with mechanism, guarantee, and the stage that eliminates them, closing on the classes no stage removes. |
| 20 | **Three foundations invoked but never cited.** The book uses dimension vectors (Ch. 12), the sealed-bid commitment (Ch. 16) and the SPKI delegation lineage (Ch. 20) without a bibliography entry for any of the three. The claims audit (J.5) covers what the prose asserts; it never checked what the citations cover. | Appendix I: Kennedy (units of measure), Pedersen (commitments), Ellison / Rivest & Lampson (SPKI, SDSI). |

**Proposed, not adopted.** Each of these is a real improvement to the *presentation* of the language, and each would require re-arguing a chapter, which this pass deliberately did not do:

1. **Lexical orthogonality as a stated law** — "each sigil means exactly one thing, everywhere", as a table of sigil → single meaning. The book's Chapter 5 derives the same discipline from readability instead; stating it as a law is stronger and cheaper to check.
2. **Stage × locus × trust as one matrix.** The book treats staging (Ch. 23–27), execution targets (Ch. 41) and trust domains (Ch. 4, 17) in three places. One matrix would show the design as one object.
3. **"Proof-carrying package" as the name for a shipped artifact** (Ch. 46). Stronger than "signed manifest plus attestations", and closer to what the verification path actually checks.

**Refused.** The corpus's benchmark tables state figures as measurements ("0.35 ms", "4.6 KB", "1.4 ms"); the correct reading is design targets, and Chapter 50 states its numbers as targets and budgets. Two of the corpus's flagship examples also cannot compile as written: `BidAward.at(self_did)` addresses the wrong role, and `solid.item` carries an attribute block after a colon, which the grammar puts before it. Where the corpus and the book disagree, the book is the record.

## 7. `@version` is removed from the record (2026-12-02)

The corpus drafts tag evolving types — `@version(2, from: BlockV1)` — and their own rewrite renames the attribute to `@schema(n)`. Neither form is acceptable, and the reason is the one the book already gives: a version number written on a type is a **second identity** beside the structural description. The compiler cannot check that the two agree, two incompatible changes can share a number, a compatible change can bump it, and a remote peer can send whatever number it likes — an assertion by the least trustworthy party in the conversation. Chapter 35 §35.3 was already titled "Migrations without schema labels" and Chapter 37 already computes compatibility from the pair of descriptions; there was nothing to delete from the normative text, so the removal is recorded where this book records design decisions.

**Finding 21 — a rejection that was never written down.** The book's position existed in two sentences in §35.3 and nowhere else; a design decision that lives in a paragraph gets re-proposed. Fixed by:

| Change | Where |
| :--- | :--- |
| Decision record **D17 — "A type carries no version label"**: context, decision, accepted consequences, rejected alternatives (`@version`, `@schema`, central schema registry, semver ranges as a compatibility test), mitigation | Appendix L, L.1 |
| §35.3 now names the rejection and points at D17, in the one place a reader expects a version tag to appear | Ch. 35 |
| "which contract **versions** it speaks" → "which contract **fingerprints** it speaks" | Ch. 51 |

What did *not* change: `migrate X from n to m`. The numbers there are local identifiers for a pair of declarations inside one statement, nothing refers to them from outside it, and §35.3 says so. If the intent is to remove even those, that is a syntax change to text the published editions carry, and it belongs in Part XI as a fourth-edition item rather than in an audit.

## 8. The first decade: document v2.0 → v12.0 (2026-12-02)

The instruction was to upgrade the language by ten versions rather than one. Taken literally against a document at 2.0, that is 2.0 → 12.0: ten editions, of which edition 3 already existed as Part XI and editions 4–12 did not exist at all.

**Finding 22 — the leap needed a rule, not an ambition.** "Ten versions" as a wish produces thirty-six new constructs and the same ten guarantees. The part is therefore written under five compounding laws (§60.2): invariants append-only, closure-or-refusal, one migration ladder, the ledger growing more slowly than the surface, and a last release that adds nothing. Those five are what make the decade commensurable — and what let the writing catch real interactions, three of which are recorded in the text: canonicalisation hashing a moving checkpoint (§62.4), `Size` being a prerequisite for sized budgets (§61.2), and delegation depth being a prerequisite for the trust matrix (§63.2).

| Artifact | Change |
| :--- | :--- |
| `book/21-part-xii-a.md` … `25-part-xii-e.md` | Part XII, Chapters 60–64: the compounding rule and the ten-release ledger; editions 4–6 (leading-token law, `Size` index, canonical form); editions 7–9 (`Pinned` in contracts, `@authority`, `declassify at tier`); editions 10–12 (staleness policy, evidence ledger + `package`, moratorium); costs, ladder, invariant log, open questions |
| `book/26-appendix-n.md` | Appendix N: release register, the 5 × 4 × 3 stage × locus × trust matrix (60 cells, 19 inhabited), reconciliation output, the checklist applied, and the eleven-point v12.0 conformance profile |
| `book/13-appendices.md` | A.11 productions; B.1 "no new reserved words"; C.1/C.2 attributes and keys; F.7 twenty-five diagnostics; G.5 delta; J.3 construct rows; J.6 claims |
| `book/00-front-matter.md` | Document version 12.0; abstract paragraph; chapter map; two reading rows |
| `book/12-practice.md`, `book/19-part-xi-e.md` | §53.3 and §59.4 now record that Q13–Q18 are closed by Part XII and Q19–Q24 opened |
| `book/20-appendix-m.md` | M.6 registers the second half and records the three corpus proposals as adopted (v4.0, v11.0) |

Resulting ledger: **guarantees 10 → 16** (S13 canonical identity, S14 delegation reach, S15 staleness bound, S16 evidence completeness), **refusals 4 → 11** (R5–R11), **open questions 18 → 24** (six open, with routes), **one new invariant (15, evidence over assertion)**, **nine constructs and ten annotations across nine releases, and a twelfth edition that adds nothing**.

Build: `python3 build.py` → 110,882 words, 163 tables; `build_pdf.py` → **324 pages**, 1.7 MB; `build_site.py` → 91 pages; `--deploy` → 91 pages, 5.7 MB, no PDF. The print CSS was also changed: tables now break across pages with repeating headers (`thead{display:table-header-group}`), which removed sixteen pages of whitespace left by the old `page-break-inside: avoid` on whole tables — the ten-release ledger had been jumping entire pages. Not a single normative claim in Part XII was added without its residual, its cost note, and — for nine of the nine releases — its class. What it does **not** have is an implementation, and §64.6 says so three times.

## 9. The second decade: document v12.0 → v22.0 (2026-12-02)

"Continue upgrading" ran into the language's own rules, which is the useful place for an instruction to run into. Edition 12 declared a moratorium (R11) that forbids new constructs, annotations, guarantees and diagnostic families, with an exit condition that requires a conformance suite passing for **two independent implementations** — of which there are none, and never have been. Adding another decade of features would have been the document breaking its own promise on the first page of a new part.

So the decade was written as the work the moratorium leaves open: closures, refusals, qualifications and tests.

**Finding 23 — a moratorium is only as strong as the work it permits.** Five gate clauses (G1a–G1e, §65.2) turn the moratorium from a promise into an entry requirement: no surface; policy keys permitted only where they change what a *deployment* claims and not what a *program* means; every release must retire a refusal, close a question or qualify a guarantee; every release must publish a test obligation; and no guarantee may be added — only qualified or narrowed.

| Artifact | Change |
| :--- | :--- |
| `book/27-part-xiii-a.md` … `31-part-xiii-e.md` | Part XIII, Chapters 65–69: the gate; Q19–Q21 closed by refusal (semantic canonicalisation, verifier retention, lenient decode); Q22–Q24 closed by arithmetic and governance (expiry-bounded revocation, identity staleness that cannot degrade, boundary re-verification); the ten test classes and the eighteen-class negative corpus; the oracle, the independence clause I1–I4, and P13 `@witness` refused |
| `book/32-appendix-o.md` | Appendix O: gate clauses, ten release records, T1–T10 with criteria, witness formats, the fourteen-point v22.0 profile, the decade's ledger |
| `book/13-appendices.md` | A.12 "no productions" (auditable absence); C.3 policy keys; F.8 sixteen diagnostics; G.6 delta; J.7 what changed about existing claims |
| `book/00-front-matter.md` | Document version 22.0; status (16 guarantees, 17 refusals, 27 questions, 10 test classes); abstract; chapter map; reading row |
| `book/12-practice.md`, `book/25-part-xii-e.md`, `book/26-appendix-n.md`, `book/20-appendix-m.md` | §53.3 and §64.5 record Q19–Q24 closed and Q25–Q27 opened; N.5 points at the extended profile; M.7 registers the decade |

Resulting ledger: **surface unchanged** (9 constructs + 10 annotations, exactly as at v12.0), **guarantees 16 with two qualifications** (S13's false-incompatible rate is now measured against a declared budget; S16's join is qualified at re-verified boundaries) and two strengthenings (S14 gains a computable worst case; S15 loses the `degrade` escape), **refusals 11 → 17**, **open questions 24 → 27** (six closed, three opened — all three about institutions rather than syntax), **test classes 0 → 10**, diagnostics 25 → 41 in no new family.

Build: 123,027 words, 186 tables; PDF **354 pages**, 1.9 MB; site 98 pages; `dist/` 104 files, 6.4 MB, still zero PDF links (verified: 0 anchors, no PDF file). The decade's own verdict on itself is R17: the best idea it could generate was refused by the gate it had just written, which is the only evidence in the book that the gate is real.

## 10. The first conformance run (2026-12-02)

`continue` after Part XIII did not mean a third decade — §69.7 says plainly that the next thing is not more editions but a conformance report. So the work was the apparatus: **`conformance/`**, five tools and a corpus, runnable in under a second, producing `CONFORMANCE.md` and `conformance.json`.

| Tool | Class | What it does |
| :--- | :--- | :--- |
| `grammar_t1.py` | T1 | parses the EBNF of Appendices A.1–A.11, derives the leading-token table, checks injectivity per context class |
| `t2.py`, `decoders.py` | T2 | prefix corpus over one wire type; the conforming atomic decoder and a deliberately R14-violating one, to prove the corpus can fail |
| `canon_a.py`, `canon_b.py`, `t7.py` | T7 | two implementations of K1–K7, agreement **and** discrimination over twelve descriptions |
| `run.py` | — | the profile, the coverage of the 16-guarantee ledger, and the report |

**Finding 24 — the first run found two real defects in the specification, and both were fixed in the document rather than in the tools (rule I4).**

1. **F1**: the leading-token law (v4.0) was *false* for the expression class — six productions shared `-` and `not`, because `unary`'s optional prefix is inherited by every precedence level. Amended: **A.8.1** declares the precedence chain; the law now reads as injectivity *between constructs*. Verified: 27 leading pairs, 0 collisions after the amendment; the pre-amendment report is kept as `t1_before_amendment.json`.
2. **F2**: S13 claimed byte-identical canonical forms and **no encoding had ever been specified** — K1–K6 normalised, nothing spelled. Two implementations disagreed on all 12 fixtures. Amended: **K7** in §61.3 (UTF-8 grammar, ordering, factor format). Verified: 12/12 agree, 4/4 `differs_from` pairs still discriminate.
3. **H1** (harness, not spec): the first T2 harness modelled a payload as a whole buffer rather than a frame in a stream and produced four false failures. Nothing was amended; the harness was fixed, and the incident is recorded because blaming an implementation for the suite's own model is what gets conformance work ignored.

Profile honestly declared **`v20-partial`**: 3 of 10 classes run, **0 guarantees covered, 2 partial (S2, S13), 14 uncovered** — printed on the report's first line, as O.5 point 13 requires. The first version of the report marked every guarantee whose class had run as "covered"; that was corrected, because S6′ and S10 are decided by T7 and this run neither projected a protocol nor converged a replica. A class running is not a claim tested, and conflating them is how conformance reports become decoration. What the run does *not* establish: T7's implementations share an author (clause I2 unmet), T2 covers one wire type, T1 excludes 8 unresolvable alternatives from its own verdict.

Book changes: Appendix **O.7** (the run, the two amendments, the register, and what it does not establish); A.8.1 and K7; the §61.1 amendment note. Document version stays **22.0** — a conformance run is not an edition, and §O.7 says why that distinction matters.

### §10.1 F3 — a cross-reference that pointed at nothing (found while updating the project documentation)

Writing the documentation pass turned up a third specification defect, and it is the plainest of the three. §61.3 introduced the canonicalisation rules with:

> **Normative text.** Appendix A.11 defines the canonical-form function by six rules

A.11 does not define them. A.11 is *productions added in editions 4–12*, and its only mention of canonicalisation is a comment — `(* K1-K6 in §61.3 — not a production. *)` — which says where the rules are *not*. The rules were defined in §61.3 itself, six lines below the sentence that sent the reader elsewhere. A reader following the cross-reference would find a comment telling them to come back.

**Fixed in the document:** §61.3 now names itself as the definition, and says why (a canonicalisation rule is not grammar, so it does not belong in a production list), which turns the dangling pointer into an argument.

**The same pass found a namespace hazard.** The canonicalisation rules are written `K1`–`K7`; Appendix K has sections `K.1`–`K.8`. One character of punctuation separated two unrelated numbering schemes in a book that cites both heavily. Nothing was renamed — the IDs are load-bearing in the conformance kit, in the O.7 register, and in four other clauses — but §61.3 now states the distinction in the normative text, so the ambiguity is declared rather than latent.

Recorded here rather than as an amendment register entry, because neither change alters what the language requires: one repairs a pointer, the other states a convention. Neither touches the ledger, and the document version remains **22.0**.

---

## 11. The third decade (editions 23–32): auditing the audit

Part XIII ended by saying the next work was not more editions but a conformance report. Part XIV is the honest consequence: a decade in which **the language does not change**. No production, no type, no statement form, no annotation, no diagnostic family — the moratorium of §64.4 held for ten more editions, and the decade's output is a measurement apparatus.

### What was found while writing it

**F3, carried forward from the documentation pass** (§10.1): §61.3 pointed at A.11 for the canonicalisation rules, and A.11 holds only a comment saying they are not productions. Fixed in the document.

**Numbering defects, found by cross-checking the new part against the old.** Three classes of them, all mechanical and all worth recording because they are how a 130,000-word document rots:

1. **Ledger arithmetic.** The evidence decade's first draft had refusals rising 17 → 18 at v25.0 and 18 → 19 at v27.0, then claimed 19 in its own audit while a third refusal (R20) had already been written into the same chapter. Corrected in the chapter tables and reconciled in Appendix P.7.
2. **Count claims.** "118 fixtures across 8 classes" survived a rewrite that added two more classes to the table; the corpus is across ten classes. The sentence now agrees with the table beneath it.
3. **Cross-reference direction.** §69.7 was titled "Why this is the last edition in this book" and Part XIV adds ten more. The section is now titled "the last *surface* edition", with a paragraph that says why the new part does not contradict it: none of the ten editions adds a construct.

### What the decade deliberately does not claim

The Part XIV chapters were written to a rule that no earlier part needed: **the new part must not improve the book's score.** It closes two open questions, opens four, adds three refusals and executes four more test classes — and simultaneously states, four times, in four registers (Ch. 70.4, Ch. 74.4, P.5, P.9), that **seven of ten classes and zero guarantees covered** is the result. A decade that made the ledger look better would have been the wrong decade.

### Verification of this rebuild

- `python3 conformance/run.py` → profile `v32-fixtures`, **0 covered, 7 partial, 9 uncovered**, 7 of 10 classes.
- Four new classes written and run: T3 (13 fixtures, 600 sequences, oracle agreement), T4 (6 laws, 800 cases), T5 (5 lattice laws, 800 programs, 0 noninterference failures), T6 (300 DAGs, 0 cut-off failures). Each carries a deliberately wrong model and each catches it.
- Two harness incidents recorded: **H1** (T2's buffer/frame confusion, from the previous run) and **H2** (T5's control-context label re-initialised on every recursive call — the checker accepted precisely the programs the rule exists to reject).
- Book rebuilt: **132,665 words, 203 tables, 377 pages**, appendices A–P, 14 parts.

---

## 12. The fourth decade (editions 33–42): proving a fragment, and the defect the corpus could not see

Part XV changes instrument rather than subject: from models and corpora to a kernel with theorems. Nothing in the surface changed — no production, type, statement, annotation or diagnostic — and the moratorium held for a second consecutive decade.

### F4 — the defect found by exhaustion, not by fixtures

The kernel's first version wrote substitution the way lecture notes write it, and the exhausted search rejected the kernel on the **sixteenth preservation failure**:

```
let x = true in (λx:Nat. x)   :  Nat → Nat
  →  λx:Nat. true             :  Bool → Bool
```

Naive substitution replaces the `x` bound by the *lambda*, not the `let`. No fixture in 119 had ever shadowed a binder, so seven classes and a decade of evidence had not touched the class of programs that refutes the rule. **Fixed in the document (I4)**: Q.2 now states capture-avoiding substitution as normative text, with the fresh-name rule and the requirement that renaming preserve types. The term is fixture `T11/kern-003`, origin `incident`.

### What the decade's own numbers say

- T11: **298,930** closed terms enumerated to size six, **9,218** well typed, **0** stuck, **0** type changes; three premises refuted by named terms; the loose relations retained so the check is seen to fail.
- Profile `v42-kernel`: **12 classes specified, 8 executed, 0 covered, 8 partial, 8 uncovered**. S1 moved to E3 **at kernel scope only**, printed as `S1(kernel) E3 / S1(source) E1`.
- Refusals 20 → **22** (R21 exhaustion≠proof, R22 linearity out). Open questions 33 → **38, 6 open** — the decade opened two more than it closed, and says so in §79.1.
- The gate got longer: twelve classes instead of ten. A decade whose achievement is *more things that must be true* is the only kind of decade that can be trusted to report a zero.

### Verification of this rebuild

- `python3 conformance/run.py` → `v42-kernel`, eight classes, 0 covered / 8 partial / 8 uncovered.
- Book rebuilt: **139,886 words, 217 tables, 396 pages**, appendices A–Q, 15 parts, 79 chapters.
- `dist/` **116 files / 7.5 MB**, 0 dead links, 0 PDF anchors; site 112 pages; zip 2,014,245 B.

---

## 13. The review round (document 42.0): sixteen imports, four proposals, and one instrument that paid for itself immediately

The user's instruction was to learn from other languages and improve BetterScript. The book's own rules make that a specific kind of work: under the moratorium, an improvement may not add surface, so the round's question is not *"is this idea good?"* but *"what would it delete?"*

### The method

Three filters in a fixed order — compounding (does it delete at least as much as it adds), evidence (can it be evidenced at a rung), invariant (does it break invariants 1–15, a guarantee, or a standing refusal) — and one rule:

> **One-in-one-out.** A proposal that adds an attribute, parameter key or production MUST name what it removes, in the same currency.

### The result

| Verdict | Count | Which |
| :--- | ---: | :--- |
| Proposals (net-negative) | 4 | **P13** location-sensitive borrowing deletes Ch. 18's widening exception; **P14** one `freshness` relation deletes two mechanisms and two keys; **P15** evidence passing deletes the `@effects` requirement and reified handlers; **P16** an in-toto/SLSA provenance statement deletes four bespoke ledger fields |
| Refusals | 5 | **R23** an aliasing model for `unsafe` (there is no `unsafe`); **R24** Pony reference capabilities (would void the ownership invariant); **R25** gradual typing (voids S2's all-or-nothing boundary); **R26** "copy what Rust does" as a method; **R27** deriving elaboration from the type relation |
| Deferred | 7 | Perceus, Unison, component model, CHERI, Iris, refinement-solver architecture, multiparty projection, Peritext intent preservation, CompCert validation, TLA+ practice — each with its closing condition |
| Already present | 1 | session types: the field's version adds nothing |

Nine "Rust does X, so should we" proposals were written in the first pass and deleted in the second. The four that survived are the four whose deletion can be named in Appendix C's currency.

### F5 — the instrument found document rot in its first minute

**T13**, the surface census, parses Appendix C.1 out of `BOOK.md`, requires every attribute to cite a chapter that exists, and fails if attribute or parameter-key counts exceed the declared budget. First run: **20 defects in 48 rows** — nineteen attributes citing nothing (so Appendix J's claim of section-by-section traceability was false for two fifths of the vocabulary) and one row that packed two attributes into a single cell.

Fixed in the document: each attribute now cites the chapter with the most mentions of it, excluding the ledger chapter (§53, where a mention is not a definition) — evidence, not guess — and the merged row was split into two proper rows with their own citations. The corrected count is the declared budget: **48 attributes, 42 parameter keys**.

### Ledger

Refusals 22 → **27**; questions 38 → **44, of which 4 were opened by this round, 2 of those closed — see **§14 F9**, where a recount challenged that number, was itself shown to be wrong, and was withdrawn**; classes 12 → **13** (T13 decides no guarantee and says so); executed 8 → **9**. Document version stays **42.0**: no clause of the language changed, which is the whole result.

### Verification of this rebuild

- `python3 conformance/run.py` → profile `v42-census`, 9 of 13 classes, 0 covered / 8 partial / 8 uncovered.
- `python3 conformance/t13_census.py` → PASS, 48 attributes, 42 keys, 0 failures.
- Book: 80 chapters, 16 parts, appendices A–R; `dist/` rebuilt with 0 dead links and 0 PDF anchors.

---

## 14. The completeness pass: what the site did not document, and four defects it exposed

Part XVI left the book correct and the *project record* invisible. That is this section's subject:
the round of work that asked whether every document the repository keeps is also a document the
site publishes, whether every figure in it is computed, and whether every claim in it can be
reproduced. Four defects, of which two had been shipping in plain sight.

### F6 — the site documented the language and not the project

`build_site.py` rendered front matter, sixteen parts, eighty chapters and appendices A–R. It
rendered **none** of `README.md`, `AUDIT.md`, `CONFORMANCE.md`, `CORPUS-REVIEW.md`, `DEPLOY.md`,
`PUBLISH-NOW.md` or `GITHUB.md` — the seven documents that said (then) what the state of the work
is, what
has been checked, what is blocked and where it goes next. A reader of the published site could
learn the entire language and nothing about its status.

Fixed in the builder, not in the prose: a `DOCS` table of seven sources, each rendered as
`doc-<slug>.html` with the eyebrow *Project record* and its own navigation group. A missing source
is skipped silently rather than crashing the build; a **Project record** group now sits beside the
appendices in every page's navigation, and the landing page lists it.

### F7 — the site header stated figures the build had already changed

The header read `v2.0 · 59 chapters`; the landing page stated 297 pages, 92.6k words, and a
"document version 2.0" in the footer. Four rebuilds had passed with these strings unchanged,
because a hard-coded string is not checked by anything. Every one is now computed at build time
from `BOOK.md`, the page list, or `build-stats.json`: document version from the front-matter row,
chapter/part/appendix/figure counts from the assembled book, words from the text, page counts from
the renderer. The `v2.0` strings are gone from the builder entirely.

The same defect was then found in `README.md`, where the headline and the build row had drifted to
406 pages / 112 site pages / 116 dist files while the tree held 409 / 122 / 129. Typing a number
into prose is a build defect, not a documentation slip, so the fix is mechanical: two marked
regions of `README.md` (`<!-- auto:headline -->`, `<!-- auto:build -->`) are now rewritten by
`conformance/figures.py`, which computes every figure from the sources and `--check`s them in CI
fashion. Figures that appear inside sentences are *reported* when they disagree and never silently
rewritten, because a number in a sentence usually carries a meaning a table cannot.

### F8 — two chapters had never had a heading

`conformance/refs.py`, the new cross-reference audit, counts the chapters it can find: it found
**78**. The book claims 80, the front matter lists 80, and the site had been building 78 chapter
pages. Chapters 70 and 75 — the first chapter of each of the last two decades — were written as
`## 70.1` subsections under their Part heading, with no `# Chapter 70.` line. Their text was
present, their sections were present, and they had no page, no navigation entry, no PDF bookmark
and no cross-reference target.

Fixed in the sources: `# Chapter 70. The arithmetic of the gate` and `# Chapter 75. Why proof,
after a decade of evidence`. The reference audit now reports 80 chapters, 16 parts, 18 appendices,
479 sections and 109 appendix subsections, all resolving. This is the defect a hand-kept table of
contents cannot find and a computed one finds in a second.

### F9 — the recount said seven questions were open; ten were, and the recount is the finding

This is the one defect in this section that this section created, and it is kept in full because
the mechanism matters more than the outcome.

While verifying that every figure in the repository could be reproduced, a script scanned the
question register for rows whose status cell begins with **open** and counted **seven**. On that
basis §14 first reported that "44 questions, 10 open" was wrong — that the true state was *seven
open and seven questions with no recorded status anywhere* (Q28, Q32–Q34, Q36–Q38), and that the
extra three had most likely been counted from Appendix Q's *kind* column, which reads "open
question".

**All of that was wrong, and it was published for about an hour.** Following the chain of registers
— Part XIII's ledger, Part XIV's, Appendix P.7, Ch. 79.2, R.5 — gives, at every step, a number
that reconciles:

| Register | Asked | Open | What changed |
| :--- | ---: | ---: | :--- |
| v22.0 (Part XIII) | 27 | 3 | Q25, Q26, Q27 |
| v27.0 (Part XIV) | 27 | 2 | Q26 closed by refusal (R19) |
| v32.0 (App. P.7) | 33 | 4 | +Q32, +Q33; Q29 closed |
| v42.0 (Part XV) | 38 | 6 | +Q37, +Q38; Q34–Q36 closed |
| v42.0 (Part XVI) | **44** | **10** | +Q41–Q44; Q39, Q40 closed on arrival |

Ten was right. The three "unaccounted" questions were three questions whose status is recorded
somewhere a status column cannot see: Q32 and Q33 in a per-decade ledger, Q37 in a sentence in
Ch. 76, Q38 in exactly the *kind* column the recount had dismissed as the source of the miscount.
The recount had found a hole in its own instrument and called it a hole in the document.

Fixed where it belongs — in the book, not in the summary: **Appendix R.8** now reconciles the
register column by column and names the ten open questions; **R.8.1** records the wrong recount and
why it happened. `conformance/figures.py` no longer scrapes status cells for this number: it reads
R.8's reconciled row, and fails if the labels it names do not match the count it states.

The defect, stated generally: **a mechanical check that disagrees with a document is as likely to
be wrong as the document, and the disagreement is not evidence until the machine's reading has been
audited too.** The earlier version of this section treated seven as a discovery and ten as drift.
The correct posture would have been to reconcile the chain first, and to publish nothing until the
chain agreed.

### The one command, so the order cannot be remembered wrongly

The rebuild has an order that matters and had been done by hand: statistics must exist before the
site reads them, and the README must be regenerated before the site renders it as a page. That is
now `./build_all.sh`, which runs the book, the reference audit, the PDF, the site twice and the
figures, and fails on the first broken step:

```bash
./build_all.sh     # book → refs → pdf → site → figures → site → zip → verify
```

### Ledger for §14

| | Before | After |
| :--- | :--- | :--- |
| Chapters the audit can find | 78 | **80** |
| Project-record pages on the site | 0 | **7** |
| Hard-coded figures in the builder | 9 | **0** |
| Questions: asked / open | 44 / "10" (asserted, unreconciled) | **44 / 10, reconciled in App. R.8** — and one wrong recount in between (§14 F9) |
| Checks that must pass before a release | 3 | **7** (`refs`, `figures --check`, `site_audit`, `run`, `t13_census`, link integrity, PDF-anchor grep) |

### F10 — the site audit had not been written, and the site had two defects in it

The book is checked by `refs.py`, the code by nine test classes, the figures by `figures.py`. The
**built HTML had no check at all** — the artefact most people will read. `conformance/site_audit.py`
now audits it: duplicate or missing titles, missing or multiple `h1`s, orphan pages, dead links,
pages missing from `search.json` or `sitemap.xml`, duplicate heading ids, links to a print edition
in a publish build, and any external resource that would fail offline.

It found two defects on the first run:

1. **The 404 page announced itself as Part I.** It was built by passing `pages[1]` to the page
   shell to reuse its navigation, and the shell takes its `<title>` from that page, so
   `/404.html` carried `Part I — Foundations · BetterScript`.
2. **Search could not find the identity sheet.** `brand-sheet.html` was copied into the site
   correctly but skipped by the search index, because the index was built by walking rendered
   pages and the raw copy is not one.

Both fixed in the builder. The audit reports 125 pages and 0 findings, and it is now a build step
rather than a habit.

`conformance/refs.py` (every chapter, part, appendix, section and identifier-family reference in
the book; exit 1 on a dangling one), `conformance/figures.py` (every headline figure and every
generated block, from the sources) and `conformance/site_audit.py` (the built HTML itself).

**Postscript to §14.** The section was written, committed and published before F9's correction was
made; the correction is commit `bd0f639`'s successor, and it is visible in the git history rather
than smoothed away. That is the rule this file has followed since §1: a record that hides having
been wrong is worth less than the defect it describes.

---

## 15. The whole workspace, read: what was removed, what was kept, and why

The instruction for this pass was to read everything, delete what is unnecessary or deprecated, and
fix anything that the documentation says but the site does not publish — or the site publishes and
the documentation does not describe.

### What was removed

| Removed | What it was | Why it went |
| :--- | :--- | :--- |
| `.preview/` (in the repository) | 15 screenshots from earlier visual passes | throwaway; the ones that matter are re-taken when needed |
| `__pycache__/`, `conformance/__pycache__/` | byte-compiled Python | regenerated by the first run |
| `t13_run.json` (repository root) | a census report | `conformance/t13_census.py` was writing into whatever directory it was *called from*, so every build dropped a stray copy into the root; it now writes beside itself, and the path is ignored as well |
| `dist/.vercel/` (9 MB) | the Vercel CLI's upload cache | it is not part of a build, and it was being counted as one — `dist/` went from 131 files to 130 and back as builds ran. Ignored now |

### What was deliberately kept, and the reason

Nothing else was deleted. The four candidates and why they stay:

- **`site/`** (12 MB, duplicates `dist/` except that it carries the PDF). It is not a stale copy: it
  is the *reading* edition, the one with the print edition attached, and `DEPLOY.md` says so. Two
  builds from one generator is a documented design, not an accident.
- **`betterscript-docs-site.zip`** — duplicates `dist/` for a drag-and-drop host. It is the only
  no-terminal upload route that does not require the repository.
- **`conformance/t*.json` historical reports** — `t1_before_amendment.json`, `t7_before_amendment.json`,
  `t7_after_k7.json` and the rest. They are the evidence for F1, F2 and F4; deleting them would leave
  the findings unsupported.
- **The 100 MB `.git`** — it carries every build of the site, the PDF and the zip. It could be
  squashed to a tenth of that, but `AUDIT.md` cites commit hashes as its witnesses (`136aa71`,
  `bd0f639`, `e051a30` …), and a record whose own evidence is rewritten is not a record. `GITHUB.md`
  states the size and the trade-off; the choice stays with the owner.

### Documentation that was wrong, and is now generated or gone

| Document | Said | Truth |
| :--- | :--- | :--- |
| `README.md` repository map | listed neither `make_upload.py` nor `site_audit.py`, and did not name `UPLOAD.md`, `LICENSE` or `build-stats.json` | five entries added; a check now fails if a top-level file is unnamed |
| `GITHUB.md` | "all eight published on the site (seven as `doc-*.html`, the identity sheet as itself)" | nine, and the row is now rendered from `build-stats.json`'s `document_sources` |
| `DEPLOY.md` | "**Seven** project-record pages" | nine — also generated now |
| `README.md` publishing | "Three routes" | four: the anonymous temporary deploy added this cycle is the one that actually ran |
| `README.md` ledger | "125 fixtures" with nothing to say what the repository holds | clarified: one corpus file (12 T7 types) and inline fixtures (13 in T3, 7 payloads and 113 prefixes in T2); the 125 are the specification's declared corpus in App. P.3, not these files |
| `AUDIT.md` §14 | "the seven documents" | marked as *then*; the count has moved twice in this session |

### The new instrument: `conformance/inventory.py`

Every previous check protected something concrete — the book's cross-references (`refs.py`), the
figures (`figures.py`), the built HTML (`site_audit.py`), the surface vocabulary (`t13_census.py`).
None protected the *paperwork*, and the paperwork is exactly what rotted: a tool was added and the
map was not, a file was deleted and three documents still named it.

`inventory.py` asks three questions and exits non-zero on any of them:

1. **Is every file accounted for?** Every top-level entry of the repository must be named in
   `README.md`.
2. **Does every named file exist?** Every backticked path in the seven state documents must resolve
   against the repository, one of its subfolders, or the workspace beside it. Exceptions live in
   `conformance/inventory_allow.txt`, one token per line, each with a reason — because an allowlist
   without reasons is a way of not fixing things.
3. **Is every document on the site?** Every `.md` at the top level and in `conformance/` must appear
   in the `document_sources` that `build_site.py` published. `BOOK.md` is exempt because it is the
   book's own output and is published as 126 pages rather than as one document page.

`build_all.sh` now runs eight checks, and the order is: book → cross-references → PDF → site →
figures → site → figures → site audit → inventory → conformance → zip → archive → verify.

### Ledger for §15

| | Before | After |
| :--- | :--- | :--- |
| Stray and cache files in the tree | 4 kinds | **0** |
| Top-level entries named in the README | 22 of 27 | **27 of 27** |
| Documents published by the site | 8 of 9 written | **9 of 9** |
| Hard-coded document counts in state docs | 3 | **0** (generated from `build-stats.json`) |
| Checks that must pass before a release | 6 | **8** |

## 16. The exponential decade: ten editions, and the arithmetic that had to be computed

The request was to upgrade the document ten times exponentially, each version fixing one thing and learning
from the one before. The decade it produced is Part XVII (chapters 81–86) and Appendix S, and it changes no
construct, no annotation and no guarantee: it halves the gate's vocabularies and doubles what the resulting
class can be read for. Edits, in the order they were made:

| # | What was wrong | Why it was wrong | Fix |
| ---: | :--- | :--- | :--- |
| 1 | The decade was written but not assembled: chapters 81–86 were `## Chapter` and sections `### N.M` | the book's convention is `# Chapter` and `## N.M`; the build counted 80 chapters and `refs.py` could not resolve §83.1 | headings promoted; the build now counts 86 chapters and 492 sections |
| 2 | `refs.py` declared the identifier ranges it had at 42.0 (R1–R27, Q1–Q44) | a decade that adds R28–R37 and Q45–Q54 makes a correct document look dangling — 21 unresolved references, none of them real | ranges widened to R37/Q54, with the reason in a comment |
| 3 | The conserved cases were stated as **2,914**, then as **2,720** with T2 at 120 | 7 × 113 is not 120, and the kit's own `t2.json` ran **113** prefixes: a total that the reports cannot reproduce is a typed number | T2 row set to 113, the total re-derived as **2,713**, and `gate_math.py` now checks the sum against S.3 and T2/T3 against their reports |
| 4 | `conformance/gate_math.py` was named in S.7 before it existed | an appendix that cites an instrument is a claim about a file | written: ten editions, seven fields, two series re-derived, cases and surface cross-checked, exit 1 on any mismatch. Mutation-tested — a wrong halving, a wrong merge count and a wrong reach all fail it |
| 5 | `figures.py` counted **sections** with `^### \d+\.\d+` | the corpus writes sections at `##`; the count had been silently **0** since the headings were normalised, and no claim pattern read it | pattern corrected to `^## \d+\.\d+` |
| 6 | The question register was read from R.8 only | R.8 is the ledger as the review round left it (44 asked, 10 open); the decade moved it to 54 and 13, so every auto block would have said 44/10 forever | `figures.py` now reads **S.6.2** first and falls back to R.8, expanding ranges (`Q41–Q45`), and cross-checks the count against the labels listed |
| 7 | "Appendices A–R" was typed into `figures.py` twice, the PDF cover, the site footer and the README | the letter range is a figure; it went stale the first time an appendix was added, and the *count* checks could not see it (19 appendices with an A–R range is self-consistent to a checker that reads numbers only) | derived everywhere (`appendix_range`), and the prose scan now compares `appendices X–Y` against the derived range. It immediately found four stale ranges, including a footer reading **A–G** |
| 8 | `build_all.sh` had eight checks and `AUDIT.md` §15 counted eight | the decade's central claim is re-derivable arithmetic; an arithmetic claim with no gate is prose | `gate_math.py` wired as the **ninth** check, and named in the README so `inventory.py` stays at 0 findings |
| 9 | The record still read v42.0 / 80 chapters / 18 appendices / 44 questions | documentation that is one decade behind the document is the defect this audit exists to catch | front matter, README (headline, status, contents, ledger, checks, file map), DEPLOY and PUBLISH-NOW updated; the ledger table keeps a v42.0 column so the movement is visible rather than overwritten |

Nine defects, six of them in the *machinery that checks the book* rather than in the book. That is the decade's
own lesson turned on the workspace: the register was arithmetic the tools could not see, and every defect above
is a place where a number was typed instead of derived.

What this section does **not** claim: that thirteen classes have been merged into one in the kit. They have not.
The merge is a specification (R31 forbids calling the gate complete, and R32 forbids calling sixteen projections
coverage). The kit still runs nine classes; what changed is that the report format can now name a projection, and
`gate_math.py` fails if the document's arithmetic stops holding.

## 17. The site is rebuilt on a framework, and becomes an official website

The report was blunt: the design was bad. The old site was hand-assembled HTML from `build_site.py`,
with a template that had grown one page per chapter and no design system behind it. It has been
replaced by an **Astro + Starlight** project in `web/`, and the repository now publishes an official
site: a landing page, the whole book, the project record, search, and the print edition as a download.

| | Before | After |
| :--- | :--- | :--- |
| Engine | hand-written Python template, one flat directory of HTML | Astro 7 + Starlight, content collections, MDX |
| Pages | 124 flat `ch-*.html` files | 133 pages under `book/`, `project/`, with real URLs |
| Search | a hand-built `search.json` and a `<script>` | Pagefind, built at build time, keyboard-first |
| Content | a parallel copy of the prose in the generator | **generated from `BOOK.md`** by `web/scripts/sync.py` |
| Navigation | a flat list | 17 part groups, 86 chapters, 19 appendices, a "on this page" rail |
| Type | system sans throughout | serif reading column, sans chrome, brand tokens from `brand-sheet.html` |
| Print edition | excluded from the build, deliberately | shipped once, at `/download/`, linked from the landing page |
| Sitemap, 404, robots | hand-written | generated by the framework and audited |

What the change cost, and what it broke, in the order it broke:

| # | Defect | Why it happened | Fix |
| ---: | :--- | :--- | :--- |
| 1 | Every page rendered two `<h1>`s | Starlight's splash template renders the page title as a hero, and the landing page states its own | a `Hero` component override that renders nothing; the 404 keeps the title it is entitled to |
| 2 | 1,299 "dead links" on the first audit | cross-references were written as `/docs/book/...` (the content-collection path) instead of `/book/...`; `/` did not resolve to `index.html`; a directory resolved as if it were a page | link targets fixed in `sync.py`, and `site_audit.py`'s resolver normalised |
| 3 | The audit read links out of code samples | this book *quotes* `href="…"` markup and regular expressions on purpose | `<pre>` and `<code>` regions are stripped before links are scanned |
| 4 | Canonical URLs counted as external dependencies | `<link rel="canonical">` matched the stylesheet pattern | only `rel="stylesheet"` and scripts are counted |
| 5 | `inventory.py` reported 8 documents "not on the site" | it read `document_sources`, which the old generator wrote | `publish.py` writes it from the sync manifest — the link is data, not a guess |
| 6 | `build-stats.json` lost its document facts | `build_site.py` used to write them, and it is gone | `publish.py` merges them from `conformance/figures.json`, the one place that measures |
| 7 | `dist/` file counts read 11 | the build is nested now; `os.listdir` sees one directory | every counter walks the tree (`figures.py`, `publish.py`, `build_all.sh`) |
| 8 | The upload archive grew to 19.5 MB | it carried `web/dist/` — the same pages one step before `dist/` | `make_upload.py` skips `web/dist` and `web/.astro` |
| 9 | The build needs Node 22.23.4 | Astro 7's floor; the sandbox had Node 20 | `build_all.sh` detects the version, says so, and skips the two site steps rather than half-building them |

Two rule changes are recorded here because they are deliberate:

- **The published build now carries the print edition.** The old rule ("no PDF, no link to one") existed
  because the preview and publish builds were the same pages with one asset stripped. An official site
  should let a reader take the book away; the PDF therefore ships once, at `/download/`, and
  `site_audit.py` fails if the landing page does not link it or the file is missing.
- **The site's prose is not a second source.** Every page is generated from `BOOK.md` and the project
  documents; `web/src/content/docs/index.mdx` and `404.md` are the only hand-written pages, and both are
  chrome rather than book.

What this section does not claim: that the design is finished. It is a new baseline — brand tokens,
a reading serif, numbered sidebar, three cards' worth of landing page — and the next pass can argue
about typography without arguing about the pipeline.

## 18. The second design pass: remove what the first one added

The first framework pass shipped a site that looked like a landing page generator: gradient type,
radial washes, pill labels, a seven-box statistics strip, cards with hover lifts. The report was
accurate — it read as decoration standing in for design. This pass takes the reference points
seriously: the Rust book and rustdoc, where the page is text and rules, and nothing is emphasised
twice.

| Removed | Because |
| :--- | :--- |
| gradient headline, radial background washes | emphasis applied to a title says the type cannot carry itself |
| pill eyebrow with a coloured border | a fact is a fact; it does not need a container |
| the seven-box statistics strip | seven boxes for seven numbers is six boxes of decoration |
| six cards with borders, hover lift and a "Parts I–III" label | a contents list is a list; the decoration was doing the grouping |
| rounded corners, shadows, hover transitions | 3px where needed, otherwise square |
| the "Edit page" link and the previous/next cards on the landing page | the landing page is not a document in the repository |
| sans-serif body on the landing page and in the book | the book is read, not scanned: serif body, sans headings, both at one size step |

What is left on the landing page: a metadata line, the title, one paragraph, five plain links, a
two-column contents list generated from the sidebar, four short sections separated by rules, one
quoted code sample, and a footer that states the site's own terms. The reading column is 46rem of
serif; the sidebar is a table of contents with no boxes; the code blocks are square.

Two defects the pass found and fixed: the dark theme was painting an ink-black logomark on a
near-black bar (`mark-a.svg` hard-codes `#16181d`; a light variant is now supplied to Starlight), and
the landing page was rendering Starlight's page title *and* a second `h1` of its own — the page now
uses the framework's single `h1` and styles it, which is also what the audit wants.

The site audit is unchanged at 133 pages, 0 findings; all nine checks remain green.

## 19. An official website, with the documentation as one part of it

Two design passes were rejected because they were the same mistake twice: they treated the front page
as the book's table of contents. An official website is not a documentation index — the documentation
is one of its sections, beside the language, the specification editions and the project.

The site now has that shape:

| Page | What it is |
| :--- | :--- |
| `/` | the official home: what the language is for, why it exists, where it stands, a sample, what the project has shipped recently |
| `/learn/` | a reading path through the book, nine steps, no appendices required |
| `/docs/` | the documentation hub: the book by part and chapter count, reference, evidence, project record, other formats |
| `/specification/` | the three texts (web, product, third-edition delta), what is normative, how change is governed, status |
| `/project/` | the project's own record: state, the documents, the nine checks, publishing |
| `/book/…`, `/project/…` | the pages themselves — the book and the repository's documents |

The header is now a site header: brand, five destinations, search, theme, repository. The book's
sidebar appears only inside the documentation. A site footer lists documentation, language, evidence
and project links on every page.

Four defects this restructure produced, and what each teaches:

| # | Defect | Cause | Fix |
| ---: | :--- | :--- | :--- |
| 1 | Every page rendered as a blank sheet with a vertically-centred header | the component's root class was `header`, which is also Starlight's page-frame grid: the global rule flattened the grid the layout depends on | renamed to `.site-header`; the frame keeps its own class untouched |
| 2 | 289 dead links across the four new pages | slugs are generated (`v22.0` → `v220`, `43–52` → `43-52`), and hand-written guesses do not survive a slugifier | every `href` in the new pages resolved against the built tree, and rewritten where it missed — 17 links |
| 3 | `docs.md` printed its own `import LpContents from …` as body text | imports need MDX; the file was Markdown | the four new pages are `.mdx` |
| 4 | The contents list vanished from the documentation hub | consequence of 3 — the component was never imported, so nothing rendered | same fix; the hub now lists 17 parts with chapter counts, generated from the sidebar |

State after the pass: 137 pages, site audit 0 findings, inventory 0 findings, all nine checks green.
The build is unchanged in every other respect — the book, the PDF, the gates and the registers are
untouched, because the website is a view of them, not a second source.

## 20. The site, recreated: a design system written first, and nine defects the screenshots found

The whole visual design was rejected a third time, and correctly: passes 17–19 were layout work on top
of a surface that had never been decided. This pass wrote the surface down first — type, colour, rules,
spacing — and then rebuilt every page against it.

**The system.** One accent (`#1f5f8b`, lightened to `#7cb6dd` for dark), one paper, one ink, one rule,
square corners, no shadows, no gradients, no icons in boxes. Three self-hosted variable faces — Inter for
interface, Source Serif 4 for prose at 1.15rem/1.72 on a 46rem measure, JetBrains Mono for labels,
numbers and code — 204 KB total in `web/public/fonts/`, so the site makes no external request at runtime.
The header is a dark band in both themes, full width, with the five destinations in it; the footer is a
dark band with four columns of links and one line of generated counts. The book keeps its reading
surface: serif prose, hairline rules, tables in sans, code in mono.

**What the passes had in common, and why this one is different.** Passes 2 and 3 kept the structure and
tried to repair the look; each repair added another local rule, and the result was a page assembled from
exceptions. This pass deleted `theme.css` and wrote it again as one document with a named set of
components — hero band, fact row, section, three reasons, four-column documentation grid, evidence split
with a report panel, editions list, link list — and the pages were rewritten to those names.

**The landing page** is now a single argument in seven bands: the claim and the eight notations folded
into one (a hand-built SVG, not a stock illustration); the four numbers that matter; why the language
exists; the four ways into the documentation; where it stands, stated as a report rather than a promise;
one example quoted from the book; and the last decade of editions with what each one cost.

**Nine defects, found by looking at screenshots at 1280 and 390 px in both themes.**

| # | Defect | Cause | Fix |
| ---: | :--- | :--- | :--- |
| 1 | the landing page had two `<h1>`s | Starlight prints the page title above the body; the hero has its own heading | `PageTitle` override that renders the title for every page except the one page that draws it |
| 2 | five pages lost their only `<h1>` | that override suppressed the title on `template: splash` — and the hub pages are splash | suppress by route (`entry.id === ''`), not by template; the audit caught it immediately |
| 3 | the header mark was invisible half the time | Starlight swaps the logo by theme; the bar is dark in both | the inverse mark is used in the header unconditionally |
| 4 | every card's text was underlined | the cards *are* links, inside markdown content where links are underlined | anchors inside the landing page get no decoration; hover underlines |
| 5 | the primary button was a blank white rectangle | `.home a` reset the colour of every anchor, including buttons | button colours are scoped to `.home .btn--*` |
| 6 | the footer was a band on the front page and a block on the others | the band was sized to the prose column | full-bleed band everywhere, grown to the main pane on pages that have a sidebar |
| 7 | prose ran 1070 px wide on pages with no sidebar | Starlight widens the content column when there is no sidebar; the measure variable never applied | paragraphs, list items and headings keep the 46rem measure; tables and contents grids use the column |
| 8 | the mobile header had no navigation at all | the five destinations were hidden below 62rem and nothing replaced them | a two-row grid: brand and controls, then the five words as a scrolling strip with a fade; `--sl-nav-height` declares the two-row height so Starlight reserves exactly that much |
| 9 | book pages scrolled sideways on a phone | a wide table and the footer's negative margin | cells wrap (`overflow-wrap: anywhere`); the footer is grown by the panel's own padding variable |

Two of these (#1, #2) are the same lesson the previous pass learned the hard way: the page frame owns the
heading, and the body may own it only once. The audit's rule — exactly one `<h1>` on every page — is what
turned both into a build failure instead of a shipped defect.

State after the pass: 137 pages, 0 findings; inventory 0 findings; conformance profile unchanged
(`v42-census`, 0 covered, 8 partial, 8 uncovered); T13 48 attributes / 42 parameter keys; gate math PASS;
`./build_all.sh` green end to end. The book, the PDF and the registers are untouched: the website is a
view of them, and this pass changed only the view.

## 21. The number that did not add up: a page that was another page's fragment

§20 left one defect open and called it harmless: `sync.py` reported **140 book pages** while the site
had **123** `book/` routes. Both numbers were printed by the same command, 60 seconds apart, and nothing
failed — which is exactly the shape of a defect that hides. This pass chased it.

**What the number was.** `split_blocks` split the book into pages on any line beginning with `# `. But
`#` is the comment character: inside a fenced listing, `# NOT ADOPTED — tabled under G1a` looks exactly
like a heading. Seventeen such lines were treated as page headings, so seventeen chapters were cut in
half at a comment, and each orphaned tail was written to the front-matter path. The front matter was
written eighteen times; the last write won. The site's front matter page — the page linked as *The book
in one page* from the sidebar on every page — was a hundred lines of §69.2 about a refused `@witness`
clause. The other seventeen fragments had nowhere to go and were dropped.

**What it cost, measured.** 837 lines across 22 pages had been missing from the site since the book was
first published as a site:

| Page | Lines restored |
| :--- | ---: |
| `book/front-matter` | 268 (and its title, which read `NOT ADOPTED — tabled under G1a`) |
| `ch-05` Lexical structure, layout and formatting | 127 |
| `ch-12` Units of measure | 117 |
| `ch-69` Editions 21–22 | 98 |
| `ch-67` Editions 17–19 | 77 |
| `ch-42` Differentiable programming | 50 |
| `ch-11`, `ch-66`, and twelve more | 100 |

The book, the PDF and `book.html` were never affected: they are built from `BOOK.md` directly. Only the
site read through the splitter, so only the site was wrong — and only the site's own numbers disagreed
with itself.

**The fix, in `web/scripts/sync.py`.**

| Change | Why |
| :--- | :--- |
| `split_blocks` tracks ``` fences and cannot see a heading inside one | the cause |
| a page path may be planned only once; a collision stops the build with both titles | the silence: the second write had been winning |
| a heading that is not Part, Chapter or Appendix may be the front matter, or a divider with no text (the book has one: `# Appendices`); anything else fails | the book's own structure, stated rather than assumed |
| `one_line` strips leading horizontal rules from a description | the metadata table's first rule was becoming the search snippet |

**The instrument.** Two checks were added to `conformance/site_audit.py`, and both were verified to fail
on the pages as they stood before the fix:

| Check | What it would have said |
| :--- | :--- |
| **11.** a generated page whose code fences do not balance — the signature of a chapter cut at a comment | `front-matter.md`: 1 fence (unbalanced); `ch-69`: 3 fences (unbalanced) |
| **10.** a page with no `<meta name="description">` | passes today; a guard on the generator |
| **12.** a page that does not carry its block of the book: five nine-word passages sampled from `BOOK.md` must each appear in the page's own text | `book/front-matter`: **5 of 5 passages missing** (first: *"— one type system, one module system, one effect"*) |

Check 12 is the one that answers this defect directly rather than by its signature, and getting it to be
true took four corrections, each of which was itself a small lesson:

| Symptom | Cause | Correction |
| :--- | :--- | :--- |
| 91 findings, none of them real | an anchor that spanned a heading, a table or a list boundary is contiguous in one form and not in the other | anchors are taken from inside single paragraphs, and one list item is one paragraph |
| 14 findings | comparing word totals: tables, link syntax and emphasis do not count alike in Markdown and in HTML | passages are compared, not counts |
| 10 findings | the renderer curls quotes and the source does not (`guarantee's` vs `guarantee’s`) | both sides are folded to one typography before comparing |
| 2 findings | `prose_of` was stripping `_` and `~` as emphasis, turning `drop_oldest` into `dropoldest` and `~100 ms` into `100 ms` | the book uses asterisks for emphasis; identifiers and approximations keep their characters |

The instrument was then made to fail on purpose, twice: deleting one paragraph from a chapter page gives
one finding, and replacing the front matter page with its pre-fix text gives `5 of 5 passages from its
block are missing`. An instrument that has never failed is an instrument nobody has tested.

A visual defect was found while checking the repair: the front matter's metadata table had its first
column crushed to `Attr ibut e`, because `overflow-wrap: anywhere` was applied at every width and shrank
the column's intrinsic size. It now applies only below 46rem, where a table actually needs to wrap; the
test that caught the crushed column is a screenshot at 1280 px, and the test that the fix did not
reintroduce sideways scrolling on a phone is the same page at 390 px.

State after the pass: 123 book pages planned, 123 written, 137 pages published, 0 findings; inventory 0
findings; profile `v42-census` (0 covered, 8 partial, 8 uncovered); T13 48 / 42; gate math PASS;
`./build_all.sh` green; upload archive 647 entries, 17.2 MB.

The archive's SHA-256 is printed by the run and is deliberately not stored here: `AUDIT.md` travels in
the archive, so writing the hash into it changes the hash. The digest in `MANIFEST.txt`, inside the zip,
is the one to compare.
