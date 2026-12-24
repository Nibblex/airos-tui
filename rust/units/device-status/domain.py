"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-status' exports: what an antenna answers of both webs, whole, with its other end or with up
to 41 stations, and half of the times with some field of another kind, or without it; coordinates
of both ends at a distance that is, or is not, the measured one; and each part of it alone. Every
value is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-status record

What it leaves out: numbers past 64 bits, as docs/design.md has it (Where the Rust program differs
from the Python one); and the answers that gate's `literals` would take for recorded ones, as only
a unit below writes them, or the Python does in several lines: alone, the names of the network
modes, UISP's states without a time, the limits of the widths of 30, 50 and 60 MHz, and what the
program says of the two known errors of PPPoE. The first three are in the text of `format_status`,
or decide it, and `tests/spanish.rs` has them all. And airOS 6's names of a mode and of the SSID's
key, which device-wireless writes: both are made up here."""
import json
import math
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH, ZERO = ({"$num": name} for name in ("NaN", "Infinity", "-0"))
DEGREE = 111319.49                      # m
MODES = ("ap-ptp", "ap-ptmp", "sta-ptp", "sta-ptmp")
share = 0                               # of the fields of the case that are not what they should


def pick(*options):
    return rnd.choice(options)


def odd():
    """What a field may hold instead of what it should."""
    return pick(None, None, True, False, "", "7", " 2.5 ", "x", "ñ", 0, 1, 2, 3, -3, 2.5, 0.0, ZERO,
                NAN, HIGH, [], [1, "2"], ["x"], {}, {"x": 1})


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


def often(value, of=.8):
    return value if rnd.random() < of else None


# -- the parts of a status

def seconds():
    return pick(rnd.randrange(200), rnd.randrange(400000), 0, -1, 86399, 86400, "90061", 3600.5,
                None)


def ram():
    return pick(67108864, 67108864, 62914560, 131072000, 0, None, 1, 131072000.0)


def free():
    return pick(21000000, 0, 67108864, 70000000, None, -5, 5.5)


def service():
    total = pick(300000, 20000, 7, 0, -10)
    return some(time=total, link=pick(total, total - 1, total // 2, 0, None))


def uisp():
    return pick({"status": 2, "timestamp": "2026-12-01 10:00:00"}, {"status": 2, "timestamp": "-"},
                {"status": 2, "timestamp": 0}, {"status": 2}, {"status": 1}, {"status": 0}, {},
                None)


def dated_uisp():
    """The states whose text is only of this case."""
    return pick({"status": 2, "timestamp": f"2026-12-01 10:00:{rnd.randrange(10, 60)}"}, None, 7,
                "x")


def host():
    return some(hostname=pick("tower", "ñandú", ""),
                devmodel=pick("LiteBeam 5AC ", "\x1fRocket", ""),
                fwprefix=pick("XC", "", None), fwversion=pick("v8.7.19", "v6.3.24", None),
                netrole=pick("bridge", "router", "soho", "mesh", None),
                time=pick("2026-12-01 10:00:00", "", None), uptime=seconds(),
                cpuload=pick(98.0, 3.2816, 0.5, 1.5, 2.5, 7, None),
                cputotal=pick(None, None, 200, 300.5, 0), cpubusy=pick(None, 1, 99, 0, 12.5),
                totalram=ram(), freeram=free())


def polling():
    """The frame, the capacities or airMAX's quality, and the automatic power control."""
    capacity = pick(162500, 121600, 500, 1500, 2500, 0, None, 1234.5)
    return some(fixed_frame=pick(True, False, False, 0), ff_frame_dur=pick(5, 8, None, "10"),
                gps_sync=pick(True, False), flex_mode=pick(0, 1, 2, None, "1"),
                atpc_status=pick(0, 1, 2, 3, 4, 5, None),
                dl_capacity=pick(capacity, capacity, None), ul_capacity=pick(capacity, 0, None),
                quality=pick(97, None), capacity=pick(82, None))


def counters():
    return {name: pick(rnd.randrange(10 ** 4), rnd.randrange(10 ** 12), 0, None, 999, 1000, 10000,
                       100000, 999500, "24000000") for name in ("tx_bytes", "rx_bytes")}


def place(lat=None, lon=None):
    if lat is None:
        lat, lon = rnd.uniform(-60, 60), rnd.uniform(-170, 170)
    write = pick(float, float, str, lambda x: f" {x}m")
    return some(fix=pick(1, 1, 1, 1, 0, "1", 2, None), sats=pick(12, 0, "9", None),
                dop=pick(25, 20, 17.5, 12, 8, 6, 4, 3, 1.8, 1.2, .5, 0, "2.1", None),
                lat=write(lat), lon=write(lon), alt=pick(120.5, "87", -3, 0, None, "x"))


def port():
    return some(ifname=pick("eth0", "eth0", "eth1", "eth10", "eth", "eth0.7", "eth²", "ath0",
                            "br0"),
                plugged=pick(True, True, True, False, 1), speed=pick(1000, 100, 0, -1, "10", None),
                duplex=pick(True, False, 1, 0, 1.0, None, 2),
                snr=pick([30, 30, 30, 31], [28, 27, 0, 29], [0, 0, 0, 0], [-1, 5, None, "7"], [30],
                         [1, 2, 3, 4, 5], [], None, "1234"),
                cable_len=pick(18, 19, 20, 120, 0, -1, None))


def interface(name=None):
    status = {**port(), **some(**counters(), ipaddr=pick("0.0.0.0", "192.0.2.2", "", None))}
    status.pop("ifname", None)
    if name is None:
        name = pick("eth0", "eth0", "eth1", "ath0", "br0", "wlan0", "ñ", "eth٣")
    out = some(ifname=name, enabled=pick(True, True, True, True, True, True, 0, None),
               status=status)
    return pick(out, out, out, {**port(), **out, "status": None})


def interfaces():
    names = pick(("eth0", "ath0", "br0"), ("eth0", "eth1", "ath0"), ("ath0",), ("wlan0", "eth0"),
                 (None, None), ())
    return [interface(name) for name in names] + [odd()] * (rnd.random() < share)


def width():
    return pick(10, 20, 40, 80, 30, 50, 60, 5, "20", None)


def meters(chanbw=None):
    """A distance; around the one from which its web warns, for a width."""
    limit = {10: 37500, 30: 15000, 60: 15000, 50: 18000}.get(chanbw, 22500) / 1.17
    return pick(int(limit), int(limit) + 1, 1350, 299, 300, 301, 100000, rnd.randrange(60000),
                rnd.randrange(3000), 0, None)


# -- the other end

def remote(unms=uisp, roles=("bridge", "router", "mesh", "", None), gps=None):
    return some(hostname=pick("shed", "ñ", "", None),
                platform=pick("Rocket", "LiteBeam 5AC", "", None),
                version=pick("XC.qca955x.v8.7.23.40001.260102.0304", "v8.7.1", "x.y.z.t", "", None,
                             8),
                netrole=pick(*roles), unms=unms(), cpuload=pick(3.2816, 98, 2.5, None, "7", True),
                totalram=ram(), freeram=free(), time=pick("2026-12-01 10:00:01", None),
                uptime=seconds(), mode=pick(*MODES, "ap", "x", None), distance=meters(),
                **counters(),
                noisefloor=pick(-89, 0, None), service=pick(service(), service(), None),
                ethlist=pick([port()], [port(), port()], [], None), signal=pick(-61, 0, None),
                gps=place() if gps is None else gps)


def station(**kinds):
    def ends():
        cinr = pick(27, 3, 0, -2, None, "25")
        return some(cinr=cinr, usage=7)
    airmax = some(tx=ends(), rx=ends(), dl_capacity=pick(162500, 0, None),
                  ul_capacity=pick(121600, 0, 2500, None))
    return some(mac=pick("02:00:00:00:00:02", "02:00:00:00:00:03", None), signal=pick(-62, 0, None),
                lastip=pick("192.0.2.1", "", None), uptime=seconds(),
                airmax=pick(airmax, airmax, None),
                distance=pick(1350, 0, None), remote=pick(*[remote(**kinds)] * 5, None))


# -- a whole status

def wireless(stations, chanbw, distance):
    return some(essid=pick("link-1", "ñandú", "", None),
                mode=pick(*MODES, *MODES, "ap", "sta", "x"),
                frequency=pick(5250, 5180.5, "5250", "5250 MHz", 0, "", None),
                channel=pick(None, 50, "149"), center1_freq=pick(5260, 5250, 0, None),
                chanbw=chanbw, ieeemode=pick("11ACVHT40", "", None),
                opmode=pick("11NA-HT40", None, 0),
                security=pick("WPA2", "none", None), txpower=pick(24, 0, "", None, -4),
                noisef=pick(-87, 0, None), distance=distance, signal=pick(-60, 0, None),
                ccq=pick(991, 1000, 0, None, "x"), txrate=pick("130", 0, None),
                rxrate=pick("117.5", None), count=pick(len(stations), None),
                polling=pick(polling(), polling(), polling(), None),
                service=pick(service(), service(), None), sta=stations)


def linked():
    """A status with one other end, both with coordinates, at a distance that is the measured one
    times a factor."""
    chanbw = width()
    distance = pick(meters(chanbw), meters(chanbw), 1000, 20000) or 1350
    lat, lon = rnd.uniform(-60, 60), rnd.uniform(-170, 170)
    apart = distance * pick(.5, .82, .84, 1, 1.02, 1.16, 1.18, 1.19, 1.21, 1.3, 4) / DEGREE
    away = pick(0, 0, rnd.uniform(0, 6))
    there = place(lat + apart * math.cos(away), lon + apart * math.sin(away) / math.cos(
        math.radians(lat)))
    other = station(gps=there)
    if isinstance(other.get("remote"), dict) and rnd.random() < .9:
        other["distance"] = distance
        there["fix"] = 1
    out = status([other], chanbw, distance)
    here = {"lat": lat, "lon": lon, "fix": 1}
    if rnd.random() < .5:
        out["gps"] = {**place(), **here}
        return out, None
    out["gps"] = pick(None, {"fix": 0})
    return out, {"system.latitude": f"{lat:.7f}", "system.longitude": f"{lon:.7f}"}


def status(stations=None, chanbw=None, distance=None):
    if stations is None:
        stations = [station() for _ in range(pick(0, 1, 1, 1, 2, 3))]
        chanbw = width()
        distance = meters(chanbw)
        if rnd.random() < share:
            stations.append(odd())
    return some(host=host(), wireless=wireless(stations, chanbw, distance), interfaces=interfaces(),
                unms=uisp(), ntpclient=pick({"last_sync": "2026-12-01 09:00:00"}, {}, None),
                gps=place())


def location():
    """A configuration, of which only the Location counts here."""
    text = pick("40.1234567", "-3.5", "0", "", "x", "12 N",
                "1e999" if rnd.random() < share else "7")
    return pick({"system.latitude": text, "system.longitude": pick("20.7654321", text)},
                {"system.latitude": text}, {})


def flavor():
    return pick("v8", "v8", "v8", "v6", "v6", None)


def text_of():
    st, cfg = pick(linked(), (status(), pick(None, location())), (status(), None))
    board = pick(None, {}, {"feature.gps": "1"}, {"feature.gps": "1"}, {"feature.gps": "0"})
    return [st, flavor(), pick("", "WA.ar934x.v8.7.25.48568.260730.1010", "v8.7.19", "x"),
            pick(None, True, True, False), cfg, board]


def where():
    st, cfg = pick(linked(), (status(), location()))
    other = pick(None, None, station(), {})
    return pick([st], [st, cfg], [st, cfg, other], [{}, None, other], [{}, cfg])


def pppoe():
    fields = {name: pick("192.0.2.9", "tower", "", None, 7) for name in (
        "name", "iplocal", "ipremote", "dns1", "dns2", "duration")}
    error = pick(None, None, "", " made-up ñ ", "made-up", odd() if rnd.random() < share else "x")
    return some(local=pick(None, None, False, True), error=error, **fields)


def pppoe_state():
    info = pppoe()
    if rnd.random() < .4:
        info["error"] = pick("not connected", " Not Connected\n", "PPPoE is not enabled.")
    return info


def changes():
    """What `Config.diff` gives: each key with its text before and after."""
    power = pick("24", "20", "-4", "x", None, " 7 ")
    pairs = [["radio.1.txpower", pick("10", None), power], ["made-up.1.ssid", None, "made-up"],
             ["radio.1.txpower.x", "1", "2"]]
    return [{"$tuple": pair} for pair in rnd.sample(pairs, rnd.randrange(4))]


CALLS = {
    "format_pppoe": lambda: [pppoe()],
    "pppoe_line": lambda: [pppoe_state()],
    "wireless_mode_label": lambda: [pick(*MODES, "ap", "sta", "aprepeater", "apwds", "stawds",
                                         odd())],
    "fmt_bytes_if": lambda: [pick(*counters().values(), -rnd.randrange(10 ** 7), odd())],
    "fmt_distance": lambda: pick([meters()], [pick(meters(), odd())],
                                 [rnd.uniform(0, 60000), False],
                                 [None, False], [rnd.randrange(60000), False]),
    "no_ack_distance": lambda: [pick(10, 20, 40, 80, 5, "10", "20", 20.5, odd())],
    "distance_limit_reached": lambda: [float(meters(chanbw := width()) or 1), some(
        wireless=wireless([], chanbw, 7))],
    "coordinates": where,
    "distance_between": lambda: [{"$tuple": [lat := rnd.uniform(-60, 60), lon := rnd.uniform(
        -170, 170)]}, {"$tuple": [lat + rnd.uniform(-.5, .5), lon + rnd.uniform(-.5, .5)]}],
    "gps_rows": lambda: [place()],
    "service_uptime": lambda: [pick(service(), service(), odd())],
    "tdd_framing": lambda: [polling()],
    "ethernet_rows": lambda: [[pick(port(), port(), interface(), interface(), odd())
                               for _ in range(rnd.randrange(4))]],
    "remote_rows": lambda: [station(unms=dated_uisp, roles=("mesh", "", None)), pick(True, False)],
    "wlan_disabled": lambda: [some(interfaces=[some(
        ifname=pick("ath0", "ath0", "eth0"), enabled=pick(False, False, True, 0, None))
        for _ in range(rnd.randrange(4))])],
    "format_status": text_of,
    "short_status": lambda: [status()],
    "power_report": lambda: [changes(), some(wireless=some(
        txpower=pick(24, "24", 20, 7, None, "x"), polling=polling()))],
}


# At every seed (E03-REQ-15.10).
def end(n=1, **fields):
    return {"mac": f"02:00:00:00:01:{n:02x}", "signal": -62, "distance": 1350, "uptime": 312,
            **fields}


def base(mode="ap-ptmp", stations=1, wireless=None, **fields):
    """A right status with that mode and that many stations."""
    sta = stations if isinstance(stations, list) else [end(n) for n in range(stations)]
    of = {"mode": mode, "essid": "link-1", "chanbw": 40, "distance": 1350, "sta": sta,
          "service": {"time": 300000, "link": 299999}, **(wireless or {})}
    return {"host": {"hostname": "tower", "uptime": 86400}, "wireless": of, "interfaces": [
        {"ifname": "ath0", "enabled": True, "status": {"tx_bytes": 999500, "rx_bytes": 999}}],
        **fields}


def measured(distance, width=40, polling=None, mode="ap-ptmp"):
    return base(mode, [end(distance=distance)], {"distance": distance, "chanbw": width,
                                                 "polling": polling or {"flex_mode": 0}})


def apart(distance, between, polling=None):
    """Both ends with GPS, `between` metres one from the other."""
    there = {"gps": {"lat": 10 + between / DEGREE, "lon": 20}}
    st = measured(distance, polling=polling)
    st["wireless"]["sta"][0]["remote"] = there
    return st


def screen(st, web="v8", ntp=None, cfg=None, board=None, version=""):
    return ("format_status", [st, web, version, ntp, cfg, board])


HERE = {"system.latitude": "10.0", "system.longitude": "20.0"}
GPS = {"feature.gps": "1"}
SKY = {"fix": 1, "sats": 9, "dop": 1.2, "lat": 10.0, "lon": 20.0, "alt": 87}
FRAMES = ({"fixed_frame": True, "ff_frame_dur": 5}, {"flex_mode": 1}, {"flex_mode": 0})
LIMITS = ((10, 32051), (20, 19230), (40, 19230), (80, 19230), (30, 12820), (60, 12820), (50, 15384))
ATH0_OFF = {"ifname": "ath0", "enabled": False}
AT_EVERY_SEED = [
    *(screen(base(mode, count), web) for web in ("v8", "v6", None) for mode in ("ap-ptp", "ap-ptmp")
      for count in (0, 1, 2)),
    *(screen(base(mode, 1), "v8") for mode in ("sta-ptp", "sta-ptmp")),
    *(screen(base("ap-ptmp", count), web) for count in (40, 41) for web in ("v8", "v6")),
    *(screen(base(interfaces=ifaces), web) for web in ("v8", "v6") for ifaces in (
        [ATH0_OFF], [{"ifname": "ath0", "enabled": 0}],
        [{"ifname": "ath0", "enabled": True}, ATH0_OFF])),
    *(screen(base(gps=SKY), "v8", board=board) for board in (None, {}, GPS, {"feature.gps": "0"})),
    *(screen(base(ntpclient=client), "v8", ntp) for client in ({"last_sync": "10:00"}, {}, None)
      for ntp in (None, True, False)),
    *(screen(measured(far + more, width, frame)) for width, far in LIMITS for more in (0, 1)
      for frame in FRAMES),
    *(screen(measured(distance)) for distance in (100000, 0, 1, 299, 300, 301)),
    *(screen(apart(1000, 1000 * factor), cfg=HERE) for factor in (
        .3, .82, .84, 1, 1.16, 1.18, 1.19, 1.2, 1.21, 5)),
    *(screen(apart(19000, between), cfg=HERE) for between in (19000, 19300, 45000)),
    screen(apart(19000, 45000, {"flex_mode": 2}), cfg=HERE), screen(apart(200, 250), cfg=HERE),
    screen(apart(200, 590), cfg=HERE), screen(apart(200, 610), cfg=HERE),
    screen({**apart(1000, 1000), "gps": SKY}), screen(apart(1000, 1000)),
    screen(apart(1000, 1000), cfg={**HERE, "system.latitude": "0"}),
    screen({**apart(1000, 1000), "gps": {**SKY, "lon": 0}}, cfg=HERE),
    *(("distance_limit_reached", [float(far + more), measured(1, width)]) for width, far in LIMITS
      for more in (0, 1)),
    *(("fmt_bytes_if", [n]) for n in (999, 1000, 10000, 100000, 999499, 999500, 10 ** 9)),
    *(("service_uptime", [{"time": time, "link": link}]) for time, link in (
        (300000, 299999), (300000, 300000), (0, 0), (-3, 1))),
    *(screen(base("ap-ptp", [end(remote={"service": {"time": time, "link": 7}})]))
      for time in (299999, 300000, 300001)),
    *(screen(base(host={"uptime": uptime})) for uptime in (-1, 86399, 86400)),
    ("short_status", [base(interfaces=[ATH0_OFF])]),
    screen(base(wireless={"signal": 0}), "v6"), screen(base(stations=[end(signal=0), end(2)])),
    *(screen(base(unms={"status": 2, **time})) for time in (
        {"timestamp": 0}, {"timestamp": "-"}, {})),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, draw in CALLS.items():
    for _ in range(CASES * (3 if function == "format_status" else 1)):
        whole = function in ("format_status", "short_status")
        share = pick(0, 0, .02, .05, .15) if whole else pick(0, 0, .1, .2)
        print(json.dumps({"fn": function, "args": draw()}, ensure_ascii=False))
