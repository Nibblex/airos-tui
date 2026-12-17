"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-network's exports (AD-36): configurations of each network mode and IP mode, with odd values
and non-ASCII texts, some of them right but for one thing, so that each problem is reached; and the
interfaces, settings, addresses and netmasks that the program passes. Every configuration is a
plain dict of made-up texts, never a Config: the recorder hands one to the original as a dict with
the keys `$object` and `attrs`, and records wrong answers (a router's `net_mode` is `bridge` there).

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again; it keeps the `--messages` of the first time:

    sh rust/unit.sh device-network record

No number of a key, and no MTU, goes beyond 64 bits, where the port differs, as docs/design.md says:
tests/network.rs holds what it does with a key's, and core-config's tests/config.rs with a value's
(`_int`)."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

DEVS = ["br0", "eth0", "ath0", "eth0.10", "ñ"]
MASKS = ["255.255.255.0", "255.255.255.0", "255.255.0.0", "255.0.0.0", "255.255.255.252",
         "255.255.255.254", "255.255.255.255", "0.0.0.0", "0.0.0.255", "255.0.255.0", "24", "0",
         "33", "024", "", "x", "/24", "٢٤"]


def pick(*options):
    return rnd.choice(options)


def switch():
    return pick("enabled", "enabled", "enabled", "disabled", "ENABLED", "")


def address():
    return pick(f"10.{rnd.randrange(3)}.0.{pick(0, 1, 5, 20, 254, 255)}",
                f"192.168.{pick(1, 10)}.{pick(0, 1, 20, 255)}", "192.0.2.1", "0.0.0.0", "", "x",
                "10.0.0.٣", "010.0.0.1", "10.0.0.1 ", "10.0.0.1/24")


def netmask():
    return pick(*MASKS)


def made_mask():
    """A netmask, host mask or prefix length made at random, or four octets of any kind."""
    ones = rnd.randrange(33)
    bits = (0xFFFFFFFF << (32 - ones)) & 0xFFFFFFFF

    def octets(bits):
        return ".".join(str(bits >> shift & 255) for shift in (24, 16, 8, 0))
    return pick(octets(bits), octets(bits ^ 0xFFFFFFFF), octets(rnd.getrandbits(32)),
                "0" * rnd.randrange(3) + str(rnd.randrange(40)))


def mode_text():
    """A network mode's name, or a text made at random."""
    made = "".join(pick(*"abdeghiorsuñİ ") for _ in range(rnd.randrange(1, 8)))
    return pick("bridge", "router", "soho", None, "", "Bridge", "ñ", made)


def device():
    return pick(*DEVS, "br0", "ath0", "eth0")


def flavor():
    return pick("v8", "v6", None)


def entry(cfg, prefix, n, fields):
    """`prefix.n.field` for most of the fields."""
    for field, value in fields.items():
        if rnd.random() < 0.88:
            cfg[f"{prefix}.{n}.{field}"] = value


def anything():
    """A configuration of every key the page reads, each one most times."""
    cfg = {}
    mode = pick("bridge", "router", "router", "soho", "Router", "ROUTER", "SOHO", None, "",
                "other")
    if mode is not None:
        cfg["netmode"] = mode
    if rnd.random() < .5:
        cfg["radio.1.mode"] = pick("master", "Master", "managed", "")
    for section in ("dhcpc", "ppp", "dhcpd", "resolv.nameserver", "route", "iptables.sys.tcpmss"):
        if rnd.random() < .7:
            cfg[f"{section}.status"] = switch()
    for n in range(1, rnd.randrange(2, 5)):
        entry(cfg, "netconf", n, {
            "devname": pick(*DEVS), "role": pick("mlan", "wan", "wan", "lan", "lan", ""),
            "status": pick("enabled", "enabled", "enabled", switch()), "ip": address(),
            "netmask": netmask(), "mtu": pick("1500", "1500", "1400", "x", "", "0", " 900 ", "٩٠٠"),
            "autoip.status": switch(), "ip6.status": switch()})
    for n in rnd.sample([1, 2, 3, 10], rnd.randrange(3)):
        entry(cfg, "dhcpc", n, {"devname": pick(*DEVS), "status": switch(), "fallback": address(),
                                "fallback_netmask": netmask()})
    for n in rnd.sample([1, 2, 3, 10], rnd.randrange(3)):
        entry(cfg, "ppp", n, {
            "devname": pick(*DEVS), "status": switch(), "name": pick("made-up", " ", "", "ñandú"),
            "password": pick("made-up", ""), "pppoe_service": pick("s", ""), "fallback": address(),
            "fallback_netmask": netmask(),
            "mtu": pick("1492", "63", "64", "1518", "1519", "x", "", " 70 ", "٧٠", "-1"),
            "mru": pick("1492", "1501", "", "1500"), "mru_negotiation": switch(),
            "require.mppe128": switch(), "ipv6.status": switch()})
    for n in rnd.sample([1, 2, 10], rnd.randrange(3)):
        entry(cfg, "route", n, {"netmask": pick("0", "0", "0.0.0.0", "24", ""),
                                "ip": pick("0.0.0.0", "", "10.0.0.0"), "gateway": address(),
                                "status": switch(), "devname": pick(*DEVS)})
    for n in rnd.sample([1, 2, 10], rnd.randrange(3)):
        entry(cfg, "dhcpd", n, {"devname": pick(*DEVS), "status": switch(), "start": address(),
                                "end": address(), "lease_time": pick("600", "", "3600")})
    for n in (1, 2):
        entry(cfg, "resolv.nameserver", n, {"ip": address(), "status": switch()})
    for prefix in ("iptables.sys.masq", "iptables.sys.dmz", "iptables.sys.mgmt",
                   "ip6tables.sys.mgmt", "dhcp6c", "bridge"):
        if rnd.random() < .4:
            entry(cfg, prefix, pick(1, 2), {"devname": pick("ppp+", *DEVS)})
    items = list(cfg.items())
    if rnd.random() < .3:
        rnd.shuffle(items)
    return dict(items)


def almost():
    """A configuration that is right but for what it changes: it reaches each problem."""
    mode = pick("bridge", "router", "router", "soho")
    dev = "br0" if mode == "bridge" else "ath0"
    cfg = {"netmode": mode, "netconf.1.devname": dev,
           "netconf.1.role": pick("mlan" if mode == "bridge" else "wan", "wan", ""),
           "netconf.1.status": "enabled",
           "netconf.1.ip": pick("10.3.0.5", "10.3.0.5", "10.3.0.0", "10.3.0.255", "0.0.0.0", "",
                                "10.4.0.9", "x"),
           "netconf.1.netmask": pick("255.255.255.0", "255.255.0.0", "255.255.255.254", "x"),
           "netconf.1.mtu": pick("1500", "1400", ""), "route.1.netmask": "0",
           "route.1.ip": "0.0.0.0", "route.1.status": pick("enabled", "enabled", "disabled"),
           "route.1.gateway": pick("10.3.0.1", "10.3.0.5", "10.9.0.1", "x", "")}
    if mode != "bridge":
        cfg.update({"netconf.2.devname": "eth0", "netconf.2.role": "lan",
                    "netconf.2.status": "enabled",
                    "netconf.2.ip": pick("10.4.0.1", "10.4.0.1", "10.3.0.1", "10.4.0.255"),
                    "netconf.2.netmask": pick("255.255.255.0", "255.255.255.0", "x"),
                    "dhcpd.status": "enabled", "dhcpd.1.status": "enabled",
                    "dhcpd.1.devname": "eth0",
                    "dhcpd.1.start": pick("10.4.0.10", "10.4.0.10", "10.4.0.1", "10.5.0.1", "x"),
                    "dhcpd.1.end": pick("10.4.0.99", "10.4.0.2", "10.4.1.1")})
    if rnd.random() < .3:
        cfg["radio.1.mode"] = pick("master", "managed")
    kind = pick("static", "static", "dhcp", "pppoe")
    section = {"static": None, "dhcp": "dhcpc", "pppoe": "ppp"}[kind]
    if section:
        cfg.update({f"{section}.status": "enabled", f"{section}.1.status": "enabled",
                    f"{section}.1.devname": dev,
                    f"{section}.1.fallback": pick("10.4.0.7", "192.168.10.1", "192.168.10.0"),
                    f"{section}.1.fallback_netmask": pick("255.255.255.0", "255.255.0.0")})
    if kind == "pppoe":
        cfg.update({"ppp.1.name": pick("made-up", " "), "ppp.1.mtu": pick("1492", "1500", "63"),
                    "ppp.1.mru": pick("1492", "1510"),
                    "ppp.1.mru_negotiation": pick("enabled", "disabled")})
    return cfg


def config():
    return pick(anything, anything, almost)()


def interface():
    """An interface, as `net_iface` gives it (sometimes found as the web finds it)."""
    ifc = {"n": pick(1, 2, 10), "devname": device(), "role": pick("wan", "lan", "mlan", ""),
           "ip": address(), "netmask": netmask(), "enabled": pick(True, False),
           "autoip": pick(True, False), "mtu": pick("1500", "1400", "", "x", "0", "1300")}
    if rnd.random() < .3:
        ifc["guessed"] = True
    return ifc


def settings():
    """What the PPPoE form gives."""
    return {"k": pick(None, 1, 2), "name": pick("made-up", ""), "password": "made-up",
            "service": pick("", "s"), "fallback": address(), "fallback_netmask": netmask(),
            "mtu": pick("1492", 1492, ""), "mru": pick("1492", 1400), "mppe": pick(True, False)}


def range_text():
    return pick(f"{address()}/{netmask()}", f"10.3.0.0/{pick(24, 16, 30, 8, 32, 0)}",
                "10.4.0.0/255.255.255.0", "10.0.0.0", "10.0.0.0/0.0.0.255", "10.0.0.0/24/1", "")


CALLS = {
    "netmode_label": lambda: [mode_text()],
    "net_mode": lambda: [config()],
    "net_iface": lambda: [config(), pick(1, 2, 3, 10)],
    "net_ifaces": lambda: [config()],
    "main_role": lambda: [config()],
    "main_iface": lambda: [config(), flavor()],
    "_role_fix": lambda: [interface(), pick("wan", "mlan")],
    "lan_ifaces": lambda: [config()],
    "ip_mode": lambda: [config(), device()],
    "default_route": lambda: [config()],
    "dns_servers": lambda: [config()],
    "dhcp_fallback": lambda: [config(), device()],
    "dhcp_server": lambda: [config(), device()],
    "bridge_of": lambda: [config(), device()],
    "prefix_len": lambda: [pick(netmask, made_mask)()],
    "parse_mask": lambda: [pick("", " ", "/", "//") + netmask() + pick("", " ", "\x1f")],
    "ppp_index": lambda: [config(), device()],
    "pppoe_settings": lambda: [config(), device()],
    "pppoe_limits": lambda: [config(), interface(), flavor()],
    "describe_ip": lambda: [config(), interface()],
    "plan_dns": lambda: [config(), address(), address()],
    "plan_static": lambda: [config(), interface(), address(), netmask(), pick(address(), ""),
                            address(), address()],
    "plan_dhcp": lambda: [config(), interface(), address(), netmask()],
    "plan_pppoe": lambda: [config(), interface(), settings()],
    "plan_lan": lambda: [config(), interface(), address(), netmask(), pick(True, False)]
    + pick([], [address(), address()], [address(), address(), "3600"]),
    "shift_into": lambda: [pick(address(), "10.3.0.7"), range_text(), range_text()],
    "net_problems": lambda: [config(), flavor()],
}

for function, arguments in CALLS.items():
    for _ in range(CASES * (3 if function == "net_problems" else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
