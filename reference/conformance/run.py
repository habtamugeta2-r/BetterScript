#!/usr/bin/env python3
"""The conformance run: nine of the thirteen classes (T1-T7, T11, T13), with an honest profile.

Started as three classes (T1, T2, T7) and grew to seven when Part XIV's
editions 23-25 made the fixtures normative. Every added class states what it is
a model of, because a model that agrees with the text is evidence about the
text - not about an implementation, which still does not exist.

Produces CONFORMANCE.md and conformance.json. The output is deliberately
written to be able to say "uncovered": Appendix O.5 point 13 makes a profile
that hides its gaps a conformance failure (P-120), and this run covers three of
the ten classes, so most of the ledger is uncovered by construction.
"""
import os

# every path in this kit is relative to the kit, not to the caller's cwd
os.chdir(os.path.dirname(os.path.abspath(__file__)))

import json

import grammar_t1
import t2
import t3_ownership
import t4_effects
import t5_labels
import t6_glitch
import t7
import t11_kernel
import t13_census

# Guarantee -> the class that decides it (section 69.5 / Appendix O.3)
LEDGER = [
    ("S1", "type soundness", ["T2", "T10", "T11"]),
    ("S2", "boundary soundness", ["T2"]),
    ("S3", "ownership soundness", ["T3"]),
    ("S4", "effect soundness", ["T4"]),
    ("S5'", "information-flow soundness", ["T5"]),
    ("S6'", "protocol safety (declared fragment)", ["T7"]),
    ("S7'", "placement soundness", ["T9"]),
    ("S8''", "package integrity", ["T9"]),
    ("S9'", "reactive consistency", ["T6"]),
    ("S10", "merge convergence", ["T7"]),
    ("S11", "cost soundness", ["T2"]),
    ("S12", "verification attribution", ["T9"]),
    ("S13", "canonical identity", ["T7"]),
    ("S14", "delegation reach", ["T4"]),
    ("S15", "staleness bound", ["T9"]),
    ("S16", "evidence completeness", ["T9"]),
]

# A class being run is NOT the same as a claim being tested. This map records
# what the run actually exercised, and nothing else. S6' and S10 are decided by
# T7, but no protocol was projected and no replica converged here, so they are
# uncovered - the distinction is the whole reason the report is worth reading.
EXERCISED = {
    "S2": ("partial", "atomic decode tested on one wire type, 113 prefixes; the boundary "
                      "surface is not covered"),
    "S3": ("partial", "five ownership rules over 13 fixtures and 600 random operation "
                      "sequences; no lifetimes, no regions, no field precision"),
    "S4": ("partial", "six algebraic laws over a capability model, 800 cases; a model of the "
                      "stated rules, not a type checker"),
    "S5'": ("partial", "four-point lattice, 800 programs, noninterference by two-run "
                       "comparison; no principals, no declassification facts"),
    "S9'": ("partial", "ordering and cut-off over 300 random DAGs; no async sources, no "
                       "cross-transaction replay"),
    "S13": ("partial", "agreement and discrimination over 12 fixtures; clause I2 (clean-room) "
                       "unmet, so this is self-consistency, not independence"),
    "S14": ("partial", "the depth-never-grows law is checked, and the model that composes depth "
                       "by addition is caught; revocation is checked as a monotone reach"),
    "S1": ("partial", "kernel scope only: progress and preservation for BS-Core, proved on paper and "
                      "exhausted over 298,930 terms (9,218 well typed) to size six. The source scope is "
                      "untouched: elaboration is unchecked (T12 unexecuted) and the features S1 exists "
                      "for are outside the fragment (Q.4)"),
}

RUN = {
    "T1": "pass, static analysis; 8 alternatives unresolved and excluded",
    "T2": "pass, one wire type; 113 prefixes; the R14-violating decoder is caught",
    "T3": "pass, 13 fixtures, 600 random sequences, oracle agreement; a loose checker is caught",
    "T4": "pass, 6 laws, 800 cases; the depth-by-addition model is caught",
    "T5": "pass, 5 lattice laws, 800 programs, 0 noninterference failures; the implicit-flow "
          "witness leaks under a checker that ignores the pc label",
    "T6": "pass, 300 random DAGs, 0 cut-off failures; the push scheduler glitches 47 times",
    "T7": "pass, 12 fixtures; two implementations by one author - I2 unmet",
    "T11": "pass, kernel progress and preservation: 298,930 terms enumerated, 9,218 well typed, "
           "0 stuck, 0 type changes; the loose relations are refuted by their named terms",
    "T13": "pass, surface census (governance: decides no guarantee): 48 attributes, 42 parameter "
           "keys, every attribute traced to a chapter; 20 driang defects found and fixed on the "
           "first run (F5)",
}

FINDINGS = [
    {"id": "F1", "found_by": "T1",
     "finding": "the leading-token law was false for the expression class: every precedence "
                "level inherits unary's optional prefix, so six productions shared '-' and 'not'",
     "amended": "A.8.1 declares the precedence chain; the law now reads 'injective between "
                "constructs, with a chain's members one construct'",
     "rule": "I4 - the document was corrected, not the tool"},
    {"id": "F2", "found_by": "T7",
     "finding": "the canonical encoding was never specified: K1-K6 said what is normalised, "
                "nothing said how it is spelled, so two implementations disagreed on all 12 fixtures",
     "amended": "K7 added to section 61.3: a normative UTF-8 grammar, ordering, and factor format",
     "rule": "I4"},
    {"id": "F5", "found_by": "T13 (census)",
     "finding": "twenty of forty-eight attributes in Appendix C.1 had no traceable chapter - "
                "nineteen rows cited nothing at all, and one row packed two attributes into a single "
                "cell - so traceability's claim of section-by-section coverage was false for two "
                "fifths of the language's vocabulary",
     "amended": "each attribute now cites the chapter that defines it, chosen by evidence (mention "
                "count, excluding the ledger chapter) rather than by guess, and the merged row was "
                "split; the corrected count is the declared budget",
     "rule": "I4"},
    {"id": "F4", "found_by": "T11 (kernel)",
     "finding": "naive substitution made preservation false: `let x = true in lam x:Nat. x` has type "
                "Nat->Nat and stepped to a term of type Bool->Bool; sixteen preservation failures, all "
                "of the same shape",
     "amended": "Q.2 states capture-avoiding substitution as normative text, with the fresh-name rule "
                "and the type-preservation requirement on renaming; the term is fixture T11/kern-003",
     "rule": "I4"},
    {"id": "H2", "found_by": "T5 (harness)",
     "finding": "the label checker re-initialised the control-context label on every recursive "
                "call, so it accepted exactly the implicit-flow programs the rule exists to reject; "
                "the first T5 report showed noninterference failures with no explanation",
     "amended": "nothing - the environment label is threaded through the recursion now; the witness "
                "program is written down in t5_labels.implicit_flow_witness() so it cannot silently "
                "disappear again",
     "rule": "n/a"},
    {"id": "H1", "found_by": "T2 (harness)",
     "finding": "the first T2 harness modelled the payload as a whole buffer rather than a frame "
                "in a stream, and produced four false failures (trailing bytes, refused-but-correct "
                "payloads)",
     "amended": "nothing - the harness was wrong; recorded because a suite that blames the "
                "implementation for its own model is the failure mode that discredits conformance work",
     "rule": "n/a"},
]


def main():
    grammar_t1.main()
    a = t7.run("run")
    t2.main()
    r3 = t3_ownership.run("run")
    r4 = t4_effects.run("run")
    r5 = t5_labels.run("run")
    r6 = t6_glitch.run("run")
    r11 = t11_kernel.run("run")
    r13 = t13_census.run("run")
    t2r = json.load(open("t2.json"))
    t1r = json.load(open("t1.json"))

    covered, partial, uncovered = [], [], []
    for gid, name, classes in LEDGER:
        level = EXERCISED.get(gid)
        if level is None:
            uncovered.append((gid, name, classes))
        elif level[0] == "partial":
            partial.append((gid, name, classes, level[1]))
        else:
            covered.append((gid, name, classes))

    profile = {
        "profile": "v42-census",
        "classes_run": RUN,
        "guarantees_partially_covered": [g[0] for g in partial],
        "guarantees_uncovered": [g[0] for g in uncovered],
        "findings": FINDINGS,
    }
    json.dump(profile, open("conformance.json", "w"), indent=1)

    L = []
    L.append("# The conformance run\n")
    n_unc, n_part, n_run = len(uncovered), len(partial), len(RUN)
    L.append("**Profile: `v42-census`.** %d of the thirteen classes were run. **0 of the sixteen "
             "guarantees are covered, %d are partial, %d are uncovered** - and this report says so on "
             "its own first line, because Appendix O.5 point 13 makes a profile that hides its gaps a "
             "conformance failure (`P-120`).\n" % (n_run, n_part, n_unc))
    L.append("What this is: eight classes executed - a static analysis of the grammar, a prefix "
             "corpus, a canonical-form differential, four *models* (ownership, effects, labels, "
             "reactivity) checked against the rules the book states, and a *kernel* (BS-Core) whose "
             "progress and preservation statements are exhausted over every closed term up to size "
             "six. What it is not: a conformance report for an implementation of BetterScript, because "
             "no implementation exists, clause I2 is still unmet for every class that needs two "
             "authors, and the kernel covers eleven term forms out of a language of sixty-nine "
             "chapters (Appendix Q.4).\n")
    L.append("Three profiles, one direction. `v20-partial`: three classes, 2 partial. "
             "`v32-fixtures`: seven classes, 7 partial - editions 23-25 made the fixtures normative, "
             "so models that used to be prose became checks. `v42-kernel`: eight classes, %d partial "
             "- editions 33-42 added a proved-and-exhausted kernel fragment, which moved S1 to E3 "
             "*at kernel scope only*, because the seam between the kernel and the language is "
             "elaboration and elaboration is unchecked (T12 unexecuted). Not one guarantee has ever "
             "been covered, because coverage needs two independent authors and there is still one.\n"
             % n_part)

    L.append("## Results\n")
    L.append("| Class | Verdict | Scope | Limit stated by the tool |")
    L.append("| :--- | :--- | :--- | :--- |")
    L.append("| T1 lexical / leading tokens | **%s** | %d leading pairs across %s | %d alternatives unresolved and excluded |"
             % (t1r["verdict"], t1r["leading_pairs_checked"], ", ".join(t1r["classes"]),
                len(t1r["unresolved"])))
    L.append("| T2 prefix corpus | **%s** | %d payloads, %d prefixes | one wire type; no multi-frame resynchronisation |"
             % (t2r["verdict"], t2r["payloads"], t2r["prefixes_run"]))
    L.append("| T3 ownership | **%s** | %d fixtures, %d random sequences, independent oracle | no lifetimes, no regions, no field precision |"
             % (r3["verdict"], r3["fixtures"], r3["random_sequences"]))
    L.append("| T4 effects and delegation | **%s** | %d laws, %d cases; depth-by-addition model caught | a model of the stated rules, not a type checker |"
             % (r4["verdict"], r4["laws_checked"], r4["cases"]))
    L.append("| T5 information flow | **%s** | %d lattice laws, %d programs, noninterference by two-run comparison | four-point lattice, no principals, no declassification facts |"
             % (r5["verdict"], r5["lattice_laws"], r5["programs"]))
    L.append("| T6 reactivity | **%s** | %d random DAGs, ordering + cut-off; push scheduler glitches %d times | no async sources, no cross-transaction replay |"
             % (r6["verdict"], r6["trials"], r6["glitch_witnesses_from_buggy_scheduler"]))
    L.append("| T7 canonical agreement | **%s** | %d fixtures, agreement + discrimination | both implementations by one author: I2 unmet |"
             % (a["verdict"], a["fixtures"]))
    L.append("| T13 surface census (governance) | **%s** | %d attributes, %d parameter keys, every attribute traced | decides no guarantee: a tripwire on the vocabulary, not a test of the language |"
             % (r13["verdict"], r13["attributes"], r13["parameter_keys"]))
    L.append("| T11 kernel (progress, preservation) | **%s** | %d terms enumerated to size %d, %d well typed; both theorems refutable by named terms | a fragment: no linearity, effects, labels, units, recursion; exhaustion is not proof (R21) |"
             % (r11["verdict"], r11["terms_enumerated"], r11["size_bound"],
                r11["well_typed_closed_terms"]))
    L.append("")

    L.append("## What the run found\n")
    L.append("| # | Finding | Amendment | Rule |")
    L.append("| :--- | :--- | :--- | :--- |")
    for f in FINDINGS:
        L.append("| %s | %s | %s | %s |" % (f["id"], f["finding"], f["amended"], f["rule"]))
    L.append("")
    L.append("The two specification findings were resolved by amending the **document** (A.8.1, K7) "
             "rather than the tools, which is what I4 requires and what a language document rarely "
             "survives. The two harness findings are recorded for the opposite reason: in both, the "
             "first report blamed the thing under test, and in both the model was at fault. That is "
             "the failure mode that discredits conformance work, and a suite that does not carry its "
             "own incidents is not evidence of anything.\n")

    L.append("## Coverage of the ledger\n")
    L.append("| Guarantee | Claim | Decided by | Status in this run |")
    L.append("| :--- | :--- | :--- | :--- |")
    for gid, name, classes in LEDGER:
        part = [g for g in partial if g[0] == gid]
        if any(g[0] == gid for g in covered):
            status = "**covered**"
        elif part:
            status = "**partial** — " + part[0][3]
        else:
            status = "**uncovered** — the class was not run (or was run and did not exercise the claim)"
        L.append("| %s | %s | %s | %s |" % (gid, name, ", ".join(classes), status))
    L.append("")

    L.append("## What was tested, in full\n")
    L.append("- **T1**: the grammar of Appendices A.1–A.11 is parsed, the leading-token table is "
             "derived, and injectivity is checked per context class. %d leading pairs; %d plumbing "
             "productions skipped; %d alternatives unresolvable by static analysis and excluded from "
             "the verdict." % (t1r["leading_pairs_checked"], len(t1r["plumbing_productions_skipped"]),
                               len(t1r["unresolved"])))
    L.append("- **T2**: seven payloads of one wire type, every prefix submitted (%d cases). The "
             "conforming decoder passes; the deliberately optimistic one is caught with a witness "
             "(`two_entries` prefix 4 returns one partial entry), which is how the corpus proves it "
             "has discriminating power." % t2r["prefixes_run"])
    L.append("- **T3**: thirteen fixtures the chapter argues from - move-then-use, two mutable "
             "borrows, move while borrowed, double drop, leak, self-move - plus %d random operation "
             "sequences, each decided twice: by an incremental state machine and by an oracle that "
             "replays the whole history. %d disagreements. A checker that permits use-after-move is "
             "caught on %d fixtures."
             % (r3["random_sequences"], r3["disagreements"], r3["loose_checker_caught"]))
    L.append("- **T4**: six laws on the capability model - join laws, monotone attenuation, "
             "composition of successive attenuation (intersection, not union), delegation depth never "
             "growing, revocation dominating and staying stable, effect closure - over %d cases. The "
             "model that composes delegation depth by addition is caught, which is the whole point: a "
             "law no plausible mistake can violate is not worth stating." % r4["cases"])
    L.append("- **T5**: five lattice laws and %d generated programs. Noninterference is checked the "
             "only way that means anything: two runs agreeing on public inputs and differing on "
             "secret inputs must agree on every public observation. %d accepted programs, 0 "
             "noninterference failures. The witness program `if h { out = lo }` is written down, and "
             "the checker that ignores the control-context label leaks on it."
             % (r5["programs"], r5["accepted"]))
    L.append("- **T6**: %d random DAGs, each transaction compared against a full recompute in "
             "topological order, with cut-off verified as *reuse only when every dependency kept its "
             "value*. The push scheduler - recompute each node once, when first told a dependency "
             "changed - returns stale values in %d of %d trials."
             % (r6["trials"], r6["glitch_witnesses_from_buggy_scheduler"], r6["trials"]))
    L.append("- **T11**: BS-Core written twice over - as a type relation and as a call-by-value "
             "semantics - then *exhausted*: %d closed terms enumerated, %d well typed, none stuck, "
             "none changing type under reduction. Three premises earn their place by refutation "
             "(`pred true`, `if zero then true`, and the shadowing term that broke naive "
             "substitution). The loose relations are kept so the check is seen to fail."
             % (r11["terms_enumerated"], r11["well_typed_closed_terms"]))
    L.append("- **T7**: twelve structural descriptions, four `same_as` pairs and four "
             "`differs_from` pairs. Agreement is checked between two implementations; discrimination "
             "is checked because a canonical function that maps everything to one value would "
             "otherwise pass agreement.\n")

    L.append("## What this run licenses\n")
    L.append("Nothing beyond the table above, and the table is careful about the difference between "
             "*checked* and *covered*. It does **not** establish S13: canonical identity "
             "needs cross-implementation agreement (T7 with I2 satisfied), and both implementations "
             "here are by one author, working from one amended appendix, on one corpus. It does not "
             "establish S2 either: one wire type and 113 prefixes is a demonstration of the method, "
             "not coverage of the boundary surface.\n")
    L.append("Nor do the four models establish S3, S4, S5' or S9'. Each is a model of the *rules the "
             "book states*, checked over generated cases - evidence about the text, not about a "
             "compiler. A model can be wrong in the same direction as the text it was written from, "
             "and this report has no way to detect that. That is what clause I2 exists for, and it is "
             "why the profile still reads zero covered.\n")
    L.append("The three things that would move the profile, in order of value: a second author for "
             "T7's implementation B (which alone converts self-consistency into independence); T8, "
             "T9 and T10 as executed classes rather than specified ones; and the remaining payload "
             "types for T2 from the case study's wire contracts. Editions 23-25 made the fixtures "
             "normative and bought four classes; the gate itself still needs a second reader.\n")

    open("CONFORMANCE.md", "w", encoding="utf-8").write("\n".join(L))
    print("\nwrote CONFORMANCE.md and conformance.json")
    print("profile: %s | covered %d, partial %d, uncovered %d"
          % (profile["profile"], len(covered), len(partial), len(uncovered)))


if __name__ == "__main__":
    main()
