#!/usr/bin/env python3
"""T4 - effect soundness and delegation reach (S4, S14), checked as algebra.

Specified by: Appendix O.3 (class T4), Ch. 19 (effects), Ch. 20 (capabilities,
attenuation, delegation, revocation), S4 and S14 in the ledger.

What this is: a *model* of the rules the book states - a capability tree with
effect sets, depths and a revocation point - checked against six laws over
randomly generated programs. What it is not: a type checker for BetterScript.
The model is written from the normative text, not from an implementation,
because none exists; a model that agrees with the text is evidence about the
text, and nothing more.

The buggy model is kept on purpose. A law that no plausible mistake can violate
is not worth stating, so the suite carries the classic error - composing
delegation depth by addition instead of minimum - and requires the check to
catch it with a witness.
"""
import json
import random

ATOMS = ["pure", "io", "net", "db", "ui", "priv", "alloc", "time", "rand"]
SEED = 2024


def canon(atts):
    return frozenset(atts)


def join(a, b):
    return canon(a) | canon(b)


def subsumes(a, b):
    """a grants at least b."""
    return canon(b) <= canon(a)


# ---------------------------------------------------------------- the model
class Cap:
    __slots__ = ("name", "effects", "depth", "parent", "revoked")

    def __init__(self, name, effects, depth, parent=None):
        self.name = name
        self.effects = canon(effects)
        self.depth = depth
        self.parent = parent
        self.revoked = False


def attenuate(cap, effects, requested_depth, name):
    """Handing down authority: effects may only shrink, depth may only shrink."""
    eff = canon(effects) & cap.effects
    return Cap(name, eff, min(cap.depth, requested_depth), cap)


def attenuate_depth_sum(cap, effects, requested_depth, name):
    """The mistake: delegation depth composed by addition."""
    eff = canon(effects) & cap.effects
    return Cap(name, eff, cap.depth + requested_depth, cap)


def revoke(cap):
    cap.revoked = True


def live_effects(cap, depth_sum_off=False):
    """Effects actually reachable from a capability, honouring revocation and depth."""
    seen, total = set(), canon([])
    node = cap
    while node is not None and node.name not in seen:
        seen.add(node.name)
        if not node.revoked:
            total = total | node.effects
        node = node.parent
    if cap.revoked or cap.depth <= 0:
        return canon([])
    return total


# ------------------------------------------------------------------- checks
def l1_join_laws(rng):
    fails = []
    for _ in range(120):
        a = frozenset(rng.sample(ATOMS, rng.randint(0, 4)))
        b = frozenset(rng.sample(ATOMS, rng.randint(0, 4)))
        c = frozenset(rng.sample(ATOMS, rng.randint(0, 4)))
        if join(join(a, b), c) != join(a, join(b, c)):
            fails.append(("L1 assoc", a, b, c))
        if join(a, b) != join(b, a):
            fails.append(("L1 comm", a, b, c))
        if join(a, a) != canon(a):
            fails.append(("L1 idem", a, b, c))
    return fails


def l2_attenuation_monotone(rng, builder=attenuate):
    fails = []
    for _ in range(120):
        root = Cap("root", rng.sample(ATOMS, rng.randint(1, 5)), rng.randint(1, 4))
        want = frozenset(rng.sample(ATOMS, rng.randint(0, 5)))
        child = builder(root, want, rng.randint(1, 4), "child")
        if not subsumes(root.effects, child.effects):
            fails.append(("L2 effects grew", sorted(root.effects), sorted(child.effects)))
        if not live_effects(child) <= live_effects(root):
            fails.append(("L2 reach grew", sorted(live_effects(root)), sorted(live_effects(child))))
    return fails


def l3_composition(rng):
    """attenuate(attenuate(c,a),b) == attenuate(c, a&b).

    The first version of this law wrote `a|b` on the right-hand side, which is
    the union of what two successive attenuations are allowed *to keep*, not the
    set they both narrow to. The check failed on the first run, and the model was
    right - the law was wrong. Successive attenuation is intersection.
    """
    fails = []
    for _ in range(120):
        root = Cap("root", rng.sample(ATOMS, rng.randint(1, 6)), 4)
        a = frozenset(rng.sample(ATOMS, rng.randint(0, 6)))
        b = frozenset(rng.sample(ATOMS, rng.randint(0, 6)))
        two = attenuate(attenuate(root, a, 2, "x"), b, 1, "y")
        one = attenuate(root, a & b, 1, "y")
        if two.effects != one.effects:
            fails.append(("L3 effects", sorted(a), sorted(b)))
        if two.depth != one.depth:
            fails.append(("L3 depth", two.depth, one.depth))
    return fails


def l4_depth_never_grows(rng, builder=attenuate):
    """S14: delegation reach is bounded by a depth that delegation cannot increase."""
    fails = []
    for _ in range(200):
        root = Cap("root", rng.sample(ATOMS, 2), rng.randint(1, 3))
        cap = root
        for i in range(rng.randint(1, 4)):
            cap = builder(cap, cap.effects, rng.randint(0, 3), "d%d" % i)
            if cap.depth > root.depth:
                fails.append(("L4 depth grew", root.depth, cap.depth))
    return fails


def l5_revocation_dominates(rng):
    """Revocation is monotone: after it, the reach can only shrink - never regrow."""
    fails = []
    for _ in range(120):
        root = Cap("root", rng.sample(ATOMS, rng.randint(1, 5)), 3)
        child = attenuate(root, root.effects, 2, "child")
        before = live_effects(child)
        revoke(child)
        after_first = live_effects(child)
        after_second = live_effects(child)
        if not after_first <= before:
            fails.append(("L5 grew after revoke", sorted(before), sorted(after_first)))
        if after_second != after_first:
            fails.append(("L5 revocation not stable", sorted(after_first), sorted(after_second)))
        if after_first:
            fails.append(("L5 revoked capability still reachable", sorted(after_first)))
    return fails


def l6_closure(rng):
    """No capability can name an effect its root never declared."""
    fails = []
    for _ in range(120):
        declared = frozenset(rng.sample(ATOMS, rng.randint(1, 4)))
        root = Cap("root", declared, 3)
        cap = attenuate(root, frozenset(ATOMS), 2, "child")
        if not cap.effects <= declared:
            fails.append(("L6 effect appeared from nowhere", sorted(cap.effects - declared)))
    return fails


def run(tag="run"):
    rng = random.Random(SEED)
    checks = [
        ("L1 join is a join", l1_join_laws(rng)),
        ("L2 attenuation is monotone", l2_attenuation_monotone(rng)),
        ("L3 attenuation composes", l3_composition(rng)),
        ("L4 delegation depth never grows", l4_depth_never_grows(rng)),
        ("L5 revocation dominates", l5_revocation_dominates(rng)),
        ("L6 effect closure", l6_closure(rng)),
    ]
    failures = [{"law": n, "witness": f[0]} for n, fs in checks for f in fs]

    # the suite must be able to fail: the depth-by-addition model must be caught
    rng2 = random.Random(SEED)
    buggy = l4_depth_never_grows(rng2, builder=attenuate_depth_sum)
    caught = len(buggy) > 0
    witness = buggy[0] if buggy else None

    verdict = "PASS" if not failures and caught else "FAIL"
    report = {
        "class": "T4",
        "tag": tag,
        "verdict": verdict,
        "laws_checked": len(checks),
        "cases": 120 * 4 + 200 + 120,
        "failures": failures,
        "buggy_model_caught": caught,
        "witness": witness,
        "limits": "a model of the stated rules, not a type checker; one author; "
                  "effects are an abstract atom set, not the declared families of Appendix D",
    }
    json.dump(report, open("t4_%s.json" % tag, "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d laws, %d cases, buggy model %s"
          % (r["class"], r["verdict"], r["laws_checked"], r["cases"],
             "caught" if r["buggy_model_caught"] else "MISSED"))
    if r["failures"]:
        for f in r["failures"][:4]:
            print("  failure:", f)
