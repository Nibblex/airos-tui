"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-tools' exports: links of both flavors, with signals, chains and masks of every kind; what the
survey, the discovery, the ping, the traceroute and the speed test answer, with fields of every kind
and without them; tables that already have a device, by its MAC and by its address; and what a user
types in each field, at both ends of its range. Every value is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-tools record

What it leaves out: whole numbers past 64 bits, as docs/design.md has it (Where the Rust program
differs from the Python one); a link, an access point of the list and a hop of another shape than
`align_link`, `survey_aps` and `trace_row` give, as nothing else makes one; and the values that only
the code of a dependency writes, which gate's `literals` would take for a recorded answer."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH, ZERO = ({"$num": name} for name in ("NaN", "Infinity", "-0"))
MACS = ("02:00:00:00:00:01", "02:00:00:00:00:02", "02:00:00:00:0A:0B", "0200000000AA")
IPS = ("192.0.2.1", "192.0.2.20", "192.0.2.3", "198.51.100.7", "10.0.0.300", "2001:db8::1")
MODES = ("ap-ptp", "ap-ptmp", "sta-ptp", "sta-ptmp")


def pick(*options):
    return rnd.choice(options)


def odd():
    """What a field of an answer may hold instead of what it should."""
    return pick(None, True, False, "", "7", " 2.5 ", "x", "ñ", 0, 1, 2, 3, -3, 2.5, 0.0, ZERO, NAN,
                HIGH, [], [1, "2"], ["x"], {}, {"x": 1})


def some(**fields):
    """Each field, most times: one of twelve is missing, and one of twelve is of another kind."""
    out = {}
    for name, value in fields.items():
        chance = rnd.randrange(12)
        if chance:
            out[name] = odd() if chance == 1 else value
    return out


# -- the alignment

def entry(**more):
    rssi = rnd.randrange(97)
    level = pick("noisefloor", "noisefloor", "noisef")
    return some(signal=pick(-rnd.randrange(30, 97), -rnd.randrange(30, 97), -20, -25, -24, 0, 12,
                            "-65", None),
                rssi=pick(rssi, rssi, rssi, str(rssi), 0, 36, -4, None),
                chainrssi=pick([rssi, rssi - pick(0, 1, 5, 6, 20), 0], [rssi, rssi - 5], [rssi],
                               [rssi, None], [], [str(rssi), "x"], None),
                rx_chainmask=mask(), **{level: pick(-rnd.randrange(80, 99), 0, "-90", None)}, **more)


def mask():
    return pick(3, 3, 3, 7, 1, 2, 0, "3", None, -1)


def cinr():
    return some(cinr=pick(rnd.randrange(40), rnd.randrange(40), 3, None, 24.0, True))


def station():
    return some(mac=pick(*MACS), remote=pick(entry(hostname=pick("tower", "shed", "")), {}, None),
                airmax=pick(some(rx=cinr(), tx=cinr()), None), **entry())


def link_status():
    if rnd.random() < .5:
        stations = [pick(station(), station(), station(), "x", None) for _ in range(rnd.randrange(4))]
        wireless = some(sta=stations, rx_chainmask=mask())
        flavor = "v8"
    else:
        wireless = entry(essid=pick("link-1", "ñandú", ""))
        flavor = "v6"
    return [some(wireless=wireless), flavor] + pick([], [None], [pick(*MACS)])


def link_side():
    """A side as align_link gives it."""
    signal = pick(-rnd.randrange(30, 97), -rnd.randrange(30, 97), -20, None)
    chains = pick([signal, -rnd.randrange(30, 97)], [-60, -66], [None, None], [-61, None], [2, -40])
    return {"signal": signal, "percent": rnd.randrange(101), "chains": chains,
            "imbalance": rnd.randrange(12), "imbalance_high": pick(True, False),
            "saturated": pick(True, False, False), "noise": pick(-rnd.randrange(80, 99), 0, None, 4)}


def link():
    figures = [pick(rnd.randrange(40), rnd.randrange(40), 3, None, "24", 24.5, True) for _ in "rt"]
    return {"name": pick("tower", "shed", "", 7), "local": link_side(),
            "remote": pick(link_side(), link_side(), None), "cinr": pick({"$tuple": figures},
                                                                        {"$tuple": figures}, None)}


def best():
    """The best signals seen: none yet, or stronger, equal and weaker ones."""
    return {key: pick(-rnd.randrange(30, 97), None) for key in ("local", "remote")
            if rnd.random() < .6}


# -- the survey

def network():
    """An access point as /survey.json.cgi gives it."""
    return some(mac=pick(*MACS), essid=pick("link-1", "cafe", "", None), hostname=pick("tower", ""),
                ieee_mode=pick("11ac", "11na", "11naht40", "AC", ""), mode=pick("Master", "Ad-Hoc"),
                airmax_ie=pick("enabled", "enabled", "off"), airmax_mode=pick("ptp", "ptmp"),
                htcap=pick(0, 1, 2, "2"), signal_level=pick(-60, "-71"), noise_level=-92,
                encryption=pick("wpa2", "WPA", "none", "-", "wep", "straße"),
                auth_suites=pick("PSK", "802.1X"), frequency=pick(5745, 5.18, "5180"),
                center1=pick(5745, 5755))


def survey():
    networks = [pick(network(), network(), network(), odd()) for _ in range(rnd.randrange(5))]
    data = some(scan_status=pick("scanning", "completed"), scan_data=networks)
    return [pick(data, data, data, data, data, data, data, odd())]


def access_point():
    """One as survey_aps gives it."""
    return {"mac": pick(*MACS), "essid": pick("link-1", "cafe", ""), "op_mode": pick(
                "Master", "Master", "Master", "Ad-Hoc", ""), "airmax": pick(True, True, False),
            "airmax_mode": pick("ptp", "ptmp", "ptmp", ""), "htcap": pick(0, 1, 2, None),
            "encryption": pick("WPA2", "WPA", "NONE", "-", "", "WEP"),
            "auth": pick("PSK", "802.1X", "WPA-EAP/802.1x", "")}


def modes():
    return pick(list(MODES), list(MODES), ["sta-ptmp"], ["ap-ptmp", "sta-ptp"], [])


def width():
    return pick(0, 0, 10, 20, 30, 40, 50, 60, 80, 5)


def changes():
    state = {"ptp": pick(True, False), "chanbw": width()}
    return [access_point(), state, width(), modes(), pick(True, False)]


def frequency():
    value = pick(5745, 5180.5, 2412, "5.18", "5745", 100, 100.5, 5.7455, 5.1805, True, "x", odd())
    return [some(frequency=value)]


# -- the discovery

def device():
    ip = pick(*IPS)
    more = pick([ip, pick(*IPS)], {"eth0": pick(*IPS), "ath0": [pick(*IPS), 7]}, {"lan": {"ip": ip}},
                pick(*IPS), "192.0.2.1 ", None)
    return some(hwaddr=pick(*MACS), hostname=pick("tower", "shed", "", None),
                product=pick("LiteBeam 5AC", "NanoStation M5", ""), ipv4=pick(ip, ip, ip, ""),
                fwversion=pick("XC.qca955x.v8.7.19.48279.250811.0636", "XM.ar7240.v6.3.24", "v8.7.1",
                               "WA.v8.7.14", "x", "", None),
                wmode=pick(2, 3, "2", "3", 1, None), essid=pick("link-1", ""), addresses=more,
                uptime=pick(rnd.randrange(400000), str(rnd.randrange(4000)), 0, 90061, -5, None))


def known():
    """The table that merge_found changes: by MAC, and by address where there is none."""
    keys = [mac.replace(":", "").lower() for mac in MACS] + list(IPS)
    return {key: device() for key in rnd.sample(keys, rnd.randrange(5))}


# -- the network tools

def typed(*usual):
    text = pick(*usual)
    return pick(text, text, f" {text}\t", str(text) + "x", "", "  ", None, "٣", "-1", "+5", 2.5)


def reply():
    time = pick(rnd.randrange(300), round(rnd.random() * 90, 2), 0.0, rnd.random(), 1500.5)
    if rnd.random() < .3:
        return {"host": pick(*IPS), "timeout": True, "error": pick(True, False)}
    out = {"host": pick(*IPS, "a-host-whose-name-is-far-longer-than-its-column.example", None, ""),
           "time": odd() if rnd.random() < .04 else time, "ttl": pick(64, 63.0, None)}
    return pick(out, out, out, out, dict(out, timeout=False), dict(out, error=True))


def replies():
    return [[reply() for _ in range(pick(0, 1, 2, 3, 5, 7))]]


def hop():
    times = pick([1.5, 2, 3.0], [0.4], [], None, ["1.2", None], "12", 7, {"x": 1})
    out = some(hop=pick(1, 2, 12, 3.0, "4"), hostname=pick("gateway.example", "", None),
               ip=pick(*IPS, None), rtts=times)
    return dict(out, timeout=pick(True, True, False)) if rnd.random() < .4 else out


def hop_row():
    """One as trace_row gives it."""
    return {"hop": pick(1, 2, 12, 3.0, None, "4"), "host": pick(
                "gateway.example", "", "a-hop-whose-name-is-far-longer-than-its-column.example"),
            "ip": pick(*IPS, ""), "responses": pick("1.5 · 2 · 3", "* · * · *", "")}


def hops():
    rows = [hop_row() for _ in range(pick(0, 1, 2, 4))]
    return [rows] + pick([], [None], ["No answer"], [""])


def series():
    return pick([round(rnd.random() * 300, 3) for _ in range(rnd.randrange(4))], [7], [], None, "12",
                {"a": 1}, 7)


def progress():
    figure = {f"{of}_{side}": pick(round(rnd.random() * 300, 3), 0, 12, None, "7")
              for of in ("avg", "max", "min") for side in ("rx", "tx")}
    return some(rx_speed=series(), tx_speed=series(), **figure)


def direction():
    return pick("dx", "rx", "tx")


def speed():
    usual = pick(round(rnd.random() * 300, 3), 0, 12, 0.005, 1.005, 999.995, 2.5)
    return odd() if rnd.random() < .04 else usual


def panel():
    figures = {f"{of}_{side}": speed() for of in ("curr", "avg", "max") for side in ("rx", "tx")}
    ping = pick(None, 0.0, round(rnd.random() * 90, 2), 1.005, NAN)
    return [figures, direction(), ping, pick("Running", "Done", ""), elapsed()]


def elapsed():
    return pick(rnd.randrange(10 ** 5), rnd.random() * 10 ** 5, rnd.randrange(10 ** 8), 0, 59999,
                60000, 3599999, 3600000, -1, -60001, 999.9, *([NAN, HIGH] if rnd.random() < .2 else []))


CALLS = {
    "align_link": link_status,
    "align_text": lambda: [pick(link(), link(), link(), link(), link(), None), best()],
    "survey_aps": survey,
    "survey_selectable": lambda: [access_point(), width(), modes()],
    "survey_changes": changes,
    "survey_frequency": frequency,
    "found_mode": lambda: [pick(1, 2, 3, "2", "3", 2.9, odd())],
    "found_addresses": lambda: [device()],
    "merge_found": lambda: [known(), [device() for _ in range(rnd.randrange(4))]],
    "found_list": lambda: [known()],
    "found_line": lambda: [device()],
    "format_found": lambda: [device()],
    "valid_ip": lambda: [pick(*IPS, "", "192.0.2.1 ", "::", "fe80::1%eth0", "192.0.02.1", "1.2.3",
                              "::ffff:192.0.2.1", "256.1.1.1", "x")],
    "ping_problem": lambda: pick(["ip", typed(*IPS)], ["count", typed(5, "1", 0, "007", 10 ** 15)],
                                 ["size", typed(56, "28", "27", 65507, "65508", 0)]),
    "ping_stats": replies,
    "ping_text": replies,
    "trace_problem": lambda: [typed(*IPS, "gateway.example")],
    "trace_row": lambda: [hop()],
    "trace_text": hops,
    "speedtest_problem": lambda: pick(
        ["port", typed(80, "443", 1, 0, 65535, "65536", "50841", "53762", 61780, 8080)],
        ["duration", typed(30, "10", 9, 99, "100")], ["user", typed("tower")],
        ["pass", typed("made-up")]),
    "speedtest_values": lambda: [progress(), direction()],
    "speedtest_done": lambda: [some(state=pick(10, "10", 3, None), duration=pick(
        rnd.randrange(60), 29.9, 30, "30", None)), pick(30, 10, 99)],
    "ms_to_time": lambda: [elapsed()],
    "speedtest_text": panel,
}

# At every seed: the best signal with a stronger one, a weaker one and none, and a device that is
# already in the table, by its MAC and by its address.
SIDE = {"signal": -60, "percent": 55, "chains": [-61, -68], "imbalance": 7, "imbalance_high": True,
        "saturated": False, "noise": -92}
LINK = {"name": "tower", "local": SIDE, "remote": dict(SIDE, signal=None, chains=[None, None]),
        "cinr": {"$tuple": [24, 31]}}
OLD = {"hwaddr": MACS[0], "ipv4": IPS[0], "hostname": "old"}
TABLE = {"020000000001": OLD, IPS[1]: {"ipv4": IPS[1]}, "020000000002": {"hwaddr": MACS[1]}}
AT_EVERY_SEED = [
    ("align_text", [None, {"local": -60}]),
    *(("align_text", [LINK, seen]) for seen in ({}, {"local": -70}, {"local": -50, "remote": -55})),
    ("merge_found", [TABLE, [dict(OLD, hostname="new"), {"ipv4": IPS[1], "hostname": "new"},
                             {"hwaddr": MACS[2]}, {}]]),
    *(("speedtest_problem", ["port", port]) for port in ("50840", "50841", "53762", 61780, 61781)),
    ("speedtest_problem", ["port", "1"]), ("speedtest_problem", ["duration", "99"]),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}))
for function, arguments in CALLS.items():
    for _ in range(CASES):
        print(json.dumps({"fn": function, "args": arguments()}))
