"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-netmode's exports (AD-36): configurations of each network mode, with bridges inside bridges,
VLANs, aliases and what a new mode loses, and some with the management VLAN right but for one thing;
with odd values and non-ASCII texts. A configuration is a plain dict of texts, never a Config, and
every name and address is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-netmode record

What it leaves out: the netmasks 255.255.255.0 and 255.255.255.255 and the templates' keys as
texts, which only the units below write and gate's `literals` would count; a number beyond 64 bits,
where the port differs, as docs/design.md says; and a bridge that is its own port, whose
RecursionError `tests/netmode.rs` compares: a bridge here has inside only those of a larger
number."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

# What a new mode may lose, and the sections of a WAN's entry.
SECTIONS = ("iptables.sys.masq", "iptables.sys.portfw", "iptables.sys.fw", "ebtables.sys.fw",
            "iptables.sys.dmz", "tshaper", "ppp", "dhcpd", "dhcprelay", "dhcp6d", "route6",
            "igmpproxy", "upnpd", "iptables.sys.mgmt", "ip6tables.sys.mgmt")


def pick(*options):
    return rnd.choice(options)


def some(options, share=.7):
    """A dict of some of `options`, each a key and what draws its value."""
    return {key: draw() for key, draw in options.items() if rnd.random() < share}


def switch():
    return pick("enabled", "enabled", "enabled", "disabled", "", "ENABLED")


def flavor():
    return pick("v8", "v8", "v6", "v6", None)


def hardware():
    return pick("eth0", "ath0", "ath0", "eth1", "wlan0", "eth0.7", "ath0.7", "ath0.30", "ñ")


def number(*usual):
    """The N of a key: a usual one, or one that no other key's text repeats."""
    return pick(*usual, *usual, *usual, "03", "٤")


def security():
    """The keys of the radio, WPA and WDS that the bridge's firewall reads."""
    first, second = (f"wpasupplicant.profile.1.network.{n}.key_mgmt.1.name" for n in (1, 2))
    proto = "wpasupplicant.profile.1.network.1.proto.1"
    return some({
        "radio.1.mode": lambda: pick("master", "Master", "managed", "managed", ""),
        "wireless.1.wds.status": switch, "wireless.1.macclone": switch, "aaa.status": switch,
        "aaa.1.status": switch,
        "aaa.1.wpa.mode": lambda: pick("0", "1", "2", "2", "x", " 2 ", "-1"),
        "wpasupplicant.status": switch, "wpasupplicant.device.1.status": switch,
        first: lambda: pick("NONE", "NONE", "WPA-PSK", ""), second: lambda: pick("NONE", "WPA-EAP"),
        f"{proto}.name": lambda: "RSN", f"{proto}.mode": lambda: pick("0", "1")}, .75)


def bridges():
    """Up to three bridges, each with ports of the hardware, of VLANs and of those after it."""
    out, count = {}, rnd.randrange(4)
    for b in range(count):
        n = pick(b + 1, b + 1, b + 5)
        inside = [f"br{after}" for after in range(b + 1, count)]
        if rnd.random() < .92:
            out[f"bridge.{n}.devname"] = pick(f"br{b}", f"br{b}", f"br{b}", "")
        for p in rnd.sample((1, 2, 3, 12), rnd.randrange(4)):
            port = f"bridge.{n}.port.{p}"
            out.update(some({f"{port}.devname": lambda: pick(hardware(), hardware(), *inside, ""),
                             f"{port}.status": switch}, .85))
    return out


def anything():
    """A configuration of every key that the module reads, each one most times."""
    out = {**some({"netmode": lambda: pick("bridge", "bridge", "Bridge", "router", "soho", "", "x"),
                   "gui.network.advanced.status": switch}), **security(), **bridges()}
    for section in ("bridge", "ebtables", "ebtables.sys", "ebtables.sys.arpnat",
                    "ebtables.sys.eap"):
        if rnd.random() < .5:
            out[f"{section}.status"] = switch()
    for _ in range(rnd.randrange(4)):
        n = number(1, 2, 5)
        out.update(some({f"vlan.{n}.devname": hardware, f"vlan.{n}.status": switch,
                         f"vlan.{n}.id": lambda: pick("7", "30", ""),
                         f"vlan.{n}.comment": lambda: pick("made-up", "ñandú")}, .85))
    for section in rnd.sample(SECTIONS + ("vlan", "iptables.sys.masq", "iptables.sys.mgmt"), 9):
        if rnd.random() < .8:
            out[f"{section}.status"] = switch()
        for _ in range(rnd.randrange(3)):
            n = number(1, 2, 7)
            devname = pick("ppp+", "eth0", "ath0", "br0")
            out.update(some({f"{section}.{n}.status": switch,
                             f"{section}.{n}.devname": lambda: devname}, .85))  # noqa: B023
    for n in rnd.sample((1, 2, 7), rnd.randrange(3)):
        out.update(some({f"route.{n}.status": switch, f"route.{n}.devname": hardware,
                         f"route.{n}.netmask": lambda: pick("0", "0.0.0.0", "24"),
                         f"route.{n}.ip": lambda: pick("0.0.0.0", "10.9.0.0", "")}, .85))
    for n in rnd.sample((1, 2, 4), rnd.randrange(3)):
        out.update(some({f"netconf.{n}.devname": hardware, f"netconf.{n}.ip": address,
                         f"netconf.{n}.alias.1.ip": lambda: pick("10.9.0.7", ""),
                         f"netconf.{n}.alias.2.status": switch}, .5))
    items = list(out.items())
    if rnd.random() < .3:
        rnd.shuffle(items)
    return dict(items)


def managed(wrong=True):
    """A configuration with the management VLAN, right but for what it changes; or with nothing
    wrong, so that it has an ID."""
    def but(right, *others):
        return pick(right, right, right, *others) if wrong else right
    vlan = pick("2", "7", "4094", " 7", "٧", *("x", "") * wrong)
    ports = pick(["eth0", "ath0"], ["ath0", "eth0", "eth1"], ["eth0"], *[[]] * wrong)
    out = {"netmode": pick("bridge", "bridge", "bridge", "router"), "bridge.1.devname": "br0",
           "bridge.2.devname": but("br1", "br2")}
    for p, port in enumerate(ports, 1):
        out[f"bridge.1.port.{p}.devname"] = but(port, port, "eth9.1")
        out[f"bridge.2.port.{p}.devname"] = but(f"{port}.{vlan}", *[f"{port}.{vlan}"] * 2, port)
        for b in (1, 2):
            if rnd.random() < .2:
                out[f"bridge.{b}.port.{p}.status"] = switch() if wrong else "enabled"
    return {**out, **security()}


def config():
    return pick(anything, anything, anything, managed)()


def tables():
    """A configuration of a WAN's entries, over PPPoE or not, and the interfaces that may have them:
    the arguments that `nat_devname` and what goes with it take."""
    out = config()
    devname = pick("eth0", "ath0", "br0")
    if rnd.random() < .5:
        out.update({"ppp.status": pick("enabled", "enabled", "disabled"), "ppp.1.devname": devname,
                    "ppp.1.status": pick("enabled", "enabled", "enabled", "disabled")})
    for section in ("iptables.sys.masq", "iptables.sys.mgmt", "ip6tables.sys.mgmt"):
        if rnd.random() < .6:
            n = pick(1, 2, 7)
            out.update({f"{section}.status": switch(), f"{section}.{n}.status": switch(),
                        f"{section}.{n}.devname": pick(devname, devname, "ppp+", "ppp+")})
    return [out, {"n": pick(1, 2), "devname": devname, "role": pick("wan", "lan", ""),
                  "ip": address(), "netmask": netmask(), "enabled": True, "autoip": False,
                  "mtu": pick("1500", "1400", "")}]


def address():
    return pick(f"10.9.{rnd.randrange(3)}.{pick(0, 1, 2, 3, 77, 126, 127, 252, 254, 255)}",
                "0.0.0.0", "", "x", "10.9.0.٣", "010.9.0.1", " 10.9.0.1")


def netmask():
    return pick("255.255.255.128", "255.255.255.128", "255.255.252.0", "255.255.255.252",
                "255.255.255.254", "0.0.0.63", "24", "30", "31", "32", "0", "33", "", "x",
                "255.0.255.0", "٢٤")


def lan():
    """An address with its netmask: most times, of a network with a range."""
    if rnd.random() < .3:
        return [address(), netmask()]
    return [f"10.9.{rnd.randrange(3)}.{rnd.randrange(256)}",
            pick("255.255.255.128", "255.255.252.0", "255.255.255.252", "0.0.0.63", "24", "30")]


def board():
    return some({
        "board.netmodes": lambda: pick("1", "2", "3", "5", "7", "0", "x", "", " 6 ", "-1", "٣"),
        "board.phycount": lambda: pick("1", "2", "5", "0", "x", "", "-2", "٢"),
        "feature.g3": lambda: pick("0", "0", "1", "", "2", " 1")})


def section():
    """A key, and sections that may have it inside, in all that Python iterates; or with something
    that is no section, or no sections at all."""
    names = [pick("vlan", "netconf", "route", "route6", "ebtables.sys", "ñ", "")
             for _ in range(rnd.randrange(4))]
    key = pick("vlan", "vlan.1.id", "vlans.77.id", "netconf.77.ip", "route6.77.ip", "route.77.ip",
               "ebtables.sys.fw", "ebtables.system", "ebtables.77.x", "ñ.1", "ñandú", "", ".x")
    odd = names + pick([7], [None, "vlan"], [2.5], [["vlan"]], [{"$tuple": ["vlan"]}])
    rnd.shuffle(odd)
    right = pick(names, {"$tuple": names}, {"$set": sorted({*names})}, dict.fromkeys(names, "x"))
    wrong = pick(odd, {"$tuple": odd}, {"$dict": [[7, "x"]]}, pick("vlan", "ñx", ""),
                 pick(7, None, True))
    return [key, pick(right, right, right, wrong)]


def vlan_id():
    return pick("", " ", " 5 ", "1", "2", "4094", "4095", "٥", "x", "-3", "+3", "3.0", "007",
                "\x1f8", "8\n", 1, 2, 10, 4094, 4095, -3, 2.5, True, None, str(rnd.randrange(6000)),
                rnd.randrange(6000))


CALLS = {
    "_in_sections": section,
    "board_netmodes": lambda: [board()],
    "two_ports": lambda: [board()],
    "is_ap": lambda: [config()],
    "iface_side": lambda: [config(), pick("br0", "br0", "br0", "br1", "br2", hardware(), "")],
    "wpa_in_use": lambda: [pick(security, security, config)(), flavor()],
    "bridge_firewall": lambda: [config(), flavor()],
    "nat_devname": tables,
    "nat_on": tables,
    "mgmt_blocked": tables,
    "plan_nat": lambda: [*tables(), pick(True, False)],
    "plan_block_mgmt": lambda: [*tables(), pick(True, False)],
    "network_losses": lambda: [config(), *pick([], ["v6"], ["v8"])],
    "lan_range": lan,
    "mgmt_vlan_offered": lambda: [config(), pick("v8", flavor()), board()],
    "advanced_network": lambda: [config()],
    "mgmt_vlan": lambda: [managed(wrong=False) if rnd.random() < .6
                          else pick(managed, managed, config)()],
    "mgmt_vlan_problem": lambda: [vlan_id()],
}

# At every seed: a Gen3 board in bridge mode, then the same without that (E03-REQ-15.6); an ID that
# `int()` refuses; and a WAN's interface with no name.
AT_EVERY_SEED = [
    ("mgmt_vlan_offered", [{"netmode": "bridge"}, "v8", {"feature.g3": "1"}]),
    ("mgmt_vlan_offered", [{"netmode": "bridge"}, "v8", {}]),
    ("mgmt_vlan_problem", ["9" * 4301]),
    ("nat_devname", [{"netmode": "Router"}, {"n": 1}]),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, arguments in CALLS.items():
    for _ in range(CASES * (2 if function in ("bridge_firewall", "network_losses") else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
