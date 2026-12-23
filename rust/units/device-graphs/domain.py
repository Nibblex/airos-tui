"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-graphs' exports: points of every size a chart has, none, equal and below zero, widths that
group them and wider ones, tops at zero and under the points; and numbers around each change of
unit, of decimals and of rounding. Every value is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-graphs record

What it leaves out: the classes and `chart_lines`, which takes one, with the kinds of value that a
status may hold: `tests/graphs.rs` compares them."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH, LOW, ZERO = ({"$num": name} for name in ("NaN", "Infinity", "-Infinity", "-0"))


def pick(*options):
    return rnd.choice(options)


def near(value):
    """A number beside one where the text changes."""
    return value + pick(0, 0, 1, -1, .5, -.5, .49, -.51, .001, -.001) * pick(1, 1, value / 1000)


def rate():
    """Bits a second, with the ends of each unit and of each number of decimals."""
    usual = pick(10, 100, 999.5, 1000) * pick(1, 1000, 1e6)
    return pick(near(usual), near(usual), rnd.random() * 10 ** rnd.randrange(12),
                rnd.randrange(3 * 10 ** 8), 0, 0.0, ZERO, -near(usual), 1e17, NAN, HIGH, LOW)


def latency():
    return pick(round(rnd.random() * 60, 1), round(rnd.random() * 60, 1), rnd.randrange(300),
                rnd.random() * 400, near(10), 0.0, 100.0, 0.05, 0.25, -rnd.random() * 9, ZERO, 1e17,
                NAN, HIGH, LOW)


def points():
    """A chart's points: of any size, with groups of zeros, and few of them no points at all."""
    size = pick(120, 120, 120, 6, 40, 7, 1, 0, rnd.randrange(200))
    high = pick(1, 8, 60, 1e6, 3e8)
    kinds = pick([0.0], [1], [0.0, 1, 1], [0.0, 0.0, 0.0, 1], [-1, 0.0, 1, 1], [1, 1, 1, None])
    out = [kind and (kind * high * rnd.random()) for kind in rnd.choices(kinds, k=size)]
    # (a chart has neither: only one of ten lists does)
    odd = pick(NAN, HIGH, LOW, ZERO) if rnd.random() < .1 else 0.0
    return high, [odd if value is None else value for value in out]


def drawn():
    high, values = points()
    width = pick(40, 40, 120, 30, 200, 1, 2, 7, 100, rnd.randrange(1, 130), 0, -1, -30, -200)
    numbers = [v for v in values if not isinstance(v, dict)]
    top = pick(max(numbers, default=0.0), max(numbers, default=0.0), high, high / 3, 2 * high,
               pick(0.0, -1.5, 0, NAN, HIGH))
    return [values, width, top]


CALLS = {"fmt_chart_bps": lambda: [rate()], "sparkline": drawn, "fmt_ms": lambda: [latency()]}

# At every seed: a chart that has just started, and one block of each height.
AT_EVERY_SEED = [
    ("sparkline", [[0.0] * 120, 40, 0.0]),
    ("sparkline", [[0.0, *range(1, 9)], 9, 8]),
    ("sparkline", [[1.0], 0, 1.0]),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}))
for function, arguments in CALLS.items():
    for _ in range(CASES * 2):
        print(json.dumps({"fn": function, "args": arguments()}))
