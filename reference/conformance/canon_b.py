"""Canonical form, implementation B (K1-K6, section 61.3).

Deliberately built on a different representation from canon_a.py: this one
walks the input dictionary and assembles the canonical string directly, with
its own unit parser (numerator/denominator sets rather than a registry key).

Where the appendix does not pin a printed form down, B makes its own choice -
that is the point. The T7 run compares A and B; a disagreement is a standing
finding against the specification until the appendix says which form is
normative (rule I4, section 69.1).
"""
import hashlib
import json
import re


def base_dims(unit):
    """Parse a unit into (dimension expression, factor) without a registry table."""
    if "·" in unit or "/" in unit:
        num, _, den = unit.partition("/") if "/" in unit else (unit, "", "")
        num_parts = [p for p in re.split(r"[· ]+", num) if p]
        den_parts = [p for p in re.split(r"[· ]+", den) if p]
    else:
        num_parts, den_parts = [unit], []
    table = {"m": ("length", 1.0), "cm": ("length", 0.01), "mm": ("length", 0.001),
             "s": ("time", 1.0), "ms": ("time", 0.001),
             "kg": ("mass", 1.0), "g": ("mass", 0.001),
             "h": ("time", 3600.0), "km": ("length", 1000.0),
             "s⁻¹": ("time^-1", 1.0), "m⁻¹": ("length^-1", 1.0)}
    dims, factor = [], 1.0
    for part in num_parts:
        d, f = table.get(part, ("%s^1" % part, 1.0))
        dims.append(d)
        factor *= f
    for part in den_parts:
        d, f = table.get(part, ("%s^1" % part, 1.0))
        dims.append(d + "^-1")
        factor /= f
    if not den_parts and len(dims) == 1:
        return dims[0], factor
    return "/".join(["+".join(p for p in dims if "^-1" not in p) or "1",
                     "+".join(p.replace("^-1", "") for p in dims if "^-1" in p) or "1"]), factor


def q(unit, dims_shape="scalar"):
    d, f = base_dims(unit)
    return "quantity(%s;%s;%s)" % (d, fmt(f), dims_shape)   # K7


def render(node):
    k = node["kind"]
    if k == "quantity":
        return q(node["unit"], node.get("dims", "scalar"))
    if k == "uid":
        return "uid(%s)" % node["of"]
    if k == "option":
        return "option(%s)" % render(node["of"])
    if k == "str":
        return "str(%s)" % refine(node.get("refine"))
    if k == "bytes":
        return "bytes(%d)" % node["max"]
    if k == "pinned":
        return "pinned(%s;%d)" % (node["did"], node["checkpoint"])
    if k == "enum":
        return "enum[%s]" % "|".join(cp_sorted(node["variants"]))
    if k == "record":
        rows = []
        for f in node["fields"]:
            default = f.get("default") or ""
            if default:
                m = re.match(r"^([0-9.]+)\s*(.+)$", default)
                if m and m.group(2).strip() in KNOWN:
                    default = "quantity(%s;%s;scalar)" % (
                        base_dims(m.group(2).strip())[0],
                        fmt(float(m.group(1)) * base_dims(m.group(2).strip())[1]))
            else:
                default = "-"
            rows.append("%s:%s:%s:%s" % (f["name"], row_kind(f), default, render(f["type"])))
        return "record(%s){%s}" % (node["name"], "".join(cp_sorted(rows)))
    raise ValueError(k)


KNOWN = {"m", "cm", "mm", "s", "ms", "kg", "g", "m/s", "m·s⁻¹"}


def fmt(f):
    """K7: shortest round-tripping decimal, at most 12 significant digits, no trailing zeros."""
    return "%.12g" % f


def row_kind(f):
    if f.get("default") is not None:
        return "defaulted"
    return "optional" if f["presence"] == "optional" else "required"


def refine(expr):
    if not expr:
        return ""
    parts = [" ".join(p.split()) for p in str(expr).split("&&")]
    return "&".join(cp_sorted(parts))


def cp_sorted(items):
    return sorted(items, key=lambda s: [ord(c) for c in s])   # K1: code point order


def canonical_bytes(node):
    if node["kind"] == "row":
        eff = cp_sorted(node.get("effects", []))
        return ("row[⊥]" if not eff else "row[" + "|".join(eff) + "]").encode("utf-8")
    return render(node).encode("utf-8")


def fingerprint(node):
    return hashlib.sha256(canonical_bytes(node)).hexdigest()[:16]


if __name__ == "__main__":
    corpus = json.load(open("corpus/types.json"))
    for t in corpus["types"]:
        print(t["id"].ljust(14), fingerprint(t))
