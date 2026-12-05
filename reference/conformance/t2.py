"""T2 - the prefix corpus (bounded decode is atomic).

For every payload in the corpus, every prefix of that payload is submitted:

  * the atomic decoder must either refuse (with an offset inside the prefix)
    or return the complete value - and it may return a value only when the
    prefix is the whole payload;
  * the optimistic decoder must be caught at least once, otherwise the corpus
    is not testing the property it claims to test.

The second half is the part most conformance suites omit, and it is the reason
this file keeps a known-bad implementation next to a good one: a test that
cannot fail has no witness, and section 68.1 says a test with no witness is not
a test.
"""
import os

# every path in this kit is relative to the kit, not to the caller's cwd
os.chdir(os.path.dirname(os.path.abspath(__file__)))

import json

from decoders import DecodeError, decode_atomic, decode_optimistic

# mode "ok": the frame decodes; the frame may be shorter than the buffer,
#           because a frame in a stream ends where the stream says it does.
# mode "refuse": the payload must be refused at full length too.
PAYLOADS = {
    "empty_frame": (bytes([0]), "ok"),
    "one_small": (bytes([1]) + b"\x00\x03" + b"abc", "ok"),
    "two_entries": (bytes([2]) + b"\x00\x01" + b"x" + b"\x00\x02" + b"yz", "ok"),
    "max_len": (bytes([1]) + b"\x00\x40" + b"z" * 64, "ok"),
    "trailing_garbage": (bytes([1]) + b"\x00\x02" + b"hi" + b"??", "ok"),
    "count_too_big": (bytes([9]) + b"\x00\x01" + b"x", "refuse"),
    "len_beyond_buffer": (bytes([1]) + b"\x00\x40" + b"z" * 10, "refuse"),
}


def check_atomic(name, payload, mode):
    """mode "ok": frame decodes, and frame_len is where it ends.
       mode "refuse": the payload must be refused at every length."""
    failures = []
    if mode == "refuse":
        try:
            decode_atomic(payload)
            failures.append({"payload": name, "prefix": len(payload),
                             "why": "accepted a payload that must be refused"})
        except DecodeError as e:
            if e.offset > len(payload):
                failures.append({"payload": name, "prefix": len(payload),
                                 "why": "offset %d beyond the buffer" % e.offset})
        for n in range(len(payload)):
            try:
                decode_atomic(payload[:n])
                failures.append({"payload": name, "prefix": n,
                                 "why": "accepted a prefix of a payload that must be refused"})
            except DecodeError:
                pass
        return failures

    try:
        value, frame_len = decode_atomic(payload)
    except DecodeError as e:
        return [{"payload": name, "prefix": len(payload),
                 "why": "refused a well-formed frame: %s" % e}]
    if frame_len > len(payload):
        failures.append({"payload": name, "prefix": len(payload),
                         "why": "consumed %d bytes of a %d-byte buffer" % (frame_len, len(payload))})

    for n in range(len(payload)):                    # every strict prefix
        short = n < frame_len
        try:
            v, consumed = decode_atomic(payload[:n])
            if short:
                failures.append({"payload": name, "prefix": n,
                                 "why": "returned a value for a prefix shorter than the frame "
                                        "(%d < %d): %r" % (n, frame_len, v)})
            elif consumed != frame_len:
                failures.append({"payload": name, "prefix": n,
                                 "why": "unstable frame length: %d then %d" % (frame_len, consumed)})
        except DecodeError as e:
            if not short:
                failures.append({"payload": name, "prefix": n,
                                 "why": "refused a prefix that contains the whole frame (%s)" % e})
            elif e.offset > n:
                failures.append({"payload": name, "prefix": n,
                                 "why": "offset %d beyond the prefix (%s)" % (e.offset, e)})
    return failures


def check_optimistic():
    """The corpus must catch the R14-violating decoder; if it does not, say so."""
    caught = []
    for name, (payload, mode) in PAYLOADS.items():
        if mode != "ok":
            continue
        for n in range(len(payload)):
            try:
                value, pos, complete = decode_optimistic(payload[:n])
            except Exception:
                continue
            if not complete and value:
                caught.append({"payload": name, "prefix": n,
                               "witness": "returned %d partial entries for a %d-byte prefix"
                                          % (len(value), n)})
                break
    return caught


def main():
    rows, total_fail = [], 0
    for name, (payload, mode) in PAYLOADS.items():
        fails = check_atomic(name, payload, mode)
        total_fail += len(fails)
        rows.append({"payload": name, "mode": mode, "bytes": len(payload),
                     "prefixes": len(payload), "failures": fails})
    caught = check_optimistic()
    report = {
        "check": "T2 prefix corpus, atomic decode (R14)",
        "payloads": len(PAYLOADS),
        "prefixes_run": sum(len(p) + 1 for p, _ in PAYLOADS.values()),
        "atomic_failures": total_fail,
        "rows": rows,
        "buggy_decoder_caught": bool(caught),
        "discrimination_witnesses": caught[:3],
        "verdict": "PASS" if total_fail == 0 and caught else "FAIL",
        "limit": "one wire type; prefixes only, no multi-frame resynchronisation cases",
    }
    json.dump(report, open("t2.json", "w"), indent=1)
    print("verdict:", report["verdict"])
    print("  payloads:", report["payloads"], " prefixes run:", report["prefixes_run"])
    print("  atomic failures:", report["atomic_failures"])
    print("  buggy decoder caught:", report["buggy_decoder_caught"])
    for w in caught[:3]:
        print("   witness:", w["payload"], "prefix", w["prefix"], "->", w["witness"])
    for r in rows:
        for f in r["failures"][:2]:
            print("   FAIL:", f)


if __name__ == "__main__":
    main()
