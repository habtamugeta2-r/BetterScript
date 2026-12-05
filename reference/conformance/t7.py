"""T7 - canonical agreement and discrimination.

Two checks, and the second is the one that matters:

1. AGREEMENT   - A and B produce byte-identical canonical forms for every
                 fixture (S13's "iff" claim, from the implementation side).
2. DISCRIMINATION - the corpus's `differs_from` pairs must NOT hash equal.
                 A canonical form that collapses everything passes agreement
                 and is useless; without this check the test would pass a
                 function that returns a constant.

A disagreement is a finding. Rule I4 (section 69.1) says the specification is
at fault until it says which form is normative; the finding is recorded, the
appendix is amended, and the run is repeated. Both runs are kept.
"""
import os

# every path in this kit is relative to the kit, not to the caller's cwd
os.chdir(os.path.dirname(os.path.abspath(__file__)))

import json
import sys

import canon_a
import canon_b


def run(tag):
    corpus = json.load(open("corpus/types.json"))
    by_id = {t["id"]: t for t in corpus["types"]}
    rows, disagreements = [], []
    for t in corpus["types"]:
        a = canon_a.canonical_bytes(t)
        b = canon_b.canonical_bytes(t)
        rows.append({"id": t["id"], "fp_a": canon_a.fingerprint(t),
                     "fp_b": canon_b.fingerprint(t), "agree": a == b})
        if a != b:
            disagreements.append({"id": t["id"],
                                  "canon_a": a.decode("utf-8")[:160],
                                  "canon_b": b.decode("utf-8")[:160]})

    agree_failures, disc_failures = [], []
    for x, y in corpus["expect"]["same_as"]:
        if canon_a.fingerprint(by_id[x]) != canon_a.fingerprint(by_id[y]):
            agree_failures.append({"pair": [x, y], "expected": "same"})
    for x, y in corpus["expect"]["differs_from"]:
        if canon_a.fingerprint(by_id[x]) == canon_a.fingerprint(by_id[y]):
            disc_failures.append({"pair": [x, y], "expected": "different"})

    report = {
        "check": "T7 canonical agreement and discrimination",
        "run": tag,
        "fixtures": len(rows),
        "rows": rows,
        "implementation_disagreements": disagreements,
        "same_as_failures": agree_failures,
        "discrimination_failures": disc_failures,
        "verdict": "PASS" if not disagreements and not agree_failures and not disc_failures else "FAIL",
        "limit": "both implementations are by one author: I2 (clean-room) is not satisfied, "
                 "so this is a self-consistency run, not the independence run of section 69.1",
    }
    json.dump(report, open("t7_%s.json" % tag, "w"), indent=1)
    print("[%s] verdict: %s" % (tag, report["verdict"]))
    print("  fixtures:", len(rows), " A/B disagreements:", len(disagreements),
          " same-as failures:", len(agree_failures),
          " discrimination failures:", len(disc_failures))
    for d in disagreements:
        print("   disagree on %-14s A=%s" % (d["id"], d["canon_a"]))
        print("   %-24s B=%s" % ("", d["canon_b"]))
    for f in agree_failures + disc_failures:
        print("   ", f)
    return report


if __name__ == "__main__":
    run(sys.argv[1] if len(sys.argv) > 1 else "run")
