"""Two bounded decoders for T2's prefix corpus.

Wire type under test (a frame, deliberately simple and deliberately hostile):

    frame := u8 count , count * ( u16 len , len * u8 )
    declared maxima: count <= 8, len <= 64

`decode_atomic` is the conforming shape required by R14 / section 66.3: it
validates the declared bounds against the bytes before it materialises
anything, and either yields the whole value or refuses with an offset.

`decode_optimistic` is the shape R14 forbids, kept in the corpus on purpose:
a test that cannot fail on a buggy implementation tests nothing. The T2 run
requires the atomic decoder to pass every prefix and the optimistic one to be
caught.
"""
MAX_COUNT = 8
MAX_LEN = 64


class DecodeError(Exception):
    def __init__(self, offset, expected, observed):
        self.offset, self.expected, self.observed = offset, expected, observed
        super().__init__("at %d: expected %s, observed %s" % (offset, expected, observed))


def decode_atomic(buf):
    """Validate, then materialise. All or nothing."""
    if not buf:
        raise DecodeError(0, "count byte", "end of input")
    count = buf[0]
    if count > MAX_COUNT:
        raise DecodeError(0, "count <= %d" % MAX_COUNT, count)
    # phase 1: walk the header/length structure without building values
    spans, pos = [], 1
    for i in range(count):
        if pos + 2 > len(buf):
            raise DecodeError(pos, "u16 length for entry %d" % i, "end of input")
        ln = int.from_bytes(buf[pos:pos + 2], "big")
        if ln > MAX_LEN:
            raise DecodeError(pos, "len <= %d" % MAX_LEN, ln)
        start = pos + 2
        if start + ln > len(buf):
            raise DecodeError(start, "%d bytes for entry %d" % (ln, i), len(buf) - start)
        spans.append((start, start + ln))
        pos = start + ln
    # phase 2: nothing above could have produced a partial value
    return [buf[a:b] for a, b in spans], pos


def decode_optimistic(buf):
    """The R14-violating shape: build as you go, return what you have."""
    out, pos = [], 1
    if not buf:
        return out, 0, False
    count = buf[0]
    for _ in range(count):
        if pos + 2 > len(buf):
            return out, pos, False          # partial value escapes to the caller
        ln = int.from_bytes(buf[pos:pos + 2], "big")
        start = pos + 2
        if start + ln > len(buf):
            return out, start, False        # partial value escapes here too
        out.append(buf[start:start + ln])
        pos = start + ln
    return out, pos, True
