# Chapter 72. Editions twenty-six to twenty-eight: the second author

The gate's hard clause has always been I2: two implementations, independent, agreeing. Everything else in the gate is arithmetic that a determined person can grind through. I2 is not arithmetic, because independence is a property of *people*, and a document cannot inspect a person.

The first conformance run is the case in point. T7 ran two implementations and they agreed on twelve of twelve fixtures — after the K7 amendment. The report says, in its own results table, "both implementations by one author: I2 unmet". Two pieces of Python were enough to satisfy the letter of "two implementations" and not remotely enough to satisfy the spirit, because the same person wrote both, from the same amended appendix, in the same afternoon. Editions 26–28 are about what would have to be true for that row to read differently.

## 72.1 Edition 26.0 — independence, defined operationally

**Normative text.** An implementation B is *independent of* implementation A, for the purposes of clause I2, when all of the following hold:

| # | Condition | Why it is checkable |
| :--- | :--- | :--- |
| I2-a | B was written from the document alone: no reading of A's source, tests, commit history, or issue tracker | disclosed, not inspected (§72.2) |
| I2-b | the clean-room window was declared **before** B began, with a start date | a declaration that precedes the work can be disbelieved only by evidence |
| I2-c | B's author was not involved in writing the clauses B implements | authorship of the document is public |
| I2-d | B's author did not run the corpus before B existed | the corpus is published; that it was *not* consulted is disclosed |
| I2-e | any contamination is disclosed in the record, with the date it occurred | contamination is inevitable; concealment is not |
| I2-f | if contamination is disclosed, B forfeits E4 for the affected classes and may re-enter after a new window | a restart is cheap; a false claim is not |

Condition I2-b is the load-bearing one. A window declared afterwards is a narrative; a window declared beforehand is a commitment that can be violated, and violations are what records are for.

**Cost.** The protocol makes the second author slower and worse. B may not use the corpus until it is written, may not look at A's design decisions, and will therefore make different, probably inferior, choices — which is exactly the disagreement the gate wants, because a second implementation that agrees too easily is a second reading of the same mind.

## 72.2 Edition 27.0 — the disclosure form

The clean-room protocol is unenforceable by inspection and honest about it, so the document does the next best thing: it specifies the *form* of the claim.

**Normative text.** Every independence claim is a record with nine fields, published with the profile: window start, window end, what the author read before the window (by title, not by memory), whether the corpus was consulted and when, every contamination event with a date, which classes were affected, whether E4 was forfeited and re-entered, who recorded the disclosure, and an attestation in the author's own words that no undisclosed contamination occurred.

> **Refusal (R19).** No implementation may certify its own independence, and no document may certify it either. The form records a claim; it does not establish one. Clause I2 remains *unmet until a profile exists whose disclosure form is complete* — and completeness is a property of the record, not of the truth.
>
> **This closes Q26** ("what makes two implementations independent, and who certifies it?") **by refusal of the second half.** The document can say what independence is; nothing in the document can certify that it happened. Certification is an institution — a laboratory, a standards body, an auditor with subpoena power — and the book's final word on Q26 is that a language specification is the wrong instrument for the job, and should say so rather than pretend.

The refusal is uncomfortable and it is the point. A specification that could certify independence would be a specification with authority over people, which no document has. What a document can do is make the claim falsifiable: nine fields, published, with dates.

## 72.3 Edition 28.0 — disagreement between people

The corpora of editions 23–25 handle disagreement between *implementations*. Edition 28.0 handles the worse case: two authors reading the same clause and building different things, both faithfully.

The protocol is a three-way record. The D-record gains a third column, and the adjudication has one new rule: **the disputed clause is rewritten to be decidable, or the class is demoted.** Not "clarified" — rewritten, with the ambiguity named in the rationale, because a clause two careful readers can implement differently is ambiguous whether or not anyone can see it yet. If no rewrite makes it decidable, the class drops from E3 to E2 (witness-specified, unexecuted), and the profile prints the demotion in the same sentence as the class's name.

| Situation | Disposition | Effect on the ladder |
| :--- | :--- | :--- |
| A and B agree, corpus agrees | `agreement` | class may reach E4 |
| A and B agree, corpus was wrong | fixture withdrawn; document amended (§71.3) | unchanged after amendment |
| A and B disagree, one is faithful | `check_a` / `check_b` attribution; failing side gets a fixture | unaffected |
| A and B disagree, both faithful | `undetermined` → clause rewritten or class demoted | E3 → E2 if undecidable |
| A and B disagree on a *fixture's* rule | the fixture is at fault; withdraw it | one fixture lost, not a class |

The 28.0 rule has a property its authors did not expect and then kept: **rewriting for decidability usually removes the need for the class.** Three of the twenty-eight fixture families at v25.0 tested clauses that, once rewritten to be decidable, stated something the type system already implied. Those families were retired, and the guarantee they were meant to witness moved down rather than up — a decrease in the number of tests accompanied by an increase in knowledge, which is the only kind of decrease an evidence decade may report.

## 72.4 What the three editions cost

| Edition | Added | Removed | Ledger effect |
| :--- | :--- | :--- | :--- |
| 26.0 | I2-a … I2-f; the operational definition of independence | the informal phrase "independent implementation" from six clauses | Q26 half-closed |
| 27.0 | the nine-field disclosure form; R19 | the implication that a profile can certify itself | refusals 18 → 19 |
| 28.0 | the three-way D-record; decidability-or-demotion | three fixture families that tested implied rules | Q26 closed; Q29 closed |

No production, no diagnostic, no invariant. The decade's third of a decade is a form, a refusal, and a rule for giving up.
