"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-services' exports: configurations of both webs with every key that the Services page reads,
and with a DMZ that keeps the device's management ports, right but for one thing or complete;
boards, versions and UISP states; what a user types in each field, at both ends of its range; and
SSH's keys, in files and in lists. A configuration is a plain dict of texts, never a Config, and
every address, port, name and key is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-services record

What it leaves out: numbers beyond 64 bits, where the port differs, as docs/design.md says; a page's
settings of another kind than its own `*_settings` gives, as nothing else makes them; and the values
that only the units below write, which gate's `literals` would take for a recorded answer, as the
names of the network modes: a mode is in capitals here, which both programs read alike."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
NAN, HIGH = ({"$num": name} for name in ("NaN", "Infinity"))
BASE64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
DMZ = "iptables.sys.dmz"


def pick(*options):
    return rnd.choice(options)


def some(options, share=.7):
    """A dict of some of `options`, each a key and what draws its value."""
    return {key: draw() for key, draw in options.items() if rnd.random() < share}


def odd():
    """What a field may hold instead of what it should."""
    return pick(None, True, False, "", "7", "x", "ñ", 0, 1, 2, 3, 2.5, 1.0, NAN, HIGH, [], [1],
                {}, {"x": 1})


def switch():
    return pick("enabled", "enabled", "enabled", "disabled", "disabled", "", "true", "1", "ENABLED",
                "1.0", "x")


def port():
    return pick("81", "444", "24", "25", "8123", "2022", "", "0x51", "+22", "070", "x", "7x", " 90",
                "٢٢", str(rnd.randrange(66000)))


def flavor():
    return pick("v8", "v8", "v6", "v6", None)


# -- the configurations

SERVICES = {
    **dict.fromkeys(("httpd.status", "httpd.https.status", "sshd.status", "sshd.auth.passwd",
                     "telnetd.status", "snmp.status", "discovery.status", "discovery.cdp.status",
                     "wireless.1.addmtikie", "syslog.status", "syslog.remote.status",
                     "unms.status", "pwdog.status"), switch),
    **dict.fromkeys(("httpd.port", "httpd.https.port", "sshd.port", "telnetd.port",
                     "airview.tcp_port", "syslog.remote.port"), port),
    "discovery.lldp.status": lambda: pick("on", "off", "Active", "TRUE", "0", "1", "", "enable",
                                          "disabled"),
    "syslog.remote.ip": lambda: pick("192.0.2.9", "", "ñ"),
    **dict.fromkeys(("snmp.community", "snmp.contact", "snmp.location"),
                    lambda: pick("made-up", "ñandú", "", "a b")),
    "unms.uri": lambda: pick("-", "", unms(), unms(), unms()),
    "pwdog.host": lambda: pick("192.0.2.1", "", "tower.example"),
    **dict.fromkeys(("pwdog.period", "pwdog.delay", "pwdog.retry"),
                    lambda: pick("60", "0", "0x3c", "7 s", "x", "", "-5", " 9")),
    "pwdog.command": lambda: pick("made-up", ""),
}


def dmz(right=None):
    """A configuration with a DMZ whose exceptions are on; or, half of the times, with something
    else in one place or two."""
    right = rnd.random() < .5 if right is None else right
    def but(usual, *others):
        return usual if right or rnd.random() < .8 else pick(usual, *others)
    k = but(1, 2, 7)
    device = pick("eth0", "ath0")
    out = {"netmode": but("ROUTER", "bridge", "BRIDGE", "", "x"),
           "netconf.1.devname": device, "netconf.1.status": but("enabled", "disabled"),
           "netconf.1.role": but("wan", "lan", ""), "netconf.1.ip": "192.0.2.7",
           "netconf.2.devname": "br0", "netconf.2.status": "enabled", "netconf.2.role": "lan"}
    if rnd.random() < .3:              # (a WAN by PPPoE: its entries are ppp+'s)
        out.update({"ppp.status": "enabled", "ppp.1.devname": device, "ppp.1.status": "enabled"})
        device = "ppp+"
    if k != 1:
        out[f"{DMZ}.1.devname"] = "br0"
    out.update({"iptables.status": but("enabled", "disabled"),
                "iptables.sys.status": but("enabled", "disabled"),
                f"{DMZ}.status": but("enabled", "disabled", "", "1"),
                f"{DMZ}.{k}.devname": but(device, "br0", "eth9"),
                f"{DMZ}.{k}.status": but("enabled", "disabled", ""),
                f"{DMZ}.{k}.except.status": but("enabled", "disabled", "")})
    for i in rnd.sample(range(1, 12), rnd.randrange(12)):
        entry = f"{DMZ}.{k}.except.{pick(i, i, i, i, i, i, f'0{i}')}"
        out.update(some({f"{entry}.status": lambda: pick("enabled", "enabled", "disabled"),
                         f"{entry}.port": port, f"{entry}.proto": lambda: pick("TCP", "UDP")}, .9))
    out.update(some({f"{DMZ}.{k}.except.x.port": port, f"{DMZ}.{k}.except.1": port,
                     f"{DMZ}.{k}.excepts.1.port": port, f"{DMZ}.{k}1.except.1.port": port}, .1))
    return out


def anything():
    """A configuration with some keys of every service, sometimes in any order."""
    out = {**(dmz() if rnd.random() < .3 else {}), **some(SERVICES, pick(.1, .5, .9))}
    items = list(out.items())
    if rnd.random() < .3:
        rnd.shuffle(items)
    return dict(items)


def with_dmz():
    return {**dmz(), **some(SERVICES, pick(.1, .5, .9))}


def board():
    return some({"feature.g3": lambda: pick("0", "1", "1", "", "2", " 1", "x"),
                 "board.name": lambda: "made-up"})


def firmware():
    return pick("v8.5.7", "v8.6", "v8.6.0", "v8.10.1", "v9.0", "v7.9", "8.7.19", "v6.3.24", "", "x",
                "v8", "v8.", "v٨.٧", "v08.06", f"v{rnd.randrange(12)}.{rnd.randrange(12)}.1")


# -- UISP

def unms():
    """A key of the web's form, or almost: its length is around the least."""
    start = pick("wss://", "wss://", "wss://", "ws://", "http://", "")
    host = pick("uisp.example", "uisp.example", "192.0.2.5", "a_b.example-1", "example",
                "ñ.example")
    rest = pick(":443+", "+", "/x?y=1&z=[2]+", "")
    key = start + host + rest
    least = max(0, 55 - len(key))
    secret = "".join(rnd.choice(BASE64) for _ in range(pick(least, least, least - 1, least + 9)))
    return key + pick(secret, secret, secret, secret, secret + "+allowSelfSignedCertificate", "ñ" +
                      secret[1:], "😀" + secret[2:], secret[1:] + " ", secret + "\n")


def shown():
    references = pick("&amp;", "&amp", "&ampx", "&#241;", "&#xf1;", "&#0;", "&#128;", "&notit;",
                      "&copy", "&x;", "&", "&#9999999;", "&NotEqualTilde;", "")
    return pick("wss://uisp.example", "ñ", "") + references + pick("", ":443", ";") + pick(
        "", "+made-up", "+a+b", "+&amp;")


def unms_status():
    state = some({"status": lambda: pick(0, 1, 1, 2, 2, 2, 2, "2", "1", 3, odd()),
                  "timestamp": lambda: pick("2026-12-01 10:00:00", "-", "", 0, 1764583200,
                                             odd())}, .9)
    return some({"unms": lambda: pick(state, state, state, state, state, odd())}, .95)


# -- what a user types, and the pages' settings

def typed(*usual):
    text = pick(*usual)
    return pick(text, text, text, f" {text}\t", f"{text}x", "", "  ", None, True, "٣", "-1", "+5",
                2.5, [])


def settings(**fields):
    """A page's settings; one of ten times, without one of them."""
    if rnd.random() < .1:
        del fields[pick(*fields)]
    return fields


def text():
    return pick("made-up", "ñandú", "a b", "", None)


def yes():
    return pick(True, False)


def watchdog():
    return settings(on=yes(), host=pick("192.0.2.1", "", None),
                    interval=pick(300, 60, "60", 0, "", None, "7 s"),
                    delay=pick(300, "20", "", None), failures=pick(3, "15", "", None),
                     support=yes())


def web():
    return settings(https=yes(), https_port=port(), http_port=port())


def server_port():
    service, field = pick(("web", "http_port"), ("web", "https_port"), ("ssh", "port"),
                          ("telnet", "port"))
    used = pick("80", "443", "22", "23", "81", "444", "24", "25")
    value = pick(used, used, used, typed(8080, "2022"), "22:23", "0x16", "+22", 0, "65535", "65536",
                 "50841", "53762", "61780", "50840", str(rnd.randrange(70000)), "1 2", "1:", "7x")
    return [service, field, value, anything()]


# -- SSH's keys

def key_value(size=None):
    size = pick(8, 31, 32, 33, 60) if size is None else size
    return "".join(rnd.choice(BASE64) for _ in range(size - 1)) + "="


VALUES = [key_value(size) for size in (8, 32, 33, 60)]


def ssh_key():
    out = {"value": pick(*VALUES), "type": pick("ssh-rsa", "ssh-rsa", "ssh-dsa", "ssh-dss", ""),
           "comment": pick("me@tower", "ñ", "", None), "on": yes()}
    if rnd.random() < .2:
        del out[pick("type", "type", "comment", "comment", "on", "on", "value")]
    return out


def keys(most=4):
    return [ssh_key() for _ in range(rnd.randrange(most))]


def key_config():
    """Keys in a configuration: numbered up to 11, with gaps, each without something at times."""
    out = {}
    for n in rnd.sample(range(1, 12), rnd.randrange(12)):
        entry = f"sshd.auth.key.{n}"
        out.update(some({f"{entry}.value": lambda: pick(*VALUES, *VALUES, ""),
                         f"{entry}.type": lambda: pick("ssh-rsa", "ssh-dss", ""),
                         f"{entry}.comment": lambda: pick("me@tower", "ñ", ""),
                         f"{entry}.status": lambda: pick("enabled", "enabled", "disabled",
                                                          "")}, .9))
    return out


def key_file():
    """The text of a file of keys, whose lines are right half of the times."""
    right = rnd.random() < .6
    def line():
        usual = pick("ssh-rsa", "ssh-dsa") + pick(" ", " \t", "\u3000") + key_value() + pick(
            "", " me@tower", " ñ", "  ")
        return usual if right else pick(usual, usual, "ssh-dss AAAA", "ssh-rsa", "ssh-rsa AAAA a b",
                                        " " + usual, "ssh-rsa é", "# made-up")
    ends = pick("\n", "\n", "\r\n", "\n\n", " \n\t\n ", "\x1f\n\u3000")
    text = ends.join(line() for _ in range(rnd.randrange(4)))
    return pick("", "", "", "\n", " \n", " ") + text + pick("", "\n", "\n \n", " ", "\x0c")


CALLS = {
    "services_offered": lambda: [flavor(), board()],
    "discovery_settings": lambda: [anything(), flavor()],
    "dmz_mgmt_exceptions": lambda: [with_dmz(), flavor()],
    "lldp_offered": lambda: [pick("v8", "v8", flavor()), firmware(), anything()],
    "lldp_enabled": lambda: [anything()],
    "unms_key": lambda: [anything()],
    "unms_on": lambda: [anything()],
    "unms_key_shown": lambda: [pick(unms, shown, shown)()],
    "unms_key_problem": lambda: [pick(unms(), unms(), unms(), unms(), unms(), "", " \t", "\x1f")],
    "unms_state": lambda: [unms_status()],
    "watchdog_settings": lambda: [anything()],
    "watchdog_problem": lambda: pick(
        ["host", typed("192.0.2.1", "192.0.2.256", "tower.example", "192.0.02.1")],
        ["interval", typed(300, "1", "0", "007", 0)],
        ["delay", typed(20, "19", "65535", 65536, "-20", 300)],
        ["failures", typed(3, "2", "15", 16, "-3")]),
    "plan_watchdog": lambda: [watchdog()],
    "access_offered": lambda: [flavor(), board()],
    "snmp_settings": lambda: [anything()],
    "snmp_problem": lambda: [pick("community", "contact", "location", "on"), typed("made-up")],
    "plan_snmp": lambda: [settings(on=yes(), community=text(), contact=text(), location=text())],
    "web_settings": lambda: [anything()],
    "plan_web": lambda: [web()],
    "web_endpoint": lambda: [web()],
    "ssh_settings": lambda: [anything()],
    "plan_ssh": lambda: [settings(on=yes(), port=port(), passwd=yes())],
    "ssh_keys": lambda: [key_config()],
    "parse_ssh_keys": lambda: [key_file()],
    "add_ssh_keys": lambda: [keys(), keys()],
    "ssh_key_shown": lambda: [ssh_key()],
    "telnet_settings": lambda: [anything()],
    "plan_telnet": lambda: [settings(on=yes(), port=port())],
    "syslog_settings": lambda: [anything()],
    "syslog_problem": lambda: pick(["ip", typed("192.0.2.9", "192.0.2.256", "tower.example")],
                                   ["port", typed(514, "0", 1, "65535", 65536)]),
    "plan_syslog": lambda: [settings(on=yes(), remote=yes(), ip=pick("192.0.2.9", "", None),
                                     port=port())],
    "service_port": lambda: [pick(port(), port(), "0x16", "22:23", " 7\t", "-3", "x")],
    "service_port_problem": server_port,
}

# At every seed (E03-REQ-15.10). A DMZ that keeps the ports, and the same but for one thing.
KEPT = {"netmode": "ROUTER", "netconf.1.devname": "eth0", "netconf.1.status": "enabled",
        "netconf.1.role": "wan", "iptables.status": "enabled", "iptables.sys.status": "enabled",
        f"{DMZ}.status": "enabled", f"{DMZ}.1.devname": "eth0", f"{DMZ}.1.status": "enabled",
        f"{DMZ}.1.except.status": "enabled"}
SECOND = {f"{DMZ}.1.devname": "br0", f"{DMZ}.2.devname": "eth0", f"{DMZ}.2.status": "enabled",
          f"{DMZ}.2.except.status": "enabled", f"{DMZ}.2.except.1.port": "7"}
PPPOE = {"ppp.status": "enabled", "ppp.1.devname": "eth0", "ppp.1.status": "enabled",
         f"{DMZ}.1.devname": "ppp+"}
STATUSES = ("httpd.status", "sshd.status", "httpd.https.status", "telnetd.status", "snmp.status",
            "discovery.status")


def old_entries(count):
    return {f"{DMZ}.1.except.{i}.{field}": value for i in range(1, count + 1)
            for field, value in (("port", "7"), ("proto", "TCP"), ("status", "enabled"))}


DMZS = [{}, KEPT, {**KEPT, f"{DMZ}.status": "disabled"}, {**KEPT, f"{DMZ}.1.status": "disabled"},
        {**KEPT, f"{DMZ}.1.except.status": "disabled"}, {**KEPT, f"{DMZ}.1.devname": "br0"},
        {**KEPT, **SECOND}, {**KEPT, **PPPOE}, {**KEPT, "netmode": "bridge"},
        {**KEPT, "netconf.1.status": "disabled"},
        *({**KEPT, **old_entries(count)} for count in (1, 7, 11)),
        *({**KEPT, key: state} for key in STATUSES for state in ("enabled", "disabled")),
        *({**KEPT, key: ""} for key in ("httpd.port", "sshd.port", "airview.tcp_port"))]
# (the port of each other service, on and off)
SERVERS = {"httpd.https.status": "enabled", "telnetd.status": "enabled"}
OFF = {"httpd.https.status": "disabled", "telnetd.status": "disabled", "sshd.status": "disabled"}
FIELDS = (("web", "http_port"), ("web", "https_port"), ("ssh", "port"), ("telnet", "port"))
PORTS = ("80", "443", "22", "23", "50841", "53762", "61780", "22:23", "0x16", "+22", "0", "65535",
         "65536", "", " ")
AT_EVERY_SEED = [
    *(("dmz_mgmt_exceptions", [cfg, web]) for cfg in DMZS for web in ("v8", "v6")),
    *(("service_port_problem", [*field, port, cfg]) for field in FIELDS for port in PORTS
      for cfg in (SERVERS, OFF)),
    *(("unms_key_problem", ["wss://uisp.example:443+" + end]) for end in (
        "a" * 31, "a" * 32, "ñ" * 31, "ñ" * 32, "😀" * 15 + "a", "😀" * 16)),
    *(("unms_key_shown", [f"wss://uisp.example/{of}+made-up"])
      for of in ("&amp;", "&amp", "&#64;")),
    *(("unms_state", [{"unms": {"status": 2, "timestamp": time}}]) for time in (0, "-", "", None)),
    ("unms_state", [{"unms": {"status": 2}}]),
    *(("plan_watchdog", [{"on": True, "host": "192.0.2.1", "interval": interval, "delay": 20,
                          "failures": 3, "support": True}]) for interval in (0, "", None)),
    *(("lldp_offered", ["v8", fw, cfg]) for fw in ("v8.5.7", "v8.6", "v8.10.1", "v9.0", "")
      for cfg in ({}, {"discovery.lldp.status": "off"})),
]
for function, arguments in AT_EVERY_SEED:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, arguments in CALLS.items():
    for _ in range(CASES):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
