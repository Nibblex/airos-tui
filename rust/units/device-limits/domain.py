"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-limits' exports (AD-36): board.info dicts and configurations with odd values and non-ASCII
texts, the antennas' keys as the board writes them and as it does not, and texts of `key=value`
lines. Every configuration is a plain dict of made-up texts, never a Config. `check_config` and
`new_problems` get no limits (None): `DeviceLimits` stays in Python, and tests/limits.rs gives them
some against the Python.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again; it keeps the `--messages` of the first time:

    sh rust/unit.sh device-limits record

No number goes beyond 64 bits, where the port differs, as docs/design.md says."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))


def pick(*options):
    return rnd.choice(options)


def number():
    """A number as a configuration or a board writes it, or not quite."""
    return pick(str(rnd.randrange(-12, 41)), str(rnd.randrange(0, 30)), "0", "-1", "", "x", " 20",
                "1_0", "٢٠", "+5", "13 ", "3.5", "0x10")


def board():
    """board.info: some antennas (radio.1.antenna.N.*) and the radio's other keys."""
    out = {}
    for _ in range(rnd.randrange(4)):
        n = pick("1", "2", "3", "10", "03", "٣", "1\n", "x", "")
        last = pick("id", "id", "id", "idx", "id\n")
        out[f"radio.1.antenna.{n}.{last}"] = pick(n.strip(), "1", "2", "3", "-1", "x", "", "٣")
        for field, value in (("name", pick("Built-in", "Externa ñ", "", "13 dBi")),
                             ("gain", pick("13", "16", "0", "", "x", "-3", "3")),
                             ("builtin", pick("1", "0", "", "01")),
                             ("band", pick("1", "2", "", "5"))):
            if rnd.random() < .85:
                out[f"radio.1.antenna.{n.strip()}.{field}"] = value
    if rnd.random() < .6:
        out["radio.1.def_antenna"] = pick("1", "2", "3", "0", "", "-1", "x")
    for key in ("radio.1.txpower.max", "radio.1.txpower.min", "radio.1.chanbw", "board.name"):
        if rnd.random() < .3:
            out[key] = pick("26", "-2", "5,10,20,40", "Nano ñ", "")
    items = list(out.items())
    rnd.shuffle(items)
    return dict(items)


def antenna_config():
    cfg = {}
    for key in ("radio.1.antenna.gain", "radio.1.antenna.id"):
        if rnd.random() < .75:
            cfg[key] = pick("13", "16", "3", "0", "-1", "", "x", "2", "1", "٣")
    return cfg


SERVICES = ("httpd", "httpd.https", "sshd", "telnetd")
# Each service's port, by the number that `int()` reads of it. No two services share a number: the
# problem of a shared port is keyed by a name of core-validation's SERVICE_PORTS, and gate's
# `literals` reads the dependencies' literals too, which limits.py does not spell. For the same
# reason no configuration holds the network page's keys (net_problems keys its problems with
# device-network's names). tests/limits.rs compares both with the Python's.
PORTS = {80: ("80", " 80", "٨٠"), 443: ("443",), 22: ("22", "+22"), 23: ("23",), 8080: ("8080",),
         8443: ("8443",), 50841: ("50841",), 53762: ("53762",), 61780: ("61780",), 0: ("0",)}


def number_of(text):
    try:
        return int(text)
    except ValueError:
        return None


def config():
    """The keys that check_config reads with no limits: the power, the services' ports and their
    switches, and sometimes the antenna's."""
    cfg = {}
    if rnd.random() < .8:
        cfg["radio.1.txpower"] = pick(number(), str(rnd.randrange(-12, 42)), "40", "41", "-10",
                                      "-11", "")
    for service, port in zip(SERVICES, rnd.sample(sorted(PORTS), len(SERVICES))):
        if rnd.random() < .7:
            cfg[f"{service}.port"] = pick(*PORTS[port], *PORTS[port], "x", "")
        if rnd.random() < .5:
            cfg[f"{service}.status"] = pick("enabled", "disabled", "Disabled", "", "x")
    if rnd.random() < .3:
        cfg.update(antenna_config())
    items = list(cfg.items())
    rnd.shuffle(items)
    return dict(items)


def changed(base):
    """The configuration with one or two of its values changed, as an edit does: a port to a number
    that no other service has."""
    cand = dict(base)
    keys = sorted(config()) or ["radio.1.txpower"]
    # (no more than there are: one of one, where two were drawn)
    for key in rnd.sample(keys, min(rnd.randrange(1, 3), len(keys))):
        if key.endswith(".port"):
            taken = {number_of(v) for k, v in cand.items() if k.endswith(".port") and k != key}
            cand[key] = pick(*PORTS[pick(*(n for n in sorted(PORTS) if n not in taken))], "x")
        else:
            cand[key] = pick("41", "x", "", "enabled", "disabled", "-11", "20")
    return cand


def kv_text():
    lines = []
    for _ in range(rnd.randrange(6)):
        lines.append(pick("a=b", " k = v ", "=v", "k=", "a=b=c", "\u3000ñ\u3000=ü", "\x1ck=v\x1c",
                          "sin igual", "", "  ", "x\t=\ty", "radio.1.ccode=724",
                          f"board.{rnd.randrange(9)}=made-up"))
    return pick("\n", "\r\n", "\r", "\n\n").join(lines)


def values():
    start = pick(5180, 5745, 2412, 0, -5)
    return [start + rnd.randrange(0, 40) * pick(1, 5, 20) for _ in range(rnd.randrange(16))]


CALLS = {
    "parse_kv": lambda: [kv_text()],
    "_sample": lambda: [values()] + pick([], [pick(6, 12, 1, 0, 2, -1, -2, 5, 15)]),
    "board_antennas": lambda: [board()],
    "v6_active_antenna": lambda: [antenna_config(), board()],
    "check_config": lambda: [config(), None],
    "new_problems": lambda: (lambda base: [base, pick(changed(base), config()), None])(config()),
}

for function, arguments in CALLS.items():
    for _ in range(CASES * (2 if function in ("check_config", "new_problems") else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
