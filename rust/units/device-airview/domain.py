"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-airview's exports: reads with each field of every kind, and without it; ends of an axis in
their order and out of it, equal, with steps under and over one, and counts of ticks from none on;
statuses with airView off, on, in the management radio's hands and with a state of every kind; and
seconds around each minute and each hour. Every value is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-airview record

What it leaves out: the classes and the five functions that take one: `tests/airview.rs` compares
them. And whole numbers past 64 bits, which the port gives as the nearest one that it holds
(docs/design.md, Where the Rust program differs from the Python one)."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH, LOW, ZERO = ({"$num": name} for name in ("NaN", "Infinity", "-Infinity", "-0"))
INTS = ("stFreqGridNumPts", "stPowrNum")
NUMBERS = ("stPowrMin", "stPowrDel")
LISTS = ("stFreqGridLabels", "pwrHistogram", "totalSamples", "latestPower", "instantPower")


def pick(*options):
    return rnd.choice(options)


def odd():
    """What a field may hold instead of what it should."""
    return pick(None, True, False, "", "7", " 2.5 ", "x", 0, 1, 2, -3, 2.5, 0.0, ZERO, NAN, HIGH, LOW,
                [], [1], ["x"], {}, {"x": 1})


def read():
    """A read as /airviewdata.cgi gives it, small; one of three has a field of another kind, or
    lacks it."""
    points = rnd.randrange(5)
    counts = [rnd.randrange(90) for _ in range(points)]
    data = {"stFreqGridNumPts": points, "stPowrMin": pick(-125, -125.5), "stPowrDel": pick(2, .5),
            "stPowrNum": rnd.randrange(4), "stFreqGridLabels": [51000000 + 12500 * i
                                                                for i in range(points)],
            "pwrHistogram": [counts], "totalSamples": counts, "latestPower": counts,
            "instantPower": [counts]}
    change = rnd.randrange(9)
    if change == 0:
        del data[pick(*data)]
    elif change < 4:
        data[pick(*INTS, *NUMBERS, *LISTS)] = odd()
    elif change == 4:
        data["stFreqGridLabels"] = [*data["stFreqGridLabels"], odd()]
    return pick(data, data, data, data, data, data, data, data, odd())


def ticks():
    """Two ends, and about how many ticks between them."""
    low = pick(-120, 51000000, 50956250, 0, rnd.randrange(-300, 300), rnd.uniform(-9, 9),
               rnd.randrange(10 ** 9), rnd.uniform(-1e6, 1e6))
    span = pick(rnd.randrange(1, 200), rnd.randrange(1, 10 ** 7), rnd.random(), rnd.random() / 1e5,
                10 ** rnd.randrange(12), 10.0 ** -rnd.randrange(12), 2.5 * 10 ** rnd.randrange(9), 0,
                -rnd.randrange(1, 10 ** 6))
    ends = [low, low + span]
    if rnd.random() < .06:
        ends[rnd.randrange(2)] = pick(NAN, HIGH, LOW, ZERO)
    return ends + pick([], [pick(2, 5, 10, 3, 7, rnd.randrange(1, 60), 1, 0, -4)])


def state():
    return pick(2, 2, 2, 0, 1, 3, -1, True, False, "2", " 2 ", "2.0", "0", "x", "", "1_0", "nan", 2.0,
                .5, None, [2], {"x": 2}, NAN, HIGH, LOW, ZERO)


def provmode():
    left = pick(rnd.randrange(900), rnd.randrange(90) * 60, rnd.randrange(9) * 3600, 3600, 3661, 0,
                str(rnd.randrange(900)), None, "x", -5, 59.9)
    out = {"status": pick(1, 1, -1, -1, 0, 2, "1", "-1", None, "x"), "timeout": left}
    if rnd.random() < .2:
        del out[pick(*out)]
    return pick(out, out, out, out, out, out, out, None, "x", [], {})


def status():
    out = {}
    if rnd.random() < .9:
        out["services"] = pick({"airview": state()}, {"airview": state()}, {"airview": state()},
                               {"airview": 2}, {"dhcpc": True}, None, [], "x")
    if rnd.random() < .7:
        out["provmode"] = provmode()
    return [out]


def seconds():
    whole = pick(0, 1, 59, 60, 61, 120, 3599, 3600, 3601, 3660, 3661, 7200, 7322, 86400,
                 rnd.randrange(900), rnd.randrange(10 ** 6), rnd.randrange(10 ** 15), -1, -61, -3600,
                 -rnd.randrange(10 ** 5))
    return [pick(whole, whole, whole + .5, whole - .25, NAN, HIGH, LOW)
            if rnd.random() < .3 else whole]


CALLS = {"airview_usable": lambda: [read()], "d3_ticks": ticks, "airview_state": status,
         "airview_enabled": status, "airview_running": status, "seconds_to_hms": seconds,
         "management_radio_text": status, "airview_off_text": status}

# At every seed: its legend, the axes of its views, and an axis for each step that d3 chooses.
AT_EVERY_SEED = [
    ("power_legend", []),
    ("d3_ticks", [-120, -60, 5]), ("d3_ticks", [-120, 20, 5]), ("d3_ticks", [50956250, 59043750]),
    ("d3_ticks", [0, 9]), ("d3_ticks", [0, 12]), ("d3_ticks", [0, 30]), ("d3_ticks", [0, 70]),
    ("airview_off_text", [{"services": {"airview": 2}, "provmode": {"status": 1, "timeout": 65}}]),
    ("airview_off_text", [{"services": {"airview": 2}, "provmode": {"status": -1}}]),
    ("airview_off_text", [{"services": {"airview": 0}}]),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}))
for function, arguments in CALLS.items():
    for _ in range(CASES * 2 if function in ("airview_usable", "d3_ticks") else CASES):
        print(json.dumps({"fn": function, "args": arguments()}))
