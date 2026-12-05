#!/usr/bin/env python3
"""T3 - ownership soundness (S3), checked as a resource state machine.

Specified by: Appendix O.3 (class T3), Ch. 18 (ownership, borrowing, lenses),
Ch. 19 (linear resources), S3 in the ledger.

What this is: the book's five ownership rules compiled into an operational model
over *operation sequences* - move, use, borrow, release, drop - and checked
against (a) the fixtures the chapter argues from, (b) random sequences, and
(c) an independent oracle that recomputes the verdict from the whole history
rather than from an incremental state.

What it is not: a borrow checker. There are no lifetimes, no regions, no lenses,
and no field-level precision. The limits are printed with the verdict, because
an ownership check that does not say what it ignores is worse than none.
"""
import json
import random

SEED = 918

FIXTURES = [
    # (name, operations, expected verdict, the rule the chapter states)
    ("move then use",
     [("let", "a"), ("move", "a", "b"), ("use", "a")],
     "reject", "a moved value has no owner to read (Ch. 18.2)"),
    ("move then use the new owner",
     [("let", "a"), ("move", "a", "b"), ("use", "b")],
     "accept", "ownership transferred; the new owner is usable"),
    ("two mutable borrows",
     [("let", "a"), ("borrow_mut", "a"), ("borrow_mut", "a")],
     "reject", "at most one mutable borrow (Ch. 18.3)"),
    ("shared borrows coexist",
     [("let", "a"), ("borrow_shared", "a"), ("borrow_shared", "a"), ("use", "a")],
     "accept", "shared borrows are additive; reads do not conflict"),
    ("shared then mutable",
     [("let", "a"), ("borrow_shared", "a"), ("borrow_mut", "a")],
     "reject", "a mutable borrow while shared borrows are live"),
    ("move while borrowed",
     [("let", "a"), ("borrow_shared", "a"), ("move", "a", "b")],
     "reject", "an owner may not move while borrowed"),
    ("drop while borrowed",
     [("let", "a"), ("borrow_shared", "a"), ("drop", "a")],
     "reject", "an owner may not be dropped while borrowed"),
    ("linear resource dropped twice",
     [("let", "a", "linear"), ("drop", "a"), ("drop", "a")],
     "reject", "a linear resource is consumed exactly once (Ch. 19.1)"),
    ("linear resource leaked",
     [("let", "a", "linear")],
     "reject", "an unconsumed linear resource is a leak (Ch. 19.1)"),
    ("linear resource consumed once",
     [("let", "a", "linear"), ("use", "a"), ("drop", "a")],
     "accept", "the obligation is discharged exactly once"),
    ("affine resource may be leaked",
     [("let", "a"), ("use", "a")],
     "accept", "only a linear binding carries the drop obligation"),
    ("self move",
     [("let", "a"), ("move", "a", "a"), ("drop", "a")],
     "reject", "a move needs a destination that is not its source"),
    ("borrow released, then moved",
     [("let", "a"), ("borrow_shared", "a"), ("release", "a"), ("move", "a", "b")],
     "accept", "a released borrow no longer conflicts"),
]

RULES = ["use-after-move", "double mutable borrow", "shared/mutable overlap",
         "move while borrowed", "drop while borrowed", "double drop", "leak"]


class Checker:
    """Incremental state machine: per variable, a small record of what is true now."""

    def __init__(self):
        self.state = {}

    def _get(self, v):
        return self.state.setdefault(v, {"alive": True, "moved": False, "shared": 0,
                                        "mut": False, "linear": False})

    def step(self, op, report):
        kind = op[0]
        if kind == "let":
            v = op[1]
            linear = len(op) > 2 and op[2] == "linear"
            if v in self.state:
                report.append(("let of an existing variable", v))
            self.state[v] = {"alive": True, "moved": False, "shared": 0,
                             "mut": False, "linear": linear}
            return None
        v = self._get(op[1])
        if kind == "use":
            if v["moved"] or not v["alive"]:
                return "use-after-move"
            if v["mut"]:
                return "use while mutably borrowed"
            return None
        if kind == "move":
            if op[1] == op[2]:
                return "self-move"
            dst = self._get(op[2])
            if v["moved"] or not v["alive"]:
                return "use-after-move"
            if v["shared"] or v["mut"]:
                return "move while borrowed"
            v["moved"] = True
            v["alive"] = False
            # the obligation travels with the value
            dst.update({"alive": True, "moved": False, "linear": v["linear"]})
            return None
        if kind == "borrow_shared":
            if v["moved"] or not v["alive"]:
                return "use-after-move"
            if v["mut"]:
                return "shared/mutable overlap"
            v["shared"] += 1
            return None
        if kind == "borrow_mut":
            if v["moved"] or not v["alive"]:
                return "use-after-move"
            if v["mut"] or v["shared"]:
                return "double mutable borrow" if v["mut"] else "shared/mutable overlap"
            v["mut"] = True
            return None
        if kind == "release":
            if v["shared"] > 0:
                v["shared"] -= 1
            elif v["mut"]:
                v["mut"] = False
            else:
                return "release without a borrow"
            return None
        if kind == "drop":
            if v["moved"] or not v["alive"]:
                return "double drop"
            if v["shared"] or v["mut"]:
                return "drop while borrowed"
            v["alive"] = False
            v["dropped"] = True
            return None
        raise ValueError(kind)


class Oracle:
    """Independent verdict: replay the whole prefix and decide from the history."""

    def verdict(self, ops):
        live, dropped, borrows, linear = {}, set(), [], set()
        for i, op in enumerate(ops):
            kind = op[0]
            if kind == "let":
                if op[1] in live:
                    return "reject"
                live[op[1]] = True
                linear.add(op[1]) if len(op) > 2 and op[2] == "linear" else None
            elif kind == "use":
                if op[1] not in live or op[1] in dropped:
                    return "reject"
                if any(b[0] == op[1] and b[1] == "mut" for b in borrows):
                    return "reject"
            elif kind == "move":
                if op[1] not in live or op[2] in live or any(b[0] == op[1] for b in borrows):
                    return "reject"
                lin = op[1] in linear
                del live[op[1]]
                linear.discard(op[1])
                live[op[2]] = True
                if lin:
                    linear.add(op[2])
            elif kind == "borrow_shared":
                if op[1] not in live or any(b[0] == op[1] and b[1] == "mut" for b in borrows):
                    return "reject"
                borrows.append((op[1], "shared"))
            elif kind == "borrow_mut":
                if op[1] not in live or any(b[0] == op[1] for b in borrows):
                    return "reject"
                borrows.append((op[1], "mut"))
            elif kind == "release":
                if not any(b[0] == op[1] for b in borrows):
                    return "reject"
                for j, b in enumerate(borrows):
                    if b[0] == op[1]:
                        del borrows[j]
                        break
            elif kind == "drop":
                if op[1] not in live or op[1] in dropped or any(b[0] == op[1] for b in borrows):
                    return "reject"
                del live[op[1]]
                dropped.add(op[1])
        # leak: every *linear* binding must be consumed exactly once
        for v in live:
            if v in linear and v not in dropped:
                return "reject"
        return "accept"


def run_sequence(ops):
    c = Checker()
    report = []
    for op in ops:
        why = c.step(op, report)
        if why:
            return "reject", why
    if report:
        return "reject", report[0][0]
    for v, st in c.state.items():
        if st.get("linear") and st.get("alive") and not st.get("dropped"):
            return "reject", "leak"
    return "accept", "ok"


def gen_sequence(rng):
    n = rng.randint(2, 6)
    vars_ = ["a", "b", "c"][: rng.randint(1, 3)]
    ops = []
    for v in vars_:
        ops.append(("let", v, "linear") if rng.random() < 0.3 else ("let", v))
    for _ in range(n):
        kind = rng.choice(["use", "move", "borrow_shared", "borrow_mut", "release", "drop"])
        if kind == "move":
            src, dst = rng.sample(vars_, 2) if len(vars_) > 1 else (vars_[0], "z")
            ops.append(("move", src, dst))
        else:
            ops.append((kind, rng.choice(vars_)))
    for v in vars_:
        ops.append(("drop", v))
    return ops


def run(tag="run"):
    failures = []
    for name, ops, expected, rule in FIXTURES:
        got, why = run_sequence(ops)
        if got != expected:
            failures.append({"fixture": name, "expected": expected, "got": got, "reason": why})
        oracle = Oracle().verdict(ops)
        if oracle != expected:
            failures.append({"fixture": name, "oracle": oracle, "expected": expected})

    rng = random.Random(SEED)
    disagreements, checked = 0, 0
    for _ in range(600):
        ops = gen_sequence(rng)
        checked += 1
        a, why = run_sequence(ops)
        b = Oracle().verdict(ops)
        if a != b:
            disagreements += 1
            if len(failures) < 6:
                failures.append({"sequence": ops, "checker": a, "oracle": b, "reason": why})

    # the mistake: a checker that allows use-after-move
    class Loose(Checker):
        def step(self, op, report):
            if op[0] == "use":
                return None
            return Checker.step(self, op, report)

    caught = 0
    for name, ops, expected, rule in FIXTURES:
        if expected == "reject":
            c = Loose()
            rep = []
            verdict = "accept"
            for op in ops:
                if c.step(op, rep):
                    verdict = "reject"
                    break
            if verdict == "accept":
                caught += 1

    verdict = "PASS" if not failures and disagreements == 0 and caught > 0 else "FAIL"
    report = {
        "class": "T3",
        "tag": tag,
        "verdict": verdict,
        "fixtures": len(FIXTURES),
        "random_sequences": checked,
        "disagreements": disagreements,
        "loose_checker_caught": caught,
        "failures": failures[:6],
        "limits": "no lifetimes or regions; one variable namespace; linearity modelled as "
                  "must-drop-once; five rules, not the full 18-class corpus of section 68.4",
    }
    json.dump(report, open("t3_%s.json" % tag, "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d fixtures, %d random sequences, %d disagreements, loose checker caught %d"
          % (r["class"], r["verdict"], r["fixtures"], r["random_sequences"],
             r["disagreements"], r["loose_checker_caught"]))
    for f in r["failures"][:4]:
        print("  failure:", f)
