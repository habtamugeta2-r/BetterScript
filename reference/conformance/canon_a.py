"""Canonical form, implementation A (K1-K6, section 61.3).

Written from the six rules in the appendix, not from implementation B. The two
are deliberately built on different internal representations: A normalises the
description into nested tuples and renders the tuples; B (canon_b.py) walks the
input dictionary and assembles the canonical string directly. If they agree on
every fixture, the rules are stated tightly enough to be implemented twice.

This is a *self-consistency* run, not the independent-implementation run of
section 69.1: both are by the same author, so clause I2 (the clean-room clause)
is not satisfied and the report says so.
"""
import hashlib
import json
import re

BASE_UNITS = {
    # K2: everything reduces to base dimensions; the display unit is kept
    # in a non-hashed slot and never enters the canonical form.
    "m": ("length", 1), "cm": ("length", 0.01), "mm": ("length", 0.001),
    "s": ("time", 1), "ms": ("time", 0.001),
    "kg": ("mass", 1), "g": ("mass", 0.001),
    "m/s": ("length/time", 1), "m·s⁻¹": ("length/time", 1),
    "km/h": ("length/time", 1 / 3.6),
}

DIM_ORDER = ["length", "time", "mass"]


def canon_quantity(node):
    raw = node["unit"]
    if raw not in BASE_UNITS:
        raise ValueError("unit not in the registry: %r" % raw)
    dims, scale = BASE_UNITS[raw]
    # K2: base dimension expression + base-scale factor, to 12 significant digits
    return ("quantity", dims, "%.12g" % scale, node.get("dims", "scalar"))


def canon_type(node):
    kind = node["kind"]
    if kind == "quantity":
        return canon_quantity(node)
    if kind == "uid":
        return ("uid", node["of"])
    if kind == "option":
        return ("option", canon_type(node["of"]))
    if kind == "str":
        # K4: refinements are part of the description, in canonical printed form
        return ("str", canon_refine(node.get("refine")))
    if kind == "bytes":
        return ("bytes", node["max"])
    if kind == "pinned":
        # K5: the pinned form is (did, checkpoint); never the current key
        return ("pinned", node["did"], node["checkpoint"])
    if kind == "enum":
        # K1: variants ordered by code point, not by source order
        return ("enum", tuple(sorted(node["variants"])))
    if kind == "record":
        return canon_record(node)
    raise ValueError("unknown kind %r" % kind)


def canon_refine(expr):
    """K4: canonical printed form of a predicate.

    Conjuncts are split, each part is whitespace-normalised, and the parts are
    ordered, so `a && b` and `b && a` are one description. (A redundant
    predicate is NOT removed: that is R12, refused.)
    """
    if not expr:
        return ()
    parts = [p.strip() for p in str(expr).split("&&")]
    norm = []
    for p in parts:
        p = " ".join(p.split())
        p = p.replace(" =< ", " <= ").replace("=<", "<=")
        norm.append(p)
    return tuple(sorted(norm))


def canon_record(node):
    fields = []
    for f in node["fields"]:
        ftype = canon_type(f["type"])
        presence = f["presence"]
        default = f.get("default")
        # K3: an absent field with a default and an explicitly defaulted field
        # canonicalise identically - so the default is recorded, presence is not.
        if default is None and presence == "optional":
            presence_token = "optional"
        elif default is not None:
            presence_token = "defaulted"
        else:
            presence_token = "required"
        fields.append((f["name"], presence_token, default or "", ftype))
    # K1: fields ordered by code point
    fields.sort(key=lambda t: t[0])
    return ("record", node["name"], tuple(fields))


def canon_top(node):
    if node["kind"] == "row":
        # K6: an empty row carries an explicit bottom marker
        eff = sorted(node.get("effects", []))
        return ("row", tuple(eff)) if eff else ("row", "⊥")
    return canon_type(node)


def fmt_factor(f):
    """K7: shortest round-tripping decimal, at most 12 significant digits, no trailing zeros."""
    return "%.12g" % f


def default_value(raw):
    """K7: a default is a value, normalised like one (K2 applies)."""
    if not raw:
        return "-"
    m = re.match(r"^([0-9.]+)\s*(.+)$", raw)
    if m:
        unit = m.group(2).strip()
        if unit in BASE_UNITS:
            dims, scale = BASE_UNITS[unit]
            return "quantity(%s;%s;scalar)" % (dims, fmt_factor(float(m.group(1)) * scale))
    return raw


def render(c):
    """K7: the canonical encoding, from A's normalised tuples."""
    tag = c[0]
    if tag == "quantity":
        return "quantity(%s;%s;%s)" % (c[1], c[2], c[3])
    if tag == "uid":
        return "uid(%s)" % c[1]
    if tag == "option":
        return "option(%s)" % render(c[1])
    if tag == "str":
        return "str(%s)" % "&".join(c[1]) if c[1] else "str()"
    if tag == "bytes":
        return "bytes(%d)" % c[1]
    if tag == "pinned":
        return "pinned(%s;%d)" % (c[1], c[2])
    if tag == "enum":
        return "enum[%s]" % "|".join(c[1])
    if tag == "row":
        return "row[⊥]" if c[1] == "⊥" else "row[%s]" % "|".join(c[1])
    if tag == "record":
        body = "".join("%s:%s:%s:%s" % (f[0], f[1], default_value(f[2]), render(f[3]))
                       for f in c[2])
        return "record(%s){%s}" % (c[1], body)
    raise ValueError(tag)


def canonical_bytes(node):
    return render(canon_top(node)).encode("utf-8")


def fingerprint(node):
    return hashlib.sha256(canonical_bytes(node)).hexdigest()[:16]


if __name__ == "__main__":
    corpus = json.load(open("corpus/types.json"))
    for t in corpus["types"]:
        print(t["id"].ljust(14), fingerprint(t))
