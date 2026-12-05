#!/usr/bin/env python3
"""T1 - the leading-token table, derived from Appendix A and checked for injectivity.

Specified by: Appendix A.11 (the leading-token law), Appendix O.3 (class T1).
Clause: "the mapping from leading_pair to production MUST be injective within
each of the four context classes" (section 61.1), diagnostic L-104.

This is a static first-two-token analysis. Where a production's leading pair
cannot be determined statically, the production is reported as UNRESOLVED and
excluded from the verdict - the limit is printed, not hidden.
"""
import json
import os
import re

BOOK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "BOOK.md")

TOKEN_RE = re.compile(r'"[^"]*"|[a-z_0-9]+|\.\.\.|[()\[\]{}|,;=]')


def load_chain(path=BOOK):
    """The declared precedence chain, read from A.8.1 (amended at v22.0)."""
    t = open(path, encoding="utf-8").read()
    a = t[t.index("### A.8.1 The expression precedence chain"):t.index("## A.9 Layout algorithm")]
    block = re.search(r"```text\nprecedence_chain\s*=\s*(.*?)```", a, re.S)
    if not block:
        return []
    return [x.strip() for x in re.split(r"\s*\u2192\s*", block.group(1).replace("\n", " ")) if x.strip()]


def load_productions(path=BOOK):
    t = open(path, encoding="utf-8").read()
    a = t[t.index("# Appendix A. Grammar (EBNF)"):t.index("# Appendix B. Keyword")]
    prods = {}
    for block in re.findall(r"```ebnf\n(.*?)```", a, re.S):
        for line in block.split("\n"):
            m = re.match(r"^([a-z_0-9]+)\s*=\s*(.*?);\s*(\(\*.*\*\)\s*)?$", line)
            if m:
                prods[m.group(1)] = m.group(2)
    return prods


def alternatives(rhs):
    alts, depth, cur = [], 0, ""
    for ch in rhs:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == "|" and depth == 0:
            alts.append(cur)
            cur = ""
        else:
            cur += ch
    alts.append(cur)
    return [x.strip() for x in alts if x.strip()]


def split_seq(alt):
    out, depth, cur = [], 0, ""
    for tk in TOKEN_RE.findall(alt):
        if tk in "([{":
            depth += 1
            cur += tk
            continue
        if tk in ")]}":
            depth -= 1
            cur += tk
            continue
        if tk == "," and depth == 0:
            if cur:
                out.append(cur)
            cur = ""
            continue
        cur += (" " if cur and not cur.endswith(("(", "[", "{")) else "") + tk
    if cur:
        out.append(cur)
    return out


def first_terminals(seq, prods, depth=0, seen=()):
    """Leading terminal pair(s) of a token sequence; None if unresolvable."""
    if depth > 12 or not seq:
        return None
    head = seq[0]
    if head.startswith('"'):
        if len(seq) > 1:
            nxt = first_terminals(seq[1:], prods, depth + 1, seen)
            if nxt is None:
                return [(head, None)]
            return [(head, n[0] if n and n[0] else None) for n in nxt] or [(head, None)]
        return [(head, None)]
    if head.startswith("[") or head.startswith("{"):
        rest = first_terminals(seq[1:], prods, depth + 1, seen)
        inner = []
        for grp_alt in alternatives(head[1:-1]):
            got = first_terminals(split_seq(grp_alt), prods, depth + 1, seen)
            if got is None:
                return None
            inner += got
        out = []
        if inner:
            out += inner
        if rest:
            out += rest
        return out or None
    if head in prods and head not in seen:
        acc = []
        for alt in alternatives(prods[head]):
            got = first_terminals(split_seq(alt), prods, depth + 1, seen + (head,))
            if got is None:
                return None
            acc += got
        return acc
    return None


CONTEXT = [
    ("declaration", re.compile(r"(_decl|^declaration|^product_item|^cap_item|^manifest_item|^limits_item|^stale_item|^plural_arm|^message_decl)$")),
    ("statement", re.compile(r"(_stmt|^statement)$")),
    ("expression", re.compile(r"(_expr|^expression|^primary)$")),
    ("annotation", re.compile(r"(_attr|^annotation|^anno)$")),
]


def context_of(name):
    for label, rx in CONTEXT:
        if rx.search(name):
            return label
    return None


def main():
    prods = load_productions()
    chain = load_chain()

    def is_plumbing(rhs):
        """A production that only names other productions (a pass-through or a union).

        These are grammar plumbing, not constructs a reader chooses between, so the
        leading-token law does not apply to them; they are listed in the report.
        """
        alts = alternatives(rhs)
        bare = re.compile(r"^[a-z_0-9\u2080-\u2089]+$")
        return all(bare.match(a.strip()) for a in alts)

    table, unresolved, unions = {}, [], []
    for name, rhs in prods.items():
        ctx = context_of(name)
        if not ctx:
            continue
        if is_plumbing(rhs):
            unions.append(name)
            continue
        pairs = []
        for alt in alternatives(rhs):
            got = first_terminals(split_seq(alt), prods)
            if got is None:
                unresolved.append({"production": name, "alternative": alt})
            else:
                pairs += [p for p in got if p and p[0]]
        for p in set(pairs):
            table.setdefault(ctx, {}).setdefault(p, []).append(name)

    collisions, chained = [], []
    for ctx, pairs in table.items():
        for pair, names in pairs.items():
            names = sorted(set(names))
            if len(names) <= 1:
                continue
            if chain and all(n in chain for n in names):
                chained.append({"class": ctx, "leading_pair": list(pair),
                                "one_construct": names})
            else:
                collisions.append({"class": ctx, "leading_pair": list(pair),
                                   "productions": names})
    report = {
        "check": "T1 leading-token injectivity",
        "classes": sorted(table),
        "leading_pairs_checked": sum(len(v) for v in table.values()),
        "plumbing_productions_skipped": unions,
        "unresolved": unresolved,
        "precedence_chain": chain,
        "chained_shares_accepted": chained,
        "collisions": collisions,
        "verdict": "PASS" if not collisions else "FAIL",
        "limit": "static first-two-token analysis; unresolved alternatives excluded from the verdict",
    }
    json.dump(report, open("t1.json", "w"), indent=1)
    print("verdict:", report["verdict"])
    print("classes:", report["classes"])
    print("leading pairs checked:", report["leading_pairs_checked"])
    print("plumbing productions skipped:", unions)
    print("unresolved alternatives:", len(unresolved))
    print("chain from A.8.1:", " -> ".join(chain) if chain else "(none)")
    print("shares accepted as one construct:", len(chained))
    print("collisions:", len(collisions))
    for c in collisions[:15]:
        print("  ", c["class"], c["leading_pair"], "->", ", ".join(c["productions"]))
    for u in unresolved[:10]:
        print("   unresolved:", u["production"], "::", u["alternative"][:70])


if __name__ == "__main__":
    main()
