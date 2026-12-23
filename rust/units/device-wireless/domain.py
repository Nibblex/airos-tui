"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-wireless's exports (AD-36): configurations of both webs, access point and station, with a
shared key, RADIUS or WEP, right in most of what they have and wrong in some; boards of one band and
of two, with their antennas and countries; and the states that `wireless_state` makes of them, some
with fields changed, or without one. A configuration is a plain dict of texts, never a Config, and
every name, key and address is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-wireless record

What it leaves out: the network modes `router` and `soho` and the number 600, which only the units
below write and gate's `literals` would count; and a number beyond 64 bits, where the port differs,
as docs/design.md says."""
import json
import os
import random
import sys

sys.path.insert(0, ".")
from airos_tui.core.config import Config  # noqa: E402
from airos_tui.device.wireless import wireless_state  # noqa: E402

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

PROFILE = "wpasupplicant.profile.1.network"
IEEE_V6 = ("11naht20", "11naht40", "11naht40plus", "11naht40minus", "11nght20", "11nght40",
           "11nght40plus", "11nght40minus", "a", "b", "g", "1", "2", "3", "gt", "pureg", "turbo",
           "11NAHT20", "11naht", "11nght", "11naht40x", "ñandúes", "")
# Those of every page but link.cgi's, and some that link.cgi has.
V6_FIELDS = ("rts", "distance", "ack_auto", "aggr_on", "aggr_frames", "aggr_bytes", "mcast_data",
             "mcast_enh", "isolation", "rx_sens", "polling", "sta_priority", "acl_rules", "ssid",
             "rate", "ñ", "", "link")


def pick(*options):
    return rnd.choice(options)


def some(options, share):
    """A dict of some of `options`, each a key and what draws its value."""
    return {key: draw() for key, draw in options.items() if rnd.random() < share}


def of(*options):
    """What draws one of `options`."""
    return lambda: rnd.choice(options)


def num(*usual):
    """What draws a number's text: mostly a usual one."""
    return of(*map(str, usual), *map(str, usual), *map(str, usual), "", "x", "0", "-1", " 7 ", "٤")


def switch():
    return pick("enabled", "enabled", "enabled", "disabled", "disabled", "", "ENABLED", "1", "true")


def on():
    return pick(*["enabled"] * 7, "disabled", "")


def mac():
    return pick("02:00:00:00:00:01", "02:00:00:00:00:0A", "02:00:00:00:00:0a", "02:00:00:00:00:0b",
                "02:00:00:00:00:01\n", "02-00-00-00-00-01", "x", "")


def text():
    return pick("made-up-name", "made-up-name", "short", "", "ñandú", "a" * 32, "a" * 33, "k" * 63,
                "k" * 64, "a&amp;b", "&amp;lt;&#x27;&#x2F;&gt;&quot;", "x y", "tab\there")


def address():
    return pick("192.0.2.9", "192.0.2.9", "192.0.2.300", "192.0.2.09", "x", "", " 192.0.2.9")


def port():
    return pick("1812", "1813", "1", "65535", "65536", "0", "x", "", " 99 ", "٩٩")


def metres():
    return pick("0", "150", "1500", "15000", "15001", "22500", "22501", "37500", "37501", "-150",
                "27900", "28050", "61350", "200000", "", "x")


def both(prefix):
    """The keys of a profile of the station, the main one or the backup SSID's."""
    return {f"{prefix}.key_mgmt.1.name": of("NONE", "WPA-PSK", "WPA-PSK", "WPA-EAP", "WPA-EAP",
                                            "", "x"),
            f"{prefix}.psk": text, f"{prefix}.bssid": mac, f"{prefix}.identity": text,
            f"{prefix}.password": text, f"{prefix}.anonymous_identity": text}


SHARED = {
    "radio.1.mode": of("master", "master", "Master", "managed", "managed", ""),
    "wireless.1.wds.status": switch, "wireless.1.ssid": text, "wireless.1.hide_ssid": switch,
    "radio.countrycode": num(840, 724, 764, 756, 40, 124, 5), "radio.1.chanbw": num(5, 10, 20, 30,
                                                                                   40, 80),
    "radio.1.antenna.gain": num(13, 16, 22, 34, 41), "radio.1.antenna.id": num(1, 2, 100, 102, 9),
    "radio.1.cable.loss": num(1, 2, 50), "radio.1.txpower": num(10, 26, 30),
    "radio.1.freq": num(5180, 2437, 5500), "radio.1.reg_obey": switch, "radio.1.ack.auto":
    of("enabled", "disabled", "disabled", "disabled", ""), "radio.1.ackdistance": metres,
    "aaa.status": on, "aaa.1.status": on, "aaa.1.wpa.mode": of("1", "2", "2", "2", "0", "", "x"),
    "aaa.1.wpa.key.1.mgmt": of("WPA-PSK", "WPA-EAP", "WPA-EAP", "x", ""), "aaa.1.wpa.psk": text,
    "wpasupplicant.status": on, "wpasupplicant.device.1.status": on,
    "aaa.1.radius.auth.1.ip": address, "aaa.1.radius.auth.1.port": port,
    "aaa.1.radius.auth.1.secret": text, "aaa.1.radius.acct.1.status": switch,
    "aaa.1.radius.acct.1.ip": address, "aaa.1.radius.acct.1.port": port,
    "aaa.1.radius.acct.1.secret": text, "wireless.1.mac_acl.status": switch,
    "wireless.1.mac_acl.policy": of("allow", "deny", "", "x"), "wireless.1.l2_isolation": switch,
    "radio.1.pollingpri": num(0, 1, 2, 3), "wireless.1.mcast.enhance": num(0, 1, 2),
    **both(f"{PROFILE}.1")}
V8 = {
    **SHARED, "radio.1.ptpmode": switch,
    "radio.1.ieee_mode": of("auto", "11acvht80", "11acvht40", "11acvht20", "11nght20", "11nght40",
                            "", "a", "ñúñ"),
    "radio.1.scanbw.status": switch, "radio.1.center.1.freq": num(5210, 2437),
    "radio.1.scan_list.status": switch,
    "radio.1.scan_list.channels": of("5180,5200", "", "x, 5180", "5180"),
    "radio.1.polling_ff_flex": num(1), "radio.1.polling_ff_dl_ratio": num(50, 67, 75),
    "radio.1.polling_ff_dur": num(1, 5000, 8000, 10000), "radio.1.polling_11ax_compat": switch,
    "radio.1.polling_daprot": num(1), "radio.1.rx_sensitivity": num(-90, -96, -97),
    "radio.1.cmsbias": num(1, 3), "wireless.1.ampdu.frames": num(8, 32), "radio.1.atpc.status":
    switch, "radio.1.atpc.sta.status": switch, "radio.1.atpc.threshold": num(26, 36, 40),
    "wireless.1.amsdu": num(1, 3), "wireless.1.rate.mcs": num(0, 2, 9), "radio.1.rc_mode": num(1),
    "radio.1.polling_ff_sta_rx_rssi_th": num(1), "radio.1.radarmode": num(1),
    f"{PROFILE}.2.status": on, f"{PROFILE}.2.ssid": text, **both(f"{PROFILE}.2")}
V6 = {
    **SHARED, "radio.1.ieee_mode": lambda: pick(*IEEE_V6), "wireless.1.autowds": switch,
    "wireless.1.wds.1.peer": mac, "wireless.1.wds.6.peer": mac, "wireless.1.ap": mac,
    "netmode": of("bridge", "bridge", "Bridge", "x"), "wireless.1.macclone": on,
    "radio.countrylicense": num(0, 124, 5), "system.eirp.status": switch, "radio.1.obey": switch,
    "wireless.hideindoor.status": on, "radio.1.dfs.status": of("dummy", "enabled", "disabled", ""),
    "radio.1.acktimeout": num(23, 25, 60, 400), "wireless.1.scan_list.status": switch,
    "wireless.1.scan_list.channels": of("5180,5200", "", "x, 5180", "5180"),
    "radio.1.rate.mcs": num(7, 15), "radio.1.rate.auto": switch, "radio.1.mcastrate": num(1, 8),
    "wireless.1.authmode": num(1, 2), "wireless.1.security.type":
    of("none", "none", "none", "none", "none", "wep64", "wep128", "", "x"),
    "aaa.1.wpa.1.pairwise": of("TKIP", "CCMP", "TKIP CCMP", ""), f"{PROFILE}.1.proto.1.name":
    of("RSN", "RSN", "WPA", "0", "", "2"), f"{PROFILE}.1.pairwise.1.name":
    of("TKIP", "CCMP", "TKIP CCMP", ""), f"{PROFILE}.1.eap.1.name": of("TTLS", "PEAP", ""),
    f"{PROFILE}.1.phase2": of("auth=MSCHAPV2", "", "x"), "wireless.1.sens": num(5, 20),
    "aaa.1.radius.macacl.status": switch, "aaa.1.radius.macacl.format": of("x", "", "XX:XX"),
    "aaa.1.radius.macacl.password.status": switch, "radio.1.polling": on,
    "radio.1.pollingnoack": num(1), "radio.1.airsync.status": switch, "radio.1.polling_fh": num(1),
    "radio.1.rts": of("off", "2346", "", "x"), "radio.1.ampdu.status": switch,
    "radio.1.ampdu.frames": num(16, 32), "radio.1.ampdu.bytes": num(20000, 50000),
    "netconf.2.allmulti": switch}


def config(flavor):
    """A configuration that a web may read, each key most times, and the rules of a MAC ACL."""
    out = some(V6 if flavor == "v6" else V8, pick(.3, .65, .9))
    for n in rnd.sample((1, 2, 3, 7, 12), pick(0, 0, 1, 2, 3)):
        rule = f"wireless.1.mac_acl.{n}"
        out.update(some({f"{rule}.mac": mac, f"{rule}.status": switch, f"{rule}.comment": text},
                        .8))
    items = list(out.items())
    if rnd.random() < .3:
        rnd.shuffle(items)
    return dict(items)


def antennas():
    """The antennas of a board: with gaps, with some fields only, or none."""
    out = {}
    for n in rnd.sample((1, 2, 3, 10), pick(0, 1, 1, 2, 3)):
        start = f"radio.1.antenna.{n}"
        out[f"{start}.id"] = pick(str(n), str(n), str(n), "x")
        out.update(some({f"{start}.name": of("Panel", "Dish ñ", ""),
                         f"{start}.gain": of("16", "22", "34", "13", "x"),
                         f"{start}.builtin": of("1", "0", "0"),
                         f"{start}.band": of("1", "2", "3", "0")}, .9))
    return out


def board():
    width = of('"10,20,40,80"', "10,20,30,40", "5,x,20", "50, 60 ,80", "")
    return {**some({
        "radio.1.ieee_modes": of("1", "4", "5", "2", "8", "10", "15", "15", "x", ""),
        "radio.1.def_antenna": num(1, 2), "radio.1.antennas": num(1, 2),
        "board.sysid": of("0xe2c5", "0xE2C7", "0xe1f5", ""),
        "radio.1.ccode": num(840, 724, 764), "radio.1.chanbw": width}, .85),
        **some({
            "radio.1.ieee_mode_a": of("1", "0", ""), "radio.1.chanbw_g": of("20,40", "10,20", ""),
            "radio.1.ccode_locked": of("1", "0"), "radio.1.ccode_fixed": of("1", "1", "0"),
            "radio.1.caps": of("0", "1024", "8192", "9216", "x"),
            "radio.1.distance_limit_km": num(1, 10, 51), "radio.1.txpower.max": num(20, 28)}, .45),
        **some({
            "radio.1.ptp_only": of("1", "0", ""), "radio.1.ptmp_only": of("1", "0"),
            "radio.1.ptp_sta": of("1", ""), "radio.1.ptmp_sta": of("1", "0"),
            "feature.g3": of("0", "1", "")}, .25),
        **antennas()}


def flavor():
    return pick("v8", "v8", "v6", "v6", None)


def reading():
    web = flavor()
    return [config(web), web, board()]


def state(web, own):
    """The state of a configuration, most times as it is: some with fields that a menu may have
    changed, and some without a field, whose KeyError both give."""
    cfg = Config()
    for key, value in config(web).items():
        cfg.set(key, value)
    out = wireless_state(cfg, web, own)
    if rnd.random() < .35:
        changed = some({"chanbw": of(-1, 0, 5, 8, 10, 20, 25, 30, 40, 50, 60, 80), "ptp":
                        of(True, False), "distance": of(0, 150, 22500, 22650, 30000, 90000),
                        "antenna": of(-1, 0, 1), "gain": of(0, 13, 40, 41, -1), "ack_auto":
                        of(True, False), "loss": of(0, 13, 14, -1), "ap": of(True, False)}, .5)
        out.update({key: value for key, value in changed.items() if key in out})
    if rnd.random() < .12:
        del out[rnd.choice(list(out))]
    return out


def page(web=None):
    own = board()
    return [state(web or flavor(), own), own]


def widths():
    usual = pick(None, {"$set": [20, 40]}, {"$set": [10, 20, 40, 80]}, {"$set": [80]}, {"$set": []})
    # (what else Python looks for a width in, or refuses)
    odd = pick({"$tuple": [20, 40]}, [20.0, 40.5, "80", 10], {"$dict": [[20, "x"], [40.0, "x"]]},
               {"20": "x"}, "20", 20, 2.5, True)
    return [*page("v8"), pick(usual, usual, usual, odd)]


CALLS = {
    "wireless_supported": lambda: [flavor(), board()],
    "v8_bands": lambda: [board()],
    "v8_modes": lambda: [board()],
    "v8_antenna_choices": lambda: [board(), pick("11acvht", "11nght", "11NGHT", "")],
    "v8_ieee_mode": lambda: page("v8"),
    "v6_band_a": lambda: [config("v6"), board()],
    "_v6_country": lambda: [config("v6"), board()],
    "v6_ack_timings": lambda: [pick(*IEEE_V6), pick(-1, 0, 1, 5, 6, 8, 10, 11, 20, 40),
                               pick(True, False)],
    "v6_max_distance": lambda: page("v6"),
    "wireless_state": reading,
    "_v6_page": lambda: [pick(*V6_FIELDS, *V6_FIELDS, f"{pick(*V6_FIELDS)}{rnd.randrange(10**6)}")],
    "ssid_problem": lambda: [text(), flavor()],
    "width_number": lambda: [pick(0, 5, 10, 20, -1, 80, rnd.randrange(200))],
    "_v_wpa_psk": lambda: [pick(text(), "k" * rnd.randrange(5, 10), "k" * rnd.randrange(60, 66))],
    "wireless_errors": page,
    "v8_widths": widths,
    "v8_station_widths": widths,
    "v8_tdd_ratios": lambda: [pick(0, 1, 5000, 8000, 10000, rnd.randrange(20000)),
                              pick(10, 10, 20, 40, 0, rnd.randrange(100))],
}

# At every seed: a Gen3 board, then the same without that (E03-REQ-15.6).
print(json.dumps({"fn": "wireless_supported", "args": ["v8", {"feature.g3": "1"}]}))
print(json.dumps({"fn": "wireless_supported", "args": ["v8", {}]}))
for function, arguments in CALLS.items():
    for _ in range(CASES * (4 if function in ("wireless_state", "wireless_errors") else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
