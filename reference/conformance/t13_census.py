#!/usr/bin/env python3
"""T13 - the surface census: a budget for the language's own vocabulary.

Specified by: Chapter 80 (the outside view), Appendix R.6 (the one-in-one-out
rule), class T13.

Every previous class tests a rule of the language. This one tests the *size* of
the language, because the review of foreign ideas in Chapter 80 found that the
expensive failures in this book's history were all additions, and that a
document which cannot see its own vocabulary growing cannot notice.

Three checks, all against the assembled BOOK.md:

  1. every attribute in Appendix C.1 cites a chapter that exists (a dangling
     citation is the F3 defect class, found here by machine instead of by hand);
  2. every attribute has a parameter list and an effect, and the parameter names
     are counted - that count is the budget;
  3. the declared budget in surface_budget.json is not exceeded.

The census intentionally does not check that changes are *good*. It checks that
they are *visible*, which is the only property a budget can have.
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
BOOK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "BOOK.md")
BUDGET = os.path.join(os.path.dirname(os.path.abspath(__file__)), "surface_budget.json")

DECLARED = {
    # proposals 13-16, from Appendix M.8: all four are net-negative on surface,
    # and none of them is applied. The census prints the promise and the fact
    # that it is unrealised, in that order.
    "attributes_after": None,
    "promised": [
        {"proposal": "P14", "delta_attributes": 0, "delta_parameter_keys": -2,
         "what": "one freshness relation replaces three staleness mechanisms"},
        {"proposal": "P15", "delta_attributes": -1, "delta_parameter_keys": 0,
         "what": "evidence passing replaces explicit effect annotation and reified handlers"},
        {"proposal": "P16", "delta_attributes": 0, "delta_parameter_keys": -4,
         "what": "an in-toto-shaped provenance statement replaces four bespoke ledger fields"},
        {"proposal": "P13", "delta_attributes": 0, "delta_parameter_keys": 0,
         "what": "flow-sensitive borrow checking deletes an exception clause, not a key"},
    ],
    "note": "deltas are promises, not states: nothing here is applied until the gate lifts",
}


def parse_attributes(text):
    rows, dangling = [], []
    in_c1 = False
    chapters = set(int(m) for m in re.findall(r"^# Chapter (\d+)\.", text, re.M))
    for line in text.splitlines():
        if line.startswith("## C.1"):
            in_c1 = True
            continue
        if in_c1 and line.startswith("## C.2"):
            break
        if not in_c1 or not line.startswith("| `@"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        name = cells[0].strip("`")
        params = cells[2]
        effect = cells[3]
        cited = [int(n) for n in re.findall(r"Ch\.?\s*(\d+)", effect)]
        for n in cited:
            if n not in chapters:
                dangling.append((name, n))
        rows.append({"name": name, "parameters": params, "effect": effect,
                     "cited": cited, "has_params": params not in ("", "—", "-")})
    return rows, dangling, chapters


def count_keys(rows):
    keys = set()
    for r in rows:
        if r["has_params"]:
            for p in re.split(r",\s*", r["parameters"].strip("`")):
                p = p.strip().strip("`")
                if p and p not in ("—", "none"):
                    keys.add(p)
    return keys


def run(tag="run"):
    text = open(BOOK, encoding="utf-8").read()
    rows, dangling, chapters = parse_attributes(text)
    keys = count_keys(rows)
    budget = json.load(open(BUDGET)) if os.path.exists(BUDGET) else DECLARED

    failures = []
    if dangling:
        failures.append({"check": "dangling citation", "detail": dangling[:4]})
    for r in rows:
        if not r["effect"]:
            failures.append({"check": "attribute without effect", "detail": r["name"]})
        if not r["cited"]:
            failures.append({"check": "attribute without a chapter citation", "detail": r["name"]})
    if budget.get("attributes") is not None and len(rows) > budget["attributes"]:
        failures.append({"check": "attribute budget exceeded",
                         "detail": "%d > %d" % (len(rows), budget["attributes"])})
    if budget.get("parameter_keys") is not None and len(keys) > budget["parameter_keys"]:
        failures.append({"check": "parameter-key budget exceeded",
                         "detail": "%d > %d" % (len(keys), budget["parameter_keys"])})

    realised = {"attributes": len(rows), "parameter_keys": len(keys)}
    promise = sum(p["delta_parameter_keys"] for p in DECLARED["promised"])
    promise_attr = sum(p["delta_attributes"] for p in DECLARED["promised"])

    if not os.path.exists(BUDGET):
        json.dump({"attributes": len(rows), "parameter_keys": len(keys),
                   "declared_at": "v42.0 (first census)",
                   "note": "the budget is today's count: surface may shrink freely and may not grow "
                           "without a proposal that names what it deletes"},
                  open(BUDGET, "w"), indent=1)

    verdict = "PASS" if not failures else "FAIL"
    report = {
        "class": "T13",
        "tag": tag,
        "verdict": verdict,
        "purpose": "governance: decides no guarantee; guards the vocabulary",
        "attributes": len(rows),
        "parameter_keys": len(keys),
        "chapters_cited": len({n for r in rows for n in r["cited"]}),
        "failures": failures[:6],
        "promised_deltas": {"attributes": promise_attr, "parameter_keys": promise},
        "promised_detail": DECLARED["promised"],
        "limits": "counts what the attribute table declares; cannot see a construct added to a "
                  "chapter without an attribute, cannot judge whether a name is well chosen, and does "
                  "not apply any proposal's reduction",
    }
    # write beside this file, not into whatever directory the caller happened to
    # be in: a report that lands in the repo root is a report that gets committed
    json.dump(report, open(os.path.join(HERE, "t13_%s.json" % tag), "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d attributes, %d parameter keys, %d failures"
          % (r["class"], r["verdict"], r["attributes"], r["parameter_keys"], len(r["failures"])))
    for f in r["failures"][:4]:
        print("  failure:", f)
