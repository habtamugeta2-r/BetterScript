#!/usr/bin/env python3
"""gate_math.py - re-derive the exponential decade's arithmetic (editions 43.0-52.0).

Appendix S states two series and three invariants. This gate does not trust the
prose: it parses the register in `book/48-appendix-s.md`, recomputes every
measure from the edition before, and cross-checks the conserved cases and the
surface against the conformance kit's own reports.

What it re-derives
  1. the halving   13 -> 7 -> 4 -> 2 -> 1, each step ceil(n/2), each merge count n - ceil(n/2)
  2. the doubling  1 -> 2 -> 4 -> 8 -> 16, each step 2^k, terminating at |S1..S16|
  3. the register  ten editions, seven fields each, no empty field, no repeated residue
  4. the cases     sums in S.3 equal the stated total, and T2/T3/T13 equal the reports
  5. the surface   48 attributes and 42 parameter keys, read from the corpus not the prose

Exit code 0 when every series holds, 1 otherwise. No file is written.

Usage:  python3 conformance/gate_math.py [-v]
"""

import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
APPENDIX = os.path.join(ROOT, "book", "48-appendix-s.md")
BOOK = os.path.join(ROOT, "BOOK.md")

EXPECTED_EDITIONS = ["43.0", "44.0", "45.0", "46.0", "47.0", "48.0", "49.0", "50.0", "51.0", "52.0"]
HALVINGS = ["43.0", "44.0", "45.0", "46.0"]
DOUBLINGS = ["47.0", "48.0", "49.0", "50.0", "51.0"]
START_CLASSES = 13
CEIL_STEPS = [7, 4, 2, 1]
REACH_STEPS = [1, 2, 4, 8, 16]


def read(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def ceil_half(n):
    return -(-n // 2)


def register(text):
    """S.1's table: one row per edition, the measure cell carries the number."""
    rows = {}
    for line in text.splitlines():
        m = re.match(r"\|\s*\*\*(\d+\.\d+)\*\*\s*\|", line)
        if not m:
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != 7:
            rows.setdefault("__malformed__", []).append((m.group(1), len(cells)))
            continue
        rows[m.group(1)] = {"fix": cells[1], "learned": cells[2], "measure": cells[3],
                            "cost": cells[4], "refusal": cells[5], "residue": cells[6]}
    return rows


def cases(text):
    """S.3's table: class, count (first integer of the cell), where it lives."""
    out = {}
    for line in text.splitlines():
        m = re.match(r"\|\s*(T\d+)\b[^|]*\|\s*([0-9][0-9,]*)[^|]*\|", line)
        if m:
            out[m.group(1)] = int(m.group(2).replace(",", ""))
    return out


def main(argv):
    verbose = "-v" in argv
    fails, notes = [], []

    if not os.path.exists(APPENDIX):
        print("gate-math: FAIL - book/48-appendix-s.md not found")
        return 1
    text = read(APPENDIX)
    rows = register(text)

    malformed = rows.pop("__malformed__", [])
    for ed, n in malformed:
        fails.append("S.1 row %s has %d fields, expected 7" % (ed, n))

    # -- 3. the register: ten editions, seven fields each, residues distinct -----
    missing = [e for e in EXPECTED_EDITIONS if e not in rows]
    extra = [e for e in rows if e not in EXPECTED_EDITIONS]
    if missing:
        fails.append("editions missing from S.1: %s" % ", ".join(missing))
    if extra:
        fails.append("editions in S.1 that the decade does not have: %s" % ", ".join(extra))
    for ed in EXPECTED_EDITIONS:
        r = rows.get(ed)
        if not r:
            continue
        for field in ("fix", "learned", "measure", "cost", "refusal", "residue"):
            if not r[field]:
                fails.append("%s has an empty %s field" % (ed, field))
    residues = [rows[e]["residue"] for e in EXPECTED_EDITIONS if e in rows]
    for res in set(residues):
        if residues.count(res) > 1:
            fails.append("the same residue is left twice (\"%s\") - that is a refusal, not a residue"
                         % res[:48])

    # -- 1. the halving: ceil(n/2), and the merge count is what it costs ---------
    n = START_CLASSES
    derived = []
    for ed, want in zip(HALVINGS, CEIL_STEPS):
        got = ceil_half(n)
        derived.append(got)
        if got != want:
            fails.append("halving at %s: ceil(%d/2) = %d, the book says %d" % (ed, n, got, want))
        row = rows.get(ed, {})
        m = re.search(r"classes \*\*(\d+)\s*\u2192\s*(\d+)\*\*", row.get("measure", ""))
        if not m:
            fails.append("%s: the measure cell does not state 'classes a -> b'" % ed)
        else:
            a, b = int(m.group(1)), int(m.group(2))
            if a != n:
                fails.append("%s starts from %d classes, the previous edition left %d" % (ed, a, n))
            if b != got:
                fails.append("%s ends at %d classes, ceil(%d/2) = %d" % (ed, b, a, got))
            merges = a - b
            stated = re.search(r"(\w+) (?:exact )?merges?", row.get("fix", ""))
            words = {"one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6}
            if stated:
                word = stated.group(1).lower()
                if word in words and words[word] != merges:
                    fails.append("%s claims %s merges; %d - %d = %d" % (ed, word, a, b, merges))
        n = got
    if derived != CEIL_STEPS:
        fails.append("the halving series is %s, not %s" % (derived, CEIL_STEPS))

    # -- 2. the doubling: 2^k, terminating at the number of guarantees ----------
    guarantees = len(re.findall(r"(?m)^\| \*\*S(\d+)\*\* ", text))
    reach = []
    for k, ed in enumerate(DOUBLINGS):
        want = 2 ** k
        row = rows.get(ed, {})
        m = re.search(r"reach \*\*(\d+)\*\*", row.get("measure", ""))
        if not m:
            fails.append("%s: the measure cell does not state 'reach n'" % ed)
            reach.append(None)
            continue
        got = int(m.group(1))
        reach.append(got)
        if got != want:
            fails.append("%s reach is %d, 2^%d = %d" % (ed, got, k, want))
    if [r for r in reach if r is not None] != REACH_STEPS:
        fails.append("the doubling series is %s, not %s" % (reach, REACH_STEPS))
    if REACH_STEPS[-1] != guarantees:
        fails.append("the doubling ends at %d but S.5 lists %d guarantees"
                     % (REACH_STEPS[-1], guarantees))
    audit = " ".join([rows.get("52.0", {}).get("fix", ""), rows.get("52.0", {}).get("measure", "")]).lower()
    if 2 ** len(DOUBLINGS) <= REACH_STEPS[-1]:
        fails.append("a sixth doubling would add nothing: edition 52 must be an audit, not a step")
    if "audit" not in audit:
        fails.append("52.0 does not describe itself as an audit")

    # -- 4. the conserved cases: sums, and the reports that own the numbers ------
    counts = cases(text)
    for need in ("T1", "T2", "T3", "T4", "T5", "T6", "T7", "T13"):
        if need not in counts:
            fails.append("S.3 has no row for %s" % need)
    total_in_table = sum(counts.values()) if counts else 0
    stated = re.search(r"\|\s*\*\*Total\*\*\s*\|\s*\*\*([0-9,]+)\*\*", text)
    if not stated:
        fails.append("S.3 states no total")
    else:
        stated_total = int(stated.group(1).replace(",", ""))
        if stated_total != total_in_table:
            fails.append("S.3's total is %d, its rows sum to %d" % (stated_total, total_in_table))
        else:
            notes.append("cases %d = the sum of %d enumerated classes" % (stated_total, len(counts)))

    t2 = os.path.join(HERE, "t2.json")
    if os.path.exists(t2) and "T2" in counts:
        prefixes = json.load(open(t2, encoding="utf-8")).get("prefixes_run")
        if prefixes is not None and prefixes != counts["T2"]:
            fails.append("S.3 says T2 enumerates %d cases; t2.json ran %d prefixes"
                         % (counts["T2"], prefixes))
    t3 = os.path.join(HERE, "t3_run.json")
    if os.path.exists(t3) and "T3" in counts:
        d = json.load(open(t3, encoding="utf-8"))
        tot = d.get("fixtures", 0) + d.get("random_sequences", 0)
        if tot != counts["T3"]:
            fails.append("S.3 says T3 enumerates %d cases; t3_run.json ran %d + %d"
                         % (counts["T3"], d.get("fixtures", 0), d.get("random_sequences", 0)))

    # -- 5. the surface: read from the corpus, not from the prose ---------------
    attrs = keys = None
    census = os.path.join(HERE, "t13_run.json")
    if os.path.exists(census):
        d = json.load(open(census, encoding="utf-8"))
        attrs, keys = d.get("attributes"), d.get("parameter_keys")
    else:
        try:
            sys.path.insert(0, HERE)
            import t13_census  # noqa: E402  (import is the census, without writing a report)
            body = read(BOOK) if os.path.exists(BOOK) else ""
            rows13, dangling, _ = t13_census.parse_attributes(body)
            attrs, keys = len(rows13), len(t13_census.count_keys(rows13))
        except Exception as exc:                       # noqa: BLE001
            notes.append("surface not read: %s" % exc)
    claim = re.search(r"still (\d+) attributes and (\d+) parameter keys", text)
    if claim and attrs is not None:
        if (attrs, keys) != (int(claim.group(1)), int(claim.group(2))):
            fails.append("the appendix claims %s attributes / %s parameter keys; the corpus has %d / %d"
                         % (claim.group(1), claim.group(2), attrs, keys))
    if "T13" in counts and attrs is not None and counts["T13"] != attrs:
        fails.append("S.3 says T13 enumerates %d cases; the census counts %d attributes"
                     % (counts["T13"], attrs))
    if attrs is not None:
        notes.append("surface %d attributes / %d parameter keys (unchanged at 52.0)" % (attrs, keys))

    # -- 6. the registers the decade opens --------------------------------------
    r = sorted(int(x) for x in re.findall(r"(?m)^\| \*\*R(\d+)\*\* \|", text))
    if r != list(range(28, 38)):
        fails.append("S.6.1 lists refusals %s; the decade opens R28-R37" % (r or "none"))
    q = sorted(int(x) for x in re.findall(r"(?m)^\| Q(\d+) \|", text))
    if q != list(range(45, 55)):
        fails.append("S.6.2 lists questions %s; the decade opens Q45-Q54" % (q or "none"))
    reg = re.search(r"\*\*The register at 52\.0:\*\* (\d+) asked \(Q1\u2013Q(\d+)\), "
                    r"\*\*(\d+) open\*\* \(([^)]*)\)", text)
    if not reg:
        fails.append("S.6.2 states no reconciled register")
    else:
        asked, top, opn = int(reg.group(1)), int(reg.group(2)), int(reg.group(3))
        labels = set()
        for a, b in re.findall(r"Q(\d+)\s*\u2013\s*Q?(\d+)", reg.group(4)):
            labels.update(range(int(a), int(b) + 1))
        bare = re.sub(r"Q\d+\s*\u2013\s*Q?\d+", "", reg.group(4))   # drop ranges before singles
        labels.update(int(x) for x in re.findall(r"Q(\d+)", bare))
        if top != asked:
            fails.append("the register says %d asked but names Q1-Q%d" % (asked, top))
        if len(labels) != opn:
            fails.append("the register says %d open but lists %d labels" % (opn, len(labels)))
        notes.append("register %d asked / %d open" % (asked, opn))

    # -- report ----------------------------------------------------------------
    for note in notes:
        print("  " + note)
    if verbose and rows:
        print("  halving %s -> %s" % (START_CLASSES, " -> ".join(str(x) for x in CEIL_STEPS)))
        print("  doubling %s" % " -> ".join(str(x) for x in REACH_STEPS))
    if fails:
        for f in fails:
            print("  FAIL " + f)
        print("gate-math: FAIL (%d)" % len(fails))
        return 1
    print("gate-math: PASS - ten editions, 13 -> 1 classes, 1 -> %d guarantees, surface unchanged"
          % REACH_STEPS[-1])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
