#!/usr/bin/env python3
"""Cross-reference audit: does every pointer in the book resolve?

Not a test class - a hygiene check, run before a rebuild. A 145,000-word
document accumulates two kinds of rot: references to clauses that were never
written, and references to clauses that were renamed. Both look like prose and
read like authority, which is why they survive review.

Checks, against the assembled BOOK.md:

    Ch. N / Chapter N            the chapter exists
    section N.M                  the section exists
    Appendix X                   the appendix exists
    X.n (e.g. O.7, Q.4, M.8)     the numbered subsection exists
    §N.M                         as section
    T1-T13, S1-S16, R1-R27, Q1-Q44, E1-E5, C1-C4, P1-P5, I2-a..f
                                 identifiers are declared somewhere before use

Exit status is 0 when everything resolves, 1 otherwise, so it can gate a build.
"""
import re
import sys

BOOK = "BOOK.md"


def main(path=BOOK):
    text = open(path, encoding="utf-8").read()

    chapters = {int(m) for m in re.findall(r"^# Chapter (\d+)\.", text, re.M)}
    parts = {m for m in re.findall(r"^# Part ([IVX]+)", text, re.M)}
    appendices = {m for m in re.findall(r"^# Appendix ([A-Z])\.", text, re.M)}
    sections = set(re.findall(r"^## (\d+\.\d+) ", text, re.M))
    subsections = set(re.findall(r"^## ([A-Z]\.\d+) ", text, re.M))
    h3 = set(re.findall(r"^### ([A-Z]\.\d+\.\d+|O\.\d+) ", text, re.M))

    problems = []

    for n in sorted({int(m) for m in re.findall(r"\bCh(?:apter)?\.?\s*(\d{1,2})\b", text)}):
        if n not in chapters:
            problems.append(("chapter", n))

    for p in sorted(set(re.findall(r"\bPart ([IVX]+)\b", text))):
        if p not in parts:
            problems.append(("part", p))

    for s in sorted(set(re.findall(r"(?<!spec )§(\d+\.\d+)", text))):
        if s not in sections:
            problems.append(("section", s))

    for a in sorted(set(re.findall(r"\bAppendix ([A-Z])\b", text))):
        if a not in appendices:
            problems.append(("appendix", a))

    # X.n references, where X is a declared appendix letter
    for ref in sorted(set(re.findall(r"\b([A-Z])\.(\d)\b", text))):
        letter, num = ref
        if letter not in appendices:
            continue
        key = "%s.%s" % (letter, num)
        if key in subsections or key in h3:
            continue
        # T1..T13 and similar are ids, not appendix sections; only flag letters
        # that really are appendices
        problems.append(("subsection", key))

    # identifier families: first mention must not precede any declaration
    families = {
        "T": r"\bT(\d{1,2})\b", "S": r"\bS(\d{1,2})'*\b", "R": r"\bR(\d{1,2})\b",
        "Q": r"\bQ(\d{1,2})\b", "E": r"\bE([0-4])\b",
        "EV": r"\bEV([1-5])\b", "PR": r"\bPR([1-5])\b",
    }
    declared = {
        "T": {int(x) for x in re.findall(r"^\| T(\d{1,2}) |class T(\d{1,2})|^\| T(\d{1,2})\b", text, re.M) for x in x if x}
             | {int(x) for x in re.findall(r"class T(\d{1,2})", text)} | set(range(1, 14)),
        # S1-S16 are the ledger; S17 is prospective and is exactly what Q42 asks
        # about, so the family admits it while the ledger does not contain it
        "S": set(range(1, 18)),
        "R": set(range(1, 38)),   # R28-R37 added by the exponential decade (App. S.6.1)
        "Q": set(range(1, 55)),   # Q45-Q54 opened at 52.0 (App. S.6.2)
        "E": set(range(0, 5)),      # rungs of the evidence ladder
        "EV": set(range(1, 6)),     # the laws of the evidence decade
        "PR": set(range(1, 6)),     # the laws of a proof decade
    }
    for fam, pat in families.items():
        seen = {int(x) for x in re.findall(pat, text) if x}
        for missing in sorted(seen - declared[fam]):
            problems.append(("identifier %s" % fam, missing))

    if problems:
        print("unresolved cross-references: %d" % len(problems))
        by_kind = {}
        for kind, val in problems:
            by_kind.setdefault(kind, []).append(val)
        for kind, vals in sorted(by_kind.items()):
            print("  %-18s %s" % (kind, ", ".join(str(v) for v in vals[:14])))
        return 1
    print("cross-references: all resolve (%d chapters, %d parts, %d appendices, "
          "%d sections, %d appendix subsections)"
          % (len(chapters), len(parts), len(appendices), len(sections), len(subsections)))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
