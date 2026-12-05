#!/usr/bin/env python3
"""T5 - information-flow soundness (S5'), checked as a lattice plus noninterference.

Specified by: Appendix O.3 (class T5), Ch. 21 (labels, audited declassification),
Part XI P6 (declassification names the tier that saw the secret), S5'.

What this is: a four-point label lattice and a tiny abstract interpreter that
enforces the book's two rules - an assignment may not lower a label, and a
branch condition's label joins into the environment label of everything the
branch writes. Noninterference is then checked the only way that means
anything: two runs that agree on public inputs and differ on secret inputs must
agree on every public observation.

The interpreter that ignores implicit flows is kept, because that is the mistake
people actually make. It type-checks the program the book rejects, and the two
runs then disagree on a public output - a leak, produced rather than asserted.
"""
import json
import random

PUBLIC, INTERNAL, SECRET, REGULATED = 0, 1, 2, 3
NAMES = {PUBLIC: "public", INTERNAL: "internal", SECRET: "secret", REGULATED: "regulated"}
SEED = 511


def join(a, b):
    return max(a, b)


def meet(a, b):
    return min(a, b)


# ------------------------------------------------------------------ lattice
def lattice_laws(rng):
    fails = []
    tiers = [PUBLIC, INTERNAL, SECRET, REGULATED]
    for _ in range(150):
        a, b, c = (rng.choice(tiers) for _ in range(3))
        if join(join(a, b), c) != join(a, join(b, c)):
            fails.append(("join assoc", a, b, c))
        if join(a, b) != join(b, a):
            fails.append(("join comm", a, b, c))
        if join(a, a) != a:
            fails.append(("join idem", a, b, c))
        if meet(join(a, b), a) != a:
            fails.append(("absorption", a, b, c))
        if join(meet(a, b), c) != meet(join(a, c), join(b, c)):
            fails.append(("distributivity", a, b, c))
    return fails


# --------------------------------------------------------------- programs
def gen_program(rng):
    """Straight-line assignments, one branch, one public observation."""
    n = rng.randint(3, 5)
    labels = {("v%d" % i): rng.choice([PUBLIC, INTERNAL, SECRET]) for i in range(n)}
    names = list(labels)
    body, writes = [], []
    for _ in range(rng.randint(2, 5)):
        dst = rng.choice(names)
        src = [rng.choice(names) for _ in range(rng.randint(1, 2))]
        body.append(("assign", dst, src))
    cond = rng.choice(names)
    then_dst = rng.choice(names)
    then_src = [rng.choice(names)]
    body.append(("if", cond, [("assign", then_dst, then_src)], []))
    writes.append(then_dst)
    out = rng.choice(names)
    body.append(("out", out))
    # observe the branch's destination too: this is the shape that leaks when a
    # checker forgets that the condition's label joins into the branch
    body.append(("out", then_dst))
    return labels, body


def check(labels, body, implicit_flows=True, env=PUBLIC):
    """Type the program. Returns (accepted, reason).

    `env` is the label of the control context - the join of every branch
    condition the statement sits under. It must be threaded through the
    recursion; the first version of this function re-initialised it to PUBLIC on
    every recursive call, so the checker accepted exactly the programs the rule
    exists to reject (recorded as H2 in the report).
    """
    for st in body:
        if st[0] == "assign":
            _, dst, srcs = st
            need = max([labels[s] for s in srcs] + [env])
            if labels[dst] < need:
                return False, "assignment to %s (%s) carries %s" % (
                    dst, NAMES[labels[dst]], NAMES[need])
        elif st[0] == "if":
            _, cond, then_b, else_b = st
            inner = join(env, labels[cond]) if implicit_flows else env
            for branch in (then_b, else_b):
                ok, why = check(labels, branch, implicit_flows, env=inner)
                if not ok:
                    return ok, why
        elif st[0] == "declass":
            _, var, tier = st
            if tier is None:
                return False, "declassification of %s names no tier" % var
        elif st[0] == "out":
            pass
    return True, "ok"


def execute(body, values, observations, implicit_flows=True):
    """Run the program on concrete values, recording public observations."""
    env_value_tier = PUBLIC
    for st in body:
        if st[0] == "assign":
            _, dst, srcs = st
            values[dst] = sum(values[s] for s in srcs)
        elif st[0] == "if":
            _, cond, then_b, else_b = st
            branch = then_b if values[cond] % 2 else else_b
            execute(branch, values, observations, implicit_flows)
        elif st[0] == "out":
            _, var = st
            observations.append((var, values[var]))
    return observations


def implicit_flow_witness():
    """The classic leak, written down rather than hoped for.

        secret h, public lo, public out;
        if h { out = lo }          // no flow from h to out, if you ignore the pc
        observe out;

    A checker that ignores the condition's label accepts this; two runs that
    differ only in h then differ in a public observation.
    """
    labels = {"h": SECRET, "lo": PUBLIC, "out": PUBLIC}
    body = [("if", "h", [("assign", "out", ["lo"])], []), ("out", "out")]
    sound_ok, reason = check(labels, body, implicit_flows=True)
    buggy_ok, _ = check(labels, body, implicit_flows=False)
    run_a = execute(body, {"h": 1, "lo": 7, "out": 0}, [], True)
    run_b = execute(body, {"h": 2, "lo": 7, "out": 0}, [], True)
    pub_a = [v for var, v in run_a if labels[var] == PUBLIC]
    pub_b = [v for var, v in run_b if labels[var] == PUBLIC]
    return {
        "program": "if h { out = lo } ; observe out",
        "labels": {k: NAMES[v] for k, v in labels.items()},
        "sound_checker": "rejects: " + reason if not sound_ok else "ACCEPTS (defect)",
        "checker_ignoring_implicit_flows": "accepts" if buggy_ok else "rejects",
        "public_observations": [pub_a, pub_b],
        "leaks": pub_a != pub_b,
    }


def run(tag="run"):
    rng = random.Random(SEED)
    failures = list(("lattice", f[0]) for f in lattice_laws(rng))

    accepted = rejected = 0
    leaks_found, leak_witnesses = 0, []
    for _ in range(400):
        labels, body = gen_program(rng)
        ok, why = check(labels, body)
        if ok:
            accepted += 1
            # noninterference: same public inputs, different secrets, same public outs
            public_vars = [v for v in labels if labels[v] == PUBLIC]
            secret_vars = [v for v in labels if labels[v] != PUBLIC]
            base_a = {v: rng.randint(0, 9) for v in labels}
            base_b = dict(base_a)
            for v in secret_vars:
                base_b[v] = base_a[v] + 3
            for v in public_vars:
                base_b[v] = base_a[v]
            obs_a = execute(body, dict(base_a), [], True)
            obs_b = execute(body, dict(base_b), [], True)
            # only observations of a PUBLIC variable are observations an
            # attacker may make; an internal output is allowed to move
            pub_a = [v for var, v in obs_a if labels[var] == PUBLIC]
            pub_b = [v for var, v in obs_b if labels[var] == PUBLIC]
            if pub_a != pub_b:
                leaks_found += 1
                leak_witnesses.append({"labels": {k: NAMES[v] for k, v in labels.items()},
                                       "public_observations": [pub_a, pub_b]})
        else:
            rejected += 1

    witness = implicit_flow_witness()

    # the mistake: a checker that ignores implicit flows accepts programs that leak
    buggy_leaks = 1 if witness["leaks"] and witness["checker_ignoring_implicit_flows"] == "accepts" else 0
    for _ in range(400):
        labels, body = gen_program(rng)
        ok, _ = check(labels, body, implicit_flows=False)
        if not ok:
            continue
        public_vars = [v for v in labels if labels[v] == PUBLIC]
        secret_vars = [v for v in labels if labels[v] != PUBLIC]
        if not secret_vars:
            continue
        base_a = {v: rng.randint(0, 9) for v in labels}
        base_b = dict(base_a)
        for v in secret_vars:
            base_b[v] = base_a[v] + 3
        for v in public_vars:
            base_b[v] = base_a[v]
        bug_a = [v for var, v in execute(body, dict(base_a), [], False) if labels[var] == PUBLIC]
        bug_b = [v for var, v in execute(body, dict(base_b), [], False) if labels[var] == PUBLIC]
        if bug_a != bug_b:
            buggy_leaks += 1

    verdict = "PASS" if not failures and leaks_found == 0 and buggy_leaks > 0 else "FAIL"
    report = {
        "class": "T5",
        "tag": tag,
        "verdict": verdict,
        "lattice_laws": 5,
        "programs": 800,
        "accepted": accepted,
        "rejected": rejected,
        "noninterference_failures": leaks_found,
        "leaks_from_ignoring_implicit_flows": buggy_leaks,
        "witnesses": leak_witnesses[:2],
        "implicit_flow_witness": witness,
        "failures": failures[:4],
        "limits": "four-point lattice, straight-line arithmetic, one branch; no principals, no "
                  "declassification facts, no downgrading audit trail - only the tier-naming rule",
    }
    json.dump(report, open("t5_%s.json" % tag, "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d programs, %d accepted / %d rejected, buggy checker leaked %d times"
          % (r["class"], r["verdict"], r["programs"], r["accepted"], r["rejected"],
             r["leaks_from_ignoring_implicit_flows"]))
    if r["failures"]:
        print("  failures:", r["failures"][:3])
