#!/usr/bin/env python3
"""T6 - reactive consistency (S9'), checked as glitch-freedom and cut-off.

Specified by: Appendix O.3 (class T6), Ch. 23 (graph semantics, glitch-freedom,
transactions, cut-off), S9' in the ledger.

What this is: a *model* of the two rules the book states - a transaction
evaluates each node after its dependencies and at most once, and an unchanged
derived value does not notify - checked against random graphs. What it is not:
an implementation of the reactive runtime.

As in T2 and T4, the suite carries the mistake it must catch: a push scheduler
that propagates changes edge by edge in declaration order. That is the standard
way to build a reactive system, it is wrong, and a T6 that cannot produce a
glitch witness is not a test of anything.
"""
import json
import random

SEED = 771


class Node:
    __slots__ = ("id", "kind", "deps", "fn", "value")

    def __init__(self, nid, kind, deps, fn):
        self.id = nid
        self.kind = kind
        self.deps = deps
        self.fn = fn
        self.value = None


def build_graph(rng, n_derived=8):
    """A DAG: sources first, then derived nodes depending only on earlier ids."""
    nodes = []
    for i in range(rng.randint(2, 4)):
        nodes.append(Node(i, "source", [], lambda deps, vals, i=i: vals.get(i, rng.randint(0, 9))))
    for i in range(len(nodes), len(nodes) + n_derived):
        k = rng.randint(1, min(3, i))
        deps = sorted(rng.sample(range(i), k))
        op = rng.choice(["sum", "max", "diff"])
        nodes.append(Node(i, "derived", deps, None))
        nodes[-1].fn = (lambda op, deps: (lambda vals: {
            "sum": lambda: sum(vals[d] for d in deps),
            "max": lambda: max(vals[d] for d in deps),
            "diff": lambda: (vals[deps[0]] - vals[deps[1]]) if len(deps) > 1 else vals[deps[0]],
        }[op]()))(op, deps)
    return nodes


def reference(nodes, source_values):
    """Full recompute in topological order - the definition of the answer."""
    vals = {}
    for n in nodes:
        if n.kind == "source":
            vals[n.id] = source_values[n.id]
        else:
            vals[n.id] = n.fn(vals)
    return vals


def eval_transaction(nodes, source_values, record, prev=None):
    """The book's rule: topological, once per node per transaction, with cut-off.

    A derived node whose dependencies all kept their value is not re-evaluated;
    its previous value is reused. `record` collects every evaluation and every
    reuse, so both properties can be checked from the outside.
    """
    vals = {}
    for n in nodes:
        if n.kind == "source":
            vals[n.id] = source_values[n.id]
        else:
            if any(d not in vals for d in n.deps):
                record.append(("evaluated before a dependency", n.id))
            deps_unchanged = (prev is not None
                              and all(prev.get(d) == vals[d] for d in n.deps))
            if deps_unchanged:
                vals[n.id] = prev[n.id]
                record.append(("reused", n.id))
            else:
                vals[n.id] = n.fn(vals)
                record.append(("evaluated", n.id, values_of(vals, n.deps)))
    return vals


def eval_push_buggy(nodes, source_values, changed, prev):
    """The mistake: push along edges, recompute each node at most once.

    Each node is recomputed the first time one of its dependencies reports a
    change, using whatever values its other dependencies happen to hold at that
    moment - the stale values from the previous transaction. This is how most
    hand-rolled reactive systems are built, and on a diamond it is wrong.
    """
    vals = dict(prev)
    for s in changed:
        vals[s] = source_values[s]
    queue, seen = list(changed), set()
    while queue:
        nid = queue.pop(0)
        for d in [n for n in nodes if nid in n.deps]:
            if d.id in seen:
                continue
            seen.add(d.id)
            vals[d.id] = d.fn(vals)
            queue.append(d.id)
    return vals


def values_of(vals, ids):
    return tuple(vals.get(i) for i in ids)


def run(tag="run"):
    rng = random.Random(SEED)
    glitches, failures, glitch_log, trials = 0, [], [], 0
    cut_off_failures = []

    for _ in range(300):
        trials += 1
        nodes = build_graph(rng)
        sources = [n.id for n in nodes if n.kind == "source"]
        base = {s: rng.randint(0, 9) for s in sources}
        topo_ok = reference(nodes, base)

        # a transaction that changes one source
        changed = [rng.choice(sources)]
        new_base = dict(base)
        new_base[changed[0]] = rng.randint(0, 9)
        want = reference(nodes, new_base)

        record = []
        got = eval_transaction(nodes, new_base, record, prev=topo_ok)
        if got != want:
            failures.append(("topological run disagrees with reference", changed))
        if any(r[0] == "evaluated before a dependency" for r in record):
            failures.append(("node evaluated before its dependency", record[0]))
        # glitch-freedom: no node evaluated twice
        ids = [r[1] for r in record if r[0] == "evaluated"]
        if len(ids) != len(set(ids)):
            failures.append(("node evaluated twice in one transaction", ids))

        # cut-off: a node whose dependencies all kept their value must not be
        # evaluated at all, and every reused value must equal the reference
        reused = [r[1] for r in record if r[0] == "reused"]
        for rid in reused:
            if got.get(rid) != want.get(rid):
                cut_off_failures.append(("reused a value the change invalidated", rid))
            deps = next(n.deps for n in nodes if n.id == rid)
            if any(topo_ok.get(d) != got.get(d) for d in deps):
                cut_off_failures.append(("reused although a dependency changed", rid))

        # the buggy scheduler must be caught at least once
        bug = eval_push_buggy(nodes, new_base, changed, topo_ok)
        if bug != want:
            glitches += 1
            stale = [n.id for n in nodes if bug.get(n.id) != want.get(n.id)]
            if len(glitch_log) < 3 and stale:
                glitch_log.append(("push scheduler returned a stale value at nodes", stale))

    verdict = "PASS" if not failures and not cut_off_failures and glitches > 0 else "FAIL"
    report = {
        "class": "T6",
        "tag": tag,
        "verdict": verdict,
        "trials": trials,
        "glitch_witnesses_from_buggy_scheduler": glitches,
        "cut_off_failures": len(cut_off_failures),
        "failures": failures[:5] + ([("cut-off violated", cut_off_failures[0])] if cut_off_failures else []),
        "buggy_scheduler_witnesses": glitch_log[:3],
        "limits": "models Ch. 23's ordering and cut-off rules over random DAGs; does not model "
                  "async sources, effects, or cross-transaction replay",
    }
    json.dump(report, open("t6_%s.json" % tag, "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d trials, buggy scheduler produced %d glitch witnesses"
          % (r["class"], r["verdict"], r["trials"], r["glitch_witnesses_from_buggy_scheduler"]))
    if r["failures"]:
        for f in r["failures"][:3]:
            print("  failure:", f)
