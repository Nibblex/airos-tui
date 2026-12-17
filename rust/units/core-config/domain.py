"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
core-config's exports (AD-36): what the program passes them, with odd values and non-ASCII texts.
Every configuration is a plain dict of made-up texts, never a Config: the recorder hands one to the
original as a dict with the keys `$object` and `attrs`, and records wrong answers.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again; it keeps the `--messages` of the first time:

    sh rust/unit.sh core-config record

No int goes beyond 64 bits, where the port differs, as docs/design.md says and tests/config.rs
holds."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

SPACES = [" ", "  ", "\t", "\n", "\r", "\x0b", "\x1c", "\x1f", "\x85", "\xa0", "\u2003", "\u3000",
          "\u200b"]
ODD_DIGITS = ["٣", "۷", "७", "４", "𝟖", "²", "½", "Ⅳ", "四"]
SWITCHES = ["enabled", "disabled", "enabled", "disabled", "ENABLED", "Enabled", "enabled ", "true",
            "false", "True", "1", "0", "01", "1.0", "1e0", "10e-1", "1_0", "0x1", "+1", "-1", "on",
            "", " ", " 1 ", "１", "nan", "inf"]
TEXTS = ["", "auto", "Infinity", "-Infinity", "+Infinity", "infinity", "ñandú", "straße", "İ", "😀",
         "a b", "a=b", "#x", "-", "+", ".", "'\"\\"]
NAMES = ["netconf", "radio", "wireless", "route", "dhcpd", "a.b", "x+", "ñ", "", "bridge.1.port"]
TAILS = ["status", "ip", "devname", "up", "ñ", "1.status", "port.2.devname"]
# With the web's default when they are missing: off for some, on for the rest.
STATUS = ["aaa.1.radius.macacl.status", "aaa.status", "bridge.3.stp.status", "httpd.https.status",
          "dhcp6d.1.stateful.status", "iptables.sys.dmz.2.except.status", "netconf.1.status",
          "netconf.2.alias.3.status", "netconf.1.alias.x.status", "radio.1.status", "ppp.1.status",
          "ppp.1.ipv6.status", "ppp.2.ipv6.status", "netconf.٣.hwaddr.status", "syslog.status",
          "wireless.12.mac_acl.status", "radio.1.2.status", "netconf.1.2.hwaddr.status"]


def pick(*options):
    return rnd.choice(options)


def some(make, most):
    """Up to `most` of what `make` gives."""
    return [make() for _ in range(rnd.randrange(most + 1))]


def digits():
    return str(pick(0, 1, 2, 5, 80, 443, 8080, 65535, 65536, 86399, 86400, 100000, 2 ** 31, 2 ** 53,
                    rnd.randrange(70000), rnd.randrange(10 ** 12)))


def whole():
    return pick("", "", "", "-", "+") + pick("", "", "0", "00") + digits()


def number():
    """A number in text, what surrounds one, and what almost is one."""
    core = pick(whole(), whole(), whole(), digits(), "." + digits(),
                whole() + "." + pick("", "0", "5", "25", digits()),
                whole() + pick("e", "E") + pick("", "+", "-") + pick(
                    "", "0", "2", "15", "300", "400"),
                pick("0x", "0X", "-0x", "+0x") + pick("", "0", "1f", "FF", "1bb", "g", "ffffffff"),
                pick(*ODD_DIGITS) * pick(1, 2), whole() + pick(*ODD_DIGITS),
                pick("1_0", "1__0", "_1", "1_"), pick(*TEXTS))
    return pick("", "", "", *SPACES) + core + pick("", "", "", "", "px", " x", "\0", *SPACES)


def answer():
    """What a device's JSON holds where a number is expected."""
    return pick(number(), number(), digits(), rnd.randrange(-5, 200000), rnd.randrange(2 ** 53),
                round(rnd.uniform(-1000, 100000), rnd.randrange(4)), float(rnd.randrange(1000)),
                pick(None, True, False), {"$num": pick("NaN", "Infinity", "-Infinity", "-0")},
                pick([], {}, [number()], {"a": rnd.randrange(9), "ñ": None}))


def any_number():
    """Any value, with the floats that Python writes with an exponent too."""
    return pick(answer(), answer(), rnd.uniform(0, 1) / 10 ** rnd.randrange(9),
                float(rnd.randrange(1, 99)) * 10.0 ** rnd.randrange(12, 25))


def index():
    return pick("1", "2", "3", "10", "12", "0", "01", "1x", "x", "", "-1", "1 ", pick(*ODD_DIGITS))


def key():
    return pick(f"{pick(*NAMES)}.{index()}.{pick(*TAILS)}", f"{pick(*NAMES)}.{pick(*TAILS)}",
                pick(*NAMES), pick(*NAMES) + "x", pick(*STATUS))


def config_and_key():
    """A configuration and, most times, one of its keys."""
    cfg = {key(): pick("enabled", pick(*SWITCHES), pick(*SWITCHES), number())
           for _ in range(rnd.randrange(8))}
    return [cfg, rnd.choice(list(cfg)) if cfg and rnd.random() < 0.7 else key()]


def config_and_prefix():
    """A configuration and, most times, the start of some of its keys."""
    prefix = pick(*NAMES)
    keys = some(key, 5) + some(
        lambda: f"{prefix}{pick('.', '.', '.', 'x', '')}{index()}.{pick(*TAILS)}", 6)
    rnd.shuffle(keys)
    return [{k: pick("x", "", "ñ") for k in keys}, prefix]


def board():
    return pick({"feature.g3": answer()}, {"board.name": "x", "feature.g3": pick("1", "0", 1, 0)},
                {"board.name": "x"})


def ports():
    side = [pick(number(), str(rnd.randrange(66000)), str(rnd.randrange(1, 65536))) for _ in "ab"]
    low, high = sorted(rnd.randrange(1, 65536) for _ in "ab")
    return pick(side[0], ":".join(side), f"{low}:{high}", f"{high}:{low}", f"{low}:{low}",
                f" {low}:{high}\n", f"{low} : {high}", side[0] + ":", ":", "",
                rnd.randrange(66000), None, 80.0)


def ipv6():
    good = [f"{rnd.randrange(65536):{pick('x', 'X', '04x')}}" for _ in range(8)]
    cut, end = sorted(rnd.randrange(9) for _ in "ab")
    odd = [pick("", "0", "1", "fe80", "ABCD", "00ab", "12345", "g", "٣", "1.2.3.4", "01.2.3.4")
           for _ in range(rnd.randrange(1, 10))]
    cuts = ":".join(good[:cut]) + "::" + ":".join(good[end:])
    return pick(":".join(good), cuts, cuts, ":".join(good[:6]) + pick(":1.2.3.4", ":1.2.3.400"),
                cuts + pick("%eth0", "/64", " ", ":"), ":".join(odd), "::ffff:192.0.2.20", "::", "")


def file():
    """A file's text: mostly keys of a radio, or of none, in lines of every end."""
    names = pick(["radio", "netconf", "wireless"], ["bridge", " radio", "ñ"])
    lines = some(lambda: pick(f"{pick(*names)}.{index()}.status=enabled",
                              f"{pick(*names)}.status=", "# a comment", "=", ""), 24)
    return "".join(line + pick("\n", "\n", "\n", "\r\n", "\r", "\x0b", "\x1d", "\x85", "\u2028")
                   for line in lines)


def real():
    return pick(0.0, 0.5, 1.5, 2.5, -0.5, 0.005, 1.005, 1e-7, 999.5, 1e6, 1e15, 4503599627370497.5,
                rnd.uniform(-1000, 1000), rnd.uniform(0, 1e7), round(rnd.uniform(0, 100), 2),
                rnd.randrange(2000) / 8)


def frequencies():
    return pick(None, "", ",".join(some(number, 5)),
                pick(",", ", ").join(some(lambda: str(rnd.randrange(4900, 6100)), 8)))


CALLS = {
    "web_ipv6_ok": lambda: [ipv6()],
    "looks_like_cfg": lambda: [file()],
    "_int": lambda: [answer()],
    "_fmt_countdown": lambda: [answer()],
    "_on": config_and_key,
    "_indices": config_and_prefix,
    "_next_index": config_and_prefix,
    "_has": config_and_prefix,
    "_v8_on": config_and_key,
    "_cfg_def": lambda: [*config_and_key(), pick(*TEXTS)],
    "gen3": lambda: [board()],
    "_freqs": lambda: [frequencies()],
    "_model_bool": lambda: [*config_and_key(), pick(True, False)],
    "is_digits": lambda: [pick(digits(), answer())],
    "js_round": lambda: [real()],
    "js_to_fixed": lambda: [real(), pick(0, 1, 2, 3, 6)],
    "js_parse_int": lambda: [any_number()],
    "js_number": lambda: [number()],
    "js_int_like": lambda: [pick(number(), digits())],
    "port_kind": lambda: [ports()],
    "js_parse_float": lambda: [any_number()],
    "js_str": lambda: [any_number()],
}

for name, arguments in CALLS.items():
    for _ in range(CASES):
        print(json.dumps({"fn": name, "args": arguments()}, ensure_ascii=False))
