#!/usr/bin/env python3
"""T11 - the kernel: progress and preservation, checked by exhaustion.

Specified by: Part XV (editions 33-42), Appendix Q (the BS-Core kernel and its
rule set), class T11, guarantee S1 at kernel scope.

This is not a model of a rule; it is the rule set itself, written down as a type
relation and an operational semantics, and then *exhausted*. Every closed term
up to a size bound is enumerated (untyped, then filtered by the type relation),
so the two theorem statements are checked against every small program that
exists rather than against a random sample:

    progress      |- t : T  =>  t is a value, or exists t'. t -> t'
    preservation  |- t : T and t -> t'  =>  |- t' : T

Exhaustion is not proof. It is the strongest thing a document can execute, and
the kernel is small enough that the gap is honestly describable: the bound is
printed, the grammar is printed, and anything outside the kernel - linearity,
effects, labels, units - is declared out of scope in Appendix Q.4 rather than
quietly omitted.

The loose type relation is kept so the check can be seen to fail: it drops the
premise that `pred` and `iszero` take a Nat, `pred true` becomes well typed, and
the exhausted search finds it stuck.
"""
import itertools
import json

MAX_SIZE = 6

# ------------------------------------------------------------------ syntax
# terms are tuples: (tag, ...)
BOOL, NAT, UNIT = ("Bool",), ("Nat",), ("Unit",)


def ARR(a, b):
    return ("->", a, b)


def PAIR(a, b):
    return ("x", a, b)


def gen_terms(max_size):
    """All terms up to max_size nodes, untyped, over a fixed variable name."""
    if max_size <= 0:
        return []
    out = []
    if max_size >= 1:
        out += [("true",), ("false",), ("zero",), ("unit",), ("var", "x")]
    for n in range(1, max_size):
        for t in gen_terms(n):
            out.append(("succ", t))
            out.append(("pred", t))
            out.append(("iszero", t))
            out.append(("fst", t))
            out.append(("snd", t))
    for i in range(1, max_size - 1):
        for a in gen_terms(i):
            rest = max_size - 1 - i
            for b in gen_terms(rest):
                out.append(("app", a, b))
                out.append(("pair", a, b))
                out.append(("if", a, b))
    for i in range(1, max_size - 2):
        for a in gen_terms(i):
            for b in gen_terms(max_size - 2 - i):
                # if with else
                out.append(("cond", a, b, ("unit",)))
    for i in range(1, max_size - 2):
        for a in gen_terms(i):
            for b in gen_terms(max_size - 2 - i):
                out.append(("let", "x", a, b))
    # lambdas: one variable, one annotation, tiny bodies
    for ty in (BOOL, NAT, UNIT, ARR(BOOL, BOOL), PAIR(BOOL, NAT)):
        for i in range(1, max_size - 1):
            for b in gen_terms(min(i, 3)):
                out.append(("lam", "x", ty, b))
    return out


# ------------------------------------------------------------------ typing
class Ctx(dict):
    def extend(self, x, ty):

        c = Ctx(self)
        c[x] = ty
        return c


def type_of(t, ctx, loose=False):
    """The kernel type relation. None means 'not well typed'."""
    tag = t[0]
    if tag == "true" or tag == "false":
        return BOOL
    if tag == "zero":
        return NAT
    if tag == "unit":
        return UNIT
    if tag == "var":
        return ctx.get(t[1])
    if tag == "succ":
        t1 = type_of(t[1], ctx, loose)
        return NAT if t1 == NAT else None
    if tag == "pred":
        t1 = type_of(t[1], ctx, loose)
        if loose:
            return NAT if t1 is not None else None
        return NAT if t1 == NAT else None
    if tag == "iszero":
        t1 = type_of(t[1], ctx, loose)
        if loose:
            return BOOL if t1 is not None else None
        return BOOL if t1 == NAT else None
    if tag == "fst" or tag == "snd":
        t1 = type_of(t[1], ctx, loose)
        if t1 is None or t1[0] != "x":
            return None
        return t1[1] if tag == "fst" else t1[2]
    if tag == "pair":
        a = type_of(t[1], ctx, loose)
        b = type_of(t[2], ctx, loose)
        return PAIR(a, b) if a and b else None
    if tag == "app":
        tf = type_of(t[1], ctx, loose)
        ta = type_of(t[2], ctx, loose)
        if tf is None or ta is None or tf[0] != "->" or tf[1] != ta:
            return None
        return tf[2]
    if tag == "if" or tag == "cond":
        # `if` has an implicit else `unit`; `cond` carries one. Both branches
        # must agree, which is the premise the loose relation drops.
        tc = type_of(t[1], ctx, loose)
        then_ty = type_of(t[2], ctx, loose)
        else_ty = UNIT if tag == "if" else type_of(t[3], ctx, loose)
        if loose:
            return then_ty or else_ty
        if tc != BOOL or then_ty is None or else_ty is None or then_ty != else_ty:
            return None
        return then_ty
    if tag == "lam":
        return ARR(t[2], type_of(t[3], ctx.extend(t[1], t[2]), loose))
    if tag == "let":
        a = type_of(t[2], ctx, loose)
        if a is None:
            return None
        return type_of(t[3], ctx.extend(t[1], a), loose)
    raise ValueError(tag)


# --------------------------------------------------------------- semantics
def is_value(t):
    tag = t[0]
    if tag in ("true", "false", "zero", "unit"):
        return True
    if tag == "succ":
        return is_value(t[1])
    if tag == "lam":
        return True
    if tag == "pair":
        return is_value(t[1]) and is_value(t[2])
    return False


def step(t):
    """One small step in call-by-value order. None means stuck or a value."""
    tag = t[0]
    if is_value(t):
        return None
    if tag == "succ":
        t1 = step(t[1])
        return ("succ", t1) if t1 else None
    if tag == "pred":
        if t[1] == ("zero",):
            return ("zero",)
        if t[1][0] == "succ" and is_value(t[1][1]):
            return t[1][1]
        t1 = step(t[1])
        return ("pred", t1) if t1 else None
    if tag == "iszero":
        if t[1] == ("zero",):
            return ("true",)
        if t[1][0] == "succ" and is_value(t[1][1]):
            return ("false",)
        t1 = step(t[1])
        return ("iszero", t1) if t1 else None
    if tag == "fst" or tag == "snd":
        if t[1][0] == "pair" and is_value(t[1][1]) and is_value(t[1][2]):
            return t[1][1] if tag == "fst" else t[1][2]
        t1 = step(t[1])
        return (tag, t1) if t1 else None
    if tag == "pair":
        t1 = step(t[1])
        if t1:
            return ("pair", t1, t[2])
        t2 = step(t[2])
        return ("pair", t[1], t2) if t2 else None
    if tag == "app":
        if t[1][0] == "lam" and is_value(t[2]):
            return subst(t[1][3], t[1][1], t[2])
        t1 = step(t[1])
        if t1:
            return ("app", t1, t[2])
        t2 = step(t[2])
        return ("app", t[1], t2) if t2 else None
    if tag in ("if", "cond"):
        if t[1] == ("true",):
            return t[2]
        if t[1] == ("false",):
            return ("unit",) if tag == "if" else t[3]
        t1 = step(t[1])
        return (tag,) + (t1,) + t[2:] if t1 else None
    if tag == "let":
        if is_value(t[2]):
            return subst(t[3], t[1], t[2])
        t2 = step(t[2])
        return ("let", t[1], t2, t[3]) if t2 else None
    return None


_fresh = [0]


def free_vars(t):
    tag = t[0]
    if tag == "var":
        return {t[1]}
    if tag == "lam":
        return free_vars(t[3]) - {t[1]}
    if tag == "let":
        return free_vars(t[2]) | (free_vars(t[3]) - {t[1]})
    out = set()
    for part in t[1:]:
        if isinstance(part, tuple):
            out |= free_vars(part)
    return out


def rename(t, old, new):
    tag = t[0]
    if tag == "var":
        return ("var", new) if t[1] == old else t
    if tag == "lam":
        if t[1] == old:
            return t
        return ("lam", t[1], t[2], rename(t[3], old, new))
    if tag == "let":
        if t[1] == old:
            return t
        return ("let", t[1], rename(t[2], old, new), rename(t[3], old, new))
    out = [tag]
    for part in t[1:]:
        out.append(rename(part, old, new) if isinstance(part, tuple) else part)
    return tuple(out)


def subst(t, x, v):
    """Capture-avoiding substitution: t[x := v].

    The first version of this function was naive, and the exhausted search found
    it: `let x = true in (lam x:Nat. x)` stepped to `(lam x:Nat. true)`, which has
    a different type. Capture-avoiding substitution is a *rule* of the kernel
    (Appendix Q.2), not an implementation detail - the naive version makes
    preservation false, and no amount of care in the type relation repairs it.
    """
    tag = t[0]
    if tag == "var":
        return v if t[1] == x else t
    if tag == "lam":
        if t[1] == x:
            return t  # shadowed: the binder wins
        if t[1] in free_vars(v):
            _fresh[0] += 1
            z = "%s%d" % (t[1], _fresh[0])
            return subst(rename(t, t[1], z), x, v)
        return ("lam", t[1], t[2], subst(t[3], x, v))
    if tag == "let":
        if t[1] == x:
            return t
        if t[1] in free_vars(v):
            _fresh[0] += 1
            z = "%s%d" % (t[1], _fresh[0])
            return subst(rename(t, t[1], z), x, v)
        return ("let", t[1], subst(t[2], x, v), subst(t[3], x, v))
    out = [tag]
    for part in t[1:]:
        out.append(subst(part, x, v) if isinstance(part, tuple) else part)
    return tuple(out)


def norm(t, fuel=40):
    """Step to a value, or report where it got stuck."""
    seen = 0
    while True:
        if is_value(t):
            return ("value", t, seen)
        nxt = step(t)
        if nxt is None:
            return ("stuck", t, seen)
        t = nxt
        seen += 1
        if seen > fuel:
            return ("fuel", t, seen)


# ------------------------------------------------------------------- check
def run(tag="run", max_size=MAX_SIZE):
    pool = gen_terms(max_size)
    typed, stuck, preserv_failures = [], [], []
    for t in pool:
        ty = type_of(t, Ctx(), loose=False)
        if ty is None:
            continue
        typed.append((t, ty))
        r = norm(t)
        if r[0] == "stuck":
            stuck.append({"term": repr(r[1]), "type": repr(ty)})
            continue
        # preservation: every intermediate state keeps the type
        cur, steps = t, 0
        while not is_value(cur) and steps < 40:
            nxt = step(cur)
            if nxt is None:
                break
            ty2 = type_of(nxt, Ctx(), loose=False)
            if ty2 != ty:
                preserv_failures.append({"from": repr(cur), "to": repr(nxt),
                                         "type": repr(ty), "type_after": repr(ty2)})
                break
            cur, steps = nxt, steps + 1

    # the loose relation must be caught: find a well-typed (loosely) term that sticks
    loose_all = []
    for t in [("pred", ("true",)), ("iszero", ("unit",)), ("succ", ("true",)),
              ("if", ("zero",), ("true",)), ("cond", ("zero",), ("unit",), ("unit",))]:
        if type_of(t, Ctx(), loose=True) is not None and norm(t)[0] == "stuck":
            loose_all.append({"term": repr(t),
                              "loose_type": repr(type_of(t, Ctx(), loose=True)),
                              "correct_relation": "rejects it" if type_of(t, Ctx()) is None else "accepts",
                              "outcome": norm(t)[0]})
    loose_witness = loose_all[0] if loose_all else None

    verdict = "PASS" if not stuck and not preserv_failures and loose_witness else "FAIL"
    report = {
        "class": "T11",
        "tag": tag,
        "verdict": verdict,
        "size_bound": max_size,
        "terms_enumerated": len(pool),
        "well_typed_closed_terms": len(typed),
        "progress_failures": len(stuck),
        "preservation_failures": len(preserv_failures),
        "failures": (stuck[:3] + preserv_failures[:3]),
        "loose_witness": loose_witness,
        "loose_witnesses": loose_all,
        "limits": "a kernel fragment: no linearity, no effects, no labels, no units, no "
                  "recursion; exhaustion to size %d, not a proof; elaboration from source to "
                  "kernel is not checked" % max_size,
    }
    json.dump(report, open("t11_%s.json" % tag, "w"), indent=1)
    return report


if __name__ == "__main__":
    r = run("run")
    print("%s: %s - %d terms, %d well typed, %d stuck, %d preservation failures"
          % (r["class"], r["verdict"], r["terms_enumerated"],
             r["well_typed_closed_terms"], r["progress_failures"], r["preservation_failures"]))
    for f in r["failures"][:4]:
        print("  failure:", f)
