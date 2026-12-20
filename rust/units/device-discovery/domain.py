"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-discovery's exports (E02-REQ-13): Ubiquiti discovery's datagrams, CDP and LLDP frames
(whole, cut and oversized), the devices that they make, as discovery's lists hold them (their MACs
as `{"$set": …}`, their address pairs as tuples), merged with what CDP, LLDP and the active search
found, and what is typed as a target or as ports. Every MAC, name and address is made up.

The devices are made by the original's own parsers from made-up packets, so they have the shapes
that the program gives. Gate's `literals` reads the literals of the dependencies too, so the domain
gives none of the values that they write and discovery.py does not: no netmask is 255.255.255.0,
which one of core-validation's msgids holds (tests/discovery.rs uses it), and no interface is eth0
or br0 and no address 192.168.1.20 or 192.168.10.1, device-network's defaults.

The recording runs apart, as AD-8 asks of a unit whose module opens sockets:

    XDG_DATA_HOME=$(mktemp -d) rust-anything record rust/units/device-discovery --messages --sandbox

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function)."""
import json
import os
import random
import sys

sys.path.insert(0, os.getcwd())
from airos_tui.device.discovery import (  # noqa: E402
    BROADCAST, CDP_MAC, CDP_SNAP, LLDP_MACS, _active_entry, parse_discovery, parse_neighbor_frame)

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))


def pick(*options):
    return rnd.choice(options)


def raw(data):
    return {"$bytes": list(data)}


def mac_bytes():
    return bytes([pick(0x02, 0x06, 0x0A, 0x0E, 0x12), *(rnd.randrange(256) for _ in range(5))])


MACS = [mac_bytes() for _ in range(6)]


def a_mac():
    return pick(*MACS) if rnd.random() < .7 else mac_bytes()


def address():
    return pick(f"10.{rnd.randrange(4)}.{pick(0, 1, 7)}.{pick(1, 2, 20, 254, 255)}",
                f"192.168.{pick(1, 11)}.{pick(1, 21, 100, 101, 255)}", "192.0.2.7", "0.0.0.0",
                "169.254.3.4", "10.3.0.5")


def ip_bytes():
    return bytes(int(x) for x in address().split("."))


def text(*words):
    if rnd.random() < .15:         # (what a terminal obeys, C1 too, and what has no width of its own)
        return pick("a\x1b[2Jb", "one\r\ntwo\nthree", "\x07\x7fx\x9b1m", "\x1d a\x00b \x85",
                    "\u202eevil\u202c", "a\u200bb\u00ad\u2028c", "\ufeff\U000e0041 x\u2064",
                    "a\u061c\u180e\ufffbb").encode()
    return pick(*words, "ñandú", "made-up", "", " pad ", "a\x00", "x" * 40).encode() \
        if rnd.random() < .9 else pick(b"\xff\xfe", b"\xc3", b"bad\x80text")


FW = ["WA.ar934x.v8.7.19.48279.230404.1305", "XM.ar7240.v6.3.6.33330.210818.1859", "XW.v6.1.7",
      "2XC.ipq40xx.v8.7.11", "TI.v6.3", "UF.v1.2.3", "wa.x.V8.7", "XC.qca955x.v8.7.17", "", "WA",
      "WA.\nv8.7", "Made by\r\nXW.v6.3.4\nU", "WA.v٨.٧", "2WA.v8", "airOS XW.v6.3.4 and more",
      "EdgeSwitch 1.9"]


def tlv(kind, value):
    if rnd.random() < .05:
        return bytes([kind]) + len(value).to_bytes(2, "big") + value[:max(0, len(value) - 2)]
    return bytes([kind]) + len(value).to_bytes(2, "big") + value


def discovery_packet():
    """A v1 answer or announcement, sometimes cut, with a wrong header or a field too short."""
    head = bytes([pick(1, 1, 1, 2), pick(0, 6, 6, 0, 3)])
    body = b""
    if rnd.random() < .9:
        body += tlv(pick(0, 1, 1), a_mac() if rnd.random() < .95 else b"\x01\x02")
    for _ in range(rnd.randrange(3)):
        body += tlv(2, a_mac() + ip_bytes())
    for kind, words in ((3, FW), (0x0B, ["antena-1", "Torre Sur"]), (0x0C, ["LBE-5AC-Gen2", "NS5"]),
                        (0x0D, ["made-up-ssid"]), (0x14, ["LiteBeam 5AC Gen2", "NanoStation"])):
        if rnd.random() < .7:
            body += tlv(kind, text(*words) if kind != 3 else pick(*FW).encode())
    if rnd.random() < .6:
        body += tlv(0x0A, rnd.randrange(0, 4_000_000).to_bytes(4, "big"))
    if rnd.random() < .6:
        body += tlv(0x0E, bytes([pick(2, 3, 3, 1, 0)]) if rnd.random() < .9 else b"\x02\x03")
    data = head + len(body).to_bytes(2, "big") + body
    cut = rnd.random()
    if cut < .1:
        data = data[:rnd.randrange(len(data) + 1)]
    elif cut < .15:
        data += bytes(rnd.randrange(256) for _ in range(rnd.randrange(1, 9)))
    return data


def lldp_tlv(kind, value):
    length = len(value) if rnd.random() < .95 else len(value) + 5
    return ((kind << 9) | (length & 0x1FF)).to_bytes(2, "big") + value


def lldp_body(src):
    parts = []
    if rnd.random() < .9:
        parts.append(lldp_tlv(1, pick(b"\x04" + src, b"\x05\x01" + ip_bytes(), b"\x07name")))
    if rnd.random() < .9:
        parts.append(lldp_tlv(2, pick(b"\x03" + a_mac(), b"\x05eth1", b"\x07" + text("ath0"), b"")))
    if rnd.random() < .85:
        parts.append(lldp_tlv(3, b"\x00\x78"))
    for kind, words in ((5, ["antena-2", "switch"]), (6, ["Ubiquiti " + pick(*FW)])):
        if rnd.random() < .7:
            parts.append(lldp_tlv(kind, text(*words)))
    for _ in range(rnd.randrange(3)):
        parts.append(lldp_tlv(8, b"\x05\x01" + ip_bytes() + b"\x02\x00\x00\x00\x01\x00"))
    rnd.shuffle(parts)
    if rnd.random() < .8:
        parts.append(b"\x00\x00")
    return b"".join(parts)


def cdp_body():
    def field(kind, value):
        length = len(value) + 4 if rnd.random() < .95 else pick(3, 0, len(value) + 40)
        return kind.to_bytes(2, "big") + length.to_bytes(2, "big") + value

    def addresses():
        n = rnd.randrange(4)
        out = (n + pick(0, 0, 1)).to_bytes(4, "big")
        for _ in range(n):
            out += pick(b"\x01\x01\xcc\x00\x04" + ip_bytes(), b"\x02\x08" + b"\xaa" * 8 + b"\x00\x10"
                        + b"\xfe" * 16, b"\x01\x01\xcc\x00\x03\x01\x02\x03", b"\x01\x01\xcc")
        return out
    parts = [field(1, text("antena-3", "SEP001")), field(2, addresses()), field(3, text("eth1")),
             field(5, ("Version " + pick(*FW)).encode()), field(6, text("NanoBeam", "cisco WS")),
             field(0x16, addresses())]
    rnd.shuffle(parts)
    return bytes([pick(1, 2, 2, 3), 180, 0, 0]) + b"".join(parts[:rnd.randrange(len(parts) + 1)])


def frame():
    src = a_mac()
    kind = rnd.random()
    if kind < .45:
        dst, etype, body = pick(*LLDP_MACS), b"\x88\xcc", lldp_body(src)
    elif kind < .9:
        body = CDP_SNAP + cdp_body()
        size = len(body) if rnd.random() < .9 else pick(3, 1500, len(body) - 4)
        dst, etype = pick(CDP_MAC, CDP_MAC, LLDP_MACS[0]), size.to_bytes(2, "big")
        if rnd.random() < .1:
            body = b"\xaa\xaa\x03\x00\x00\x0c\x20\x01" + body[8:]
    else:
        dst, etype, body = mac_bytes(), pick(b"\x08\x00", b"\x86\xdd", b"\x05\xdd"), text("x")
    head = dst + src
    if rnd.random() < .15:
        head += b"\x81\x00\x00\x0a"
    data = head + etype + body
    if rnd.random() < .1:
        data = data[:rnd.randrange(len(data) + 1)]
    return data, src


def enc(v):
    """A device as the bridge carries it: its sets and tuples marked."""
    if isinstance(v, set):
        return {"$set": sorted(v)}
    if isinstance(v, tuple):
        return {"$tuple": [enc(x) for x in v]}
    if isinstance(v, list):
        return [enc(x) for x in v]
    if isinstance(v, dict):
        return {k: enc(x) for k, x in v.items()}
    return v


def web(ip):
    port = pick(443, 80, 8443, 8080)
    scheme = pick("https", "http")
    airos = pick("8", "8", "6", "")
    return {"url": f"{scheme}://{ip}" + ("" if port in (443, 80) else f":{port}"), "scheme": scheme,
            "port": port, "airos": airos,
            "model": pick("LiteBeam 5AC", "LiteBeam 5AC", "", " 5AC\x1b[0m\n", "Lite\u200b\u202e5AC")
            if airos == "8" else "",
            "mac": ":".join(f"{b:02X}" for b in a_mac()) if airos == "6" and rnd.random() < .8
            else "", "first_setup": airos == "8" and rnd.random() < .3,
            "factory_password": airos == "8" and rnd.random() < .3,
            "status": pick(0, 200, 302), "location": pick("", "https://x/")}


def found_device():
    """One device as discovery's answer, CDP or LLDP, or the active search gives it."""
    for _ in range(20):
        kind = rnd.random()
        if kind < .5:
            d = parse_discovery(discovery_packet(), address())
        elif kind < .8:
            d = parse_neighbor_frame(frame()[0])
            if d is not None:
                d["local"] = pick("eth1", "")
        else:
            ip = address()
            mac = ":".join(f"{b:02X}" for b in a_mac()) if rnd.random() < .6 else ""
            d = _active_entry(ip, pick("eth1", ""), web(ip), mac)
        if d is not None:
            if rnd.random() < .2 and "protocols" not in d:
                d["protocols"] = pick(["ubnt"], ["ubnt", "lldp"], ["cdp", "ubnt"])
            return d
    return parse_discovery(b"\x01\x00\x00\x09\x00\x00\x06" + MACS[0], "10.0.0.1")


def devices():
    return [found_device() for _ in range(rnd.randrange(5))]


def heard():
    """What CDP and LLDP announced: neighbors only, each with the interface that heard it."""
    out = []
    for _ in range(rnd.randrange(5)):
        d = parse_neighbor_frame(frame()[0])
        if d is not None:
            d["local"] = pick("eth1", "wlan1", "")
            out.append(d)
    return out


MASKS = ["255.255.0.0", "255.255.255.128", "255.255.252.0", "255.255.255.252", "255.255.255.254",
         "255.255.255.255", "255.0.0.0", "0.0.0.0", "16", "x"]


def ifaces():
    out = []
    for n in range(rnd.randrange(4)):
        ip = pick("10.3.0.9", "10.0.0.20", "192.168.1.100", "192.0.2.7", "172.16.5.1", "x")
        out.append({"$tuple": [n + 1, pick("eth1", "wlan1", "br1", "eth1.10"), ip, pick(*MASKS)]})
    return out


def target():
    return pick(BROADCAST, BROADCAST, "10.3.255.255", "10.0.255.255", "192.168.1.127", "10.3.0.5",
                "antena.local", "")


def typed():
    return pick("10.0.0.1", "10.0.0.1:443", "https://10.0.0.1:8443/", "[::1]", "http://[x", "antena",
                "HTTP://Antena.Local:80", "user@antena", "fe80::1%eth0", "[fe80::1%Eth0]",
                "10.3.0.0/16", "10.3.0.5 / 255.255.0.0", "10.0.0.0/33", " 10.0.0.1 ", "", "/24",
                "10.0.0.1/", "http://", "https://[v1.x]:x/", "ñandú:8080", "10.3.0.0/16/1")


def location():
    return pick("https://10.0.0.1/", "https://10.0.0.1:8443/login.cgi", "HTTPS://10.0.0.1:443",
                "http://10.0.0.1/", "/login.cgi", "https://[::1]/", "https://10.0.0.1:x/",
                "https://10.0.0.2/", "https://Antena/", "", "https://10.0.0.1:0/",
                "https://10.0.0.1:70000/", "https://", "https://[x/")


def ports_text():
    if rnd.random() < .5:
        return pick(", ", ",", " ", " ,").join(str(rnd.randrange(1, 65536)) for _ in range(
            rnd.randrange(1, 5)))
    return pick("443, 80", "443,80,8443", " 80 ", "", ",", "0", "65535", "65536", "x", "443 443",
                "1\u3000 2", "80;443", "٨٠", "000443", "123456")


CALLS = {
    "norm_mac": lambda: [pick(pick(":", "-", "", " ", ".").join(f"{b:02x}" for b in a_mac()),
                              "68:d7:9a:98:fb:ff", "68D79A98FBFF", "68-D7-9A-98-FB-FF", "68:d7",
                              "zz:68:d7:9a:98:fb:ff", "", "02:00:00:00:00:01:aa", "٦٨d79a98fbff")],
    "_ip_key": lambda: [pick(address(), "10.0.0.01", "x", "", "::1", " 10.0.0.1")],
    "airos_version": lambda: [pick(*FW)],
    # (an empty datagram or frame in a few cases: E02-REQ-13.1)
    "parse_discovery": lambda: [raw(b"" if rnd.random() < .03 else discovery_packet()), address()],
    "_local_iface_for": lambda: [pick(address(), "127.0.0.1", "x", "10.3.0.9"), ifaces()],
    "probe_plan": lambda: [target(), ifaces()],
    "discovery_host": lambda: [typed()],
    "parse_lldp": lambda: [raw(lldp_body(a_mac())), raw(a_mac())],
    "parse_cdp": lambda: [raw(cdp_body()), raw(a_mac())],
    "parse_neighbor_frame": lambda: [raw(b"" if rnd.random() < .03 else frame()[0])],
    "merge_neighbors": lambda: [enc(devices()), enc(heard())],
    "protocols_label": lambda: [enc(found_device())],
    "_setup_warning": lambda: [enc(found_device())],
    "discovery_line": lambda: [enc(found_device())] + pick([], [True], [False]),
    "setup_legend": lambda: [enc(devices() + [_active_entry(ip, "", web(ip), "") for ip in
                                              rnd.sample(["10.0.0.1", "10.0.0.2", "10.3.0.5"],
                                                         rnd.randrange(3))])],
    "format_discovered": lambda: [enc(found_device())],
    "discovery_json": lambda: [enc(found_device())],
    "discovery_table": lambda: [enc(devices())],
    "is_airos": lambda: [enc(found_device())],
    "airos_only": lambda: [enc(devices())],
    "parse_ports": lambda: [ports_text()],
    "_https_port": lambda: [pick("10.0.0.1", "10.0.0.2", "antena"), pick(301, 302, 303, 307, 308,
                                                                          200, 404), location()],
    "_active_entry": lambda: (lambda ip: [ip, pick("eth1", ""), web(ip),
                                          pick("", "02:00:00:00:00:01", "02:00:00:00:00:02")])(
                                              address()),
    "merge_active": lambda: [enc(devices()), enc([d for d in devices() if "web" in d] or [
        _active_entry("10.0.0.1", "", web("10.0.0.1"), "")])],
}

for function, arguments in CALLS.items():
    many = function in ("parse_discovery", "parse_neighbor_frame", "merge_neighbors", "merge_active")
    for _ in range(CASES * (2 if many else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
