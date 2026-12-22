"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-firmware's exports (AD-36): made-up versions as both webs write them and as they do not, on
both sides of the 30 and 60 MHz support; the error codes of a rejected firmware; boards, answers of
the update server and configurations. A configuration is a plain dict of texts, never a Config.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). The unit
is recorded apart (AD-8): with no network, and the Data folder in a scratch folder. After a change
here, record again:

    XDG_DATA_HOME=$(mktemp -d) rust-anything record rust/units/device-firmware --messages --sandbox

No number goes beyond 64 bits, where the port differs, as docs/design.md says."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))


def pick(*options):
    return rnd.choice(options)


def digits(n):
    return "".join(rnd.choice("0123456789") for _ in range(n))


def series():
    return pick("WA", "XC", "XW", "XM", "2WA", "GP", "ñA", "", "W-A")


def short():
    """A version as people write it, some of them at the ends of the ranges of fw_compatible."""
    major, minor = pick(("7", "0"), ("7", "1"), ("7", "2"), ("8", "0"), ("8", "0"), ("8", "7"),
                        ("6", "3"), ("7", "3"), ("10", "0"), ("٧", "1"))
    patch = pick(".0", ".0", ".5", ".6", ".7", ".14", ".12345", "")
    stage = pick("", "", "devel", "test", "alpha", "beta", "beta", "rc", "BETA", "cs", "ñ")
    number = pick("", "0", "1", "3", "4", "5", "6", "20")
    dot, dash = pick(".", ".", ".", "-", ""), pick(".", "-", "-", "|", "")
    return f"v{major}{dot}{minor}{patch}{dash}{stage}{number}"


def full():
    """A version as the login hands it over: series.chip.version.build.date.time."""
    tail = f".{digits(pick(4, 5))}.{digits(pick(6, 6, 6, 5))}.{digits(pick(4, 4, 4, 3))}"
    chip = pick(".ar934x", ".ti", ".qca955x", ".ñ", "")
    return f"{series()}{chip}.{short()}{pick(tail, tail, tail, '', '.' + digits(5))}"


def version():
    return pick(full, full, full, lambda: f"{series()}.{short()}", short, odd)()


def odd():
    return pick("", ".", "..", "v", "WA", "WA.", "a.b.c.d.e", "WA.v8.0.0\n", "x.V8.1.a.b.c", "ñ.v1",
                "WA.chip.V8.7.1.1.2.3\n", "WA\n.v8.0", "v8.7.1.2.3.4", " WA.v8.0.0", "a.b.vv.c.d",
                "x" * rnd.randrange(1, 9) + "." + "v" * rnd.randrange(3))


def number():
    return pick(str(rnd.randrange(1 << 24)), str(rnd.randrange(1 << 24)), str(8 << 16 | 7 << 8 | 5),
                "0", "-1", "", "x", " 524800 ", "٥٢٤٨٠٠", str(-rnd.randrange(1 << 20)))


def mac():
    """A made-up MAC address, of those that no maker has (the second bit of its first byte)."""
    return ":".join(["02"] + [f"{rnd.randrange(256):02X}" for _ in range(5)])


def board():
    out = {}
    if rnd.random() < .85:
        out["board.required_fw_version"] = number()
    if rnd.random() < .85:
        sysid = rnd.randrange(1 << 16)
        out["board.sysid"] = pick(f"0x{sysid:04x}", f"0x{sysid:x}", "")
    if rnd.random() < .85:
        out["board.hwaddr"] = pick(mac(), mac(), mac(), mac().lower(), "", "ñ" * rnd.randrange(80))
    items = list(out.items())
    rnd.shuffle(items)
    return dict(items)


def config():
    cfg = {}
    if rnd.random() < .8:
        cfg["update.check.status"] = pick("enabled", "disabled", "disabled", "Enabled", "", "1")
    if rnd.random() < .8:
        cfg["gui.language"] = pick("es_ES", "pt_PT", "en_US", "ñ", "", f"x{digits(2)}")
    if rnd.random() < .5:
        cfg["users.1.name"] = pick("made-up", "ñandú")
    return cfg


REJECTED = (45, 68, 98, 99, 100, 101, 102, 103, 104, 106, 107, 108, 110, 112, 113, 114)


def error():
    code = pick(*REJECTED)
    return pick(code, code, code, str(code), f" {code} ", float(code), code + .5, None, True, "",
                "x", rnd.randrange(-3, 130), "ñ'", [code], {"error": code})


def info():
    out = {}
    if rnd.random() < .9:
        out["update"] = pick("true", "false", " TRUE\n", "Yes", "no", "1", "0", True, False, 1, 0,
                             1.0, None, "", "tru", "\x1fyes", "ʏes", [], {})
    if rnd.random() < .5:
        out["version"] = version()
    return out


def sides():
    """A version of each side of the 30 and 60 MHz support, or two of the same one."""
    old = ("v7.0.0", "v7.1.5", "v7.1.6-beta3", "v7.1.6-devel0", "v7.2.0-beta4", "v7.2.0.alpha9",
           "v8.0.0-beta5", "v8.0.0-devel1", "v8.0.0-test0")
    new = ("v7.1.6", "v7.1.7", "v7.2.0-beta5", "v7.2.0", "v7.2.0-rc1", "v8.0.0-beta6", "v8.0.0-cs",
           "v8.0.0", "v8.0.1", "v8.7.14", "v6.3.6", "v10.0")
    return [f"{pick('WA', 'XC', '2WA')}.{pick(*pick(old, new))}" for _ in range(2)]


def uploaded():
    new, now = pick(sides(), sides(), [f"{series()}.{short()}" for _ in range(2)])
    return [pick(new, new, version()), rnd.random() < .2, pick(now, now, new, version()),
            pick(30, 60, 30, 60, None, 20, 40, rnd.randrange(100))]


CALLS = {
    "fw_prefix": lambda: [version()],
    "fw_build": lambda: [version()],
    "fw_version": lambda: [version(), pick(short(), "")],
    "update_check_on": lambda: [config()],
    "fw_required": lambda: [board()],
    "fw_compatible": lambda: pick(sides(), sides(), [f"{series()}.{short()}", version()]),
    "fw_uploaded_text": uploaded,
    "fw_error": lambda: [error(), series(), board()],
    "fmt_version": lambda: [version()],
    "web_fw_version": lambda: [pick(*[version()] * 9, pick(None, 0, 87, 8.7, True, []))],
    "update_query": lambda: [board(), version(), config()],
    "has_update": lambda: [info()],
}

for code in (*REJECTED, None, 1):
    print(json.dumps({"fn": "fw_error", "args": [code, "WA", board()]}, ensure_ascii=False))
for function, arguments in CALLS.items():
    for _ in range(CASES):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
