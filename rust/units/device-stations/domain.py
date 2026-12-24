"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-stations' exports: a status with up to three stations, and half of the times with some field
of another kind, or without it; an earlier read of their bytes, whole, partial or missing; the rows
that `station_rows` gives, with and without a panel; and each format alone. Every value is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-stations record

What it leaves out: numbers past 64 bits, as docs/design.md has it (Where the Rust program differs
from the Python one); rows that `station_rows` does not give, as nothing else makes them; and the
texts of the panel that only device-status or a unit below writes, which gate's `literals` would
take for recorded answers: the other end has here only the fields whose rows `stations.py` names,
and a panel's other labels are made up. device-status' own recording has the whole panel, and
`tests/` has it in a station's."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH, ZERO = ({"$num": name} for name in ("NaN", "Infinity", "-0"))
MACS = ("02:00:00:00:00:02", "02:00:00:00:00:03", "02:00:00:00:00:04")
MODES = ("ap-ptp", "ap-ptmp", "ap", "ap-x", "x-ptp", "sta", "", None)
share = 0                               # of the fields of the case that are not what they should


def pick(*options):
    return rnd.choice(options)


def odd():
    """What a field may hold instead of what it should."""
    return pick(None, None, True, False, "", "7", " 2.5 ", "x", "ñ", 0, 1, 2, 3, -3, 2.5, 0.0, ZERO,
                NAN, HIGH, [], [1, "2"], [None], {}, {"x": 1})


def some(**fields):
    """Each field; at times, some of them of another kind, or missing."""
    out = {}
    for name, value in fields.items():
        chance = rnd.random()
        if chance > share:
            out[name] = value
        elif chance > share / 3:
            out[name] = odd()
    return out


# -- a status

def seconds():
    return pick(0, -1, 59, 3600, 86399, 86400, 172800, rnd.randrange(400000), "90061", None)


def count():
    return pick(0, 999, rnd.randrange(10 ** 5), rnd.randrange(10 ** 12), None, "24000000")


def score():
    return pick(0, 100, 102.5, 95, "87", 1, 205, -3, rnd.randrange(99), None)


def dbm():
    return pick(-62, -87, 0, "-61", None)


def capacity():
    return pick(162500, 121600, 0, 5, 15, 1005, "2500", None, 1234.5)


def end():
    return some(usage=pick(0, 7, 25, 1000, "13", None), cinr=pick(27, 3, 0, None))


def port():
    return {"ifname": pick("eth0", "eth1"), "plugged": pick(True, True, False), "speed": 1000,
            "duplex": pick(True, False)}


def remote():
    return some(hostname=pick("shed", "ñandú", "", None), platform=pick("Rocket", "", None),
                version=pick("XC.qca955x.v8.7.23.40001.260102.0304", "v8.7.1", "x", "", None),
                mode=pick("made-up", None), signal=dbm(), distance=pick(1350, 200, None),
                ethlist=pick([port()], [port(), port()], [], None))


def station(mac):
    airmax = some(dl_capacity=capacity(), ul_capacity=capacity(), tx=end(), rx=end())
    return some(mac=mac, signal=dbm(), noisefloor=dbm(), tx_latency=pick(0, 1, 12, "2", None),
                distance=pick(1350, 0, 299, 301, "7", None), uptime=seconds(),
                lastip=pick("192.0.2.1", "0.0.0.0", "", None), dl_avg_linkscore=score(),
                ul_avg_linkscore=score(), stats=some(rx_bytes=count(), tx_bytes=count()),
                airmax=pick(airmax, airmax, airmax, None), remote=pick(*[remote()] * 5, None))


def status(stations):
    return some(wireless=some(mode=pick(*MODES), sta=stations))


def read():
    """A status, with an earlier read of its stations and the seconds since then."""
    stations = [station(mac) for mac in rnd.sample(MACS, pick(0, 1, 1, 2, 3))]
    if rnd.random() < share:
        stations.append(odd())
    before = {}
    for mac in rnd.sample(MACS, rnd.randrange(1, 4)):
        before[mac] = {"$tuple": [pick(0, 999, 10 ** 13, None, *[rnd.randrange(10 ** 6)] * 4)
                                  for _ in range(2)]}
    since = pick(1.5, 2.0, 5.0, 0.1, rnd.uniform(.5, 20), rnd.uniform(.5, 20), 0.0, -1.0, None)
    return [status(stations), pick(before, before, before, before, {}, None), since]


# -- a row, as `station_rows` gives it

def speed():
    return pick(None, 0.0, 499.5, 999.4, 999.5, 1000.0, 153.6, 1e6, 999499.0, 999500.0, 2.5e9,
                rnd.uniform(0, 1e8), rnd.uniform(0, 1e5))


def panel():
    """The rows of the panel of that end, some of them or none."""
    def rows(*pairs):
        return [{"$tuple": [label, value]} for label, value in pairs if rnd.random() < .7]
    main = rows(("Device Model", "Rocket"), ("Version", "v8.7.23"), ("A role", "mesh"),
                ("A load", "5 %"), ("A date", pick("2026-12-01 10:00:01", 7, 2.5, [], [1, "ñ"])))
    wireless = rows(("Wireless Mode", pick("made-up", "x")), ("Last IP", "192.0.2.1"),
                    ("Distance", "-"), ("A count of bytes, long", "1 / 2"),
                    ("Connection Time", "-"), ("ñ", "+27 dB"))
    ethernet = rows((pick("LAN Speed", "LAN0 / LAN1 Speed"), "1000 Mbps-Full"),
                    ("A cable", "18 m"))
    whole = {"main": main, "wireless": wireless, "ethernet": pick(ethernet, ethernet, [], None)}
    return pick(whole, whole, whole, whole, {}, None)


def row():
    def level():
        return pick(-62, 0, -100, None)
    out = {"mac": pick(*MACS, ""), "name": pick("shed", "ñandú", ""), "model": pick("Rocket", ""),
           "firmware": pick("v8.7.23", ""), "signal": level(), "remote_signal": level(),
           "noise": level(), "latency": pick(0, 12, None), "distance": pick(1350, 0, 100000, None),
           "ip": pick("192.0.2.1", "0.0.0.0", ""), "uptime": pick(312, 86400, 200000, 0, None),
           "downlink": pick("162.50 Mbps", "-"), "uplink": pick("121.60 Mbps", "-"),
           "airtime_tx": "0.7 %", "airtime_rx": "100.0 %",
           "potential": pick("n/a", "100%", "98.5%"),
           "bytes": {"$tuple": [1, None]}, "throughput_rx": speed(), "throughput_tx": speed(),
           "panel": panel()}
    if rnd.random() < .2:
        del out[pick(*out)]
    return out


CALLS = {
    "fmt_bps": lambda: [pick(speed(), rnd.uniform(-10, 2000), rnd.uniform(0, 2e6))],
    "fmt_elapsed": lambda: [pick(seconds(), seconds(), rnd.randrange(-10 ** 6, 10 ** 6), odd())],
    "link_potential": lambda: [some(dl_avg_linkscore=score(), ul_avg_linkscore=score())],
    "station_rows": read,
    "station_text": lambda: [row()],
}


# At every seed (E03-REQ-15.10).
def base(before, since, **fields):
    sta = {"mac": MACS[0], "signal": -62, "uptime": 312,
           "stats": {"rx_bytes": 9000, "tx_bytes": 70}, "remote": {"hostname": "shed"}, **fields}
    return "station_rows", [{"wireless": {"mode": "ap-ptmp", "sta": [sta]}}, before, since]


def bytes_of(rx, tx, mac=MACS[0]):
    return {mac: {"$tuple": [rx, tx]}}


AT_EVERY_SEED = [
    *(base(before, 2.0) for before in (
        None, {}, bytes_of(1000, 10, MACS[1]), bytes_of(None, 10), bytes_of(1000, None),
        bytes_of(None, None), bytes_of(1000, 10), bytes_of(9001, 71), bytes_of(9000, 71),
        bytes_of(0, 0))),
    *(base(bytes_of(1000, 10), since) for since in (0.0, -1.0, None, 0.5)),
    *(base(bytes_of(1000, 10), 2.0, stats=stats) for stats in (
        None, {}, {"rx_bytes": 9000}, {"tx_bytes": 70}, {"rx_bytes": 0, "tx_bytes": 0})),
    *(("fmt_bps", [bps]) for bps in (None, 0.0, 999.0, 999.49, 999.5, 1000.0, 999499.0, 999500.0)),
    *(("fmt_elapsed", [s]) for s in (-1, 0, 86399, 86400, 172799, 172800, None)),
    *(("link_potential", [{"dl_avg_linkscore": of, "ul_avg_linkscore": of}]) for of in (
        0, 100, 102.5, 105)),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, draw in CALLS.items():
    for _ in range(CASES * (3 if function.startswith("station_") else 1)):
        share = pick(0, 0, .02, .05, .15) if function == "station_rows" else pick(0, 0, .1, .2)
        print(json.dumps({"fn": function, "args": draw()}, ensure_ascii=False))
