"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
core-validation's exports (AD-36): the keys that the program validates, and values typed by a
user, with odd ones and non-ASCII texts.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again; it keeps the `--messages` of the first time:

    sh rust/unit.sh core-validation record

`QuickSetting` does not cross: tests/quick.rs compares it with the Python's."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

KEYS = ["netconf.N.netmask", "dhcpc.N.fallback_netmask", "ppp.N.fallback_netmask",
        "dhcpd.N.netmask", "route.N.netmask", "route6.N.netmask", "netconf.N.ip",
        "route.N.gateway", "resolv.nameserver.N.ip", "dhcpc.N.fallback", "dhcpd.N.start",
        "dhcpd.N.end", "ppp.N.fallback", "httpd.port", "httpd.https.port", "sshd.port",
        "telnetd.port", "snmp.port", "wireless.N.ssid", "aaa.N.ssid", "aaa.N.wpa.psk", "x.psk",
        "radio.1.txpower", "radio.2.txpower", "radio.1.antenna.gain", "radio.1.cable.loss",
        "snmp.status", "system.date", "ñ", ""]
INDICES = ["1", "2", "10", "x", "٣", ""]
TEXTS = ["", "a", "ñandú123", "with space", "tab\there", "line\nbreak", "cr\r", "enabled",
         "disabled", "Enabled", "~ !", "\x7f", "\x1f", "é", "😀", "0aF" * 21 + "b", "f" * 64,
         "F" * 64, "g" * 64, "f" * 63, "f" * 65]
NUMBERS = ["0", "1", "5", "-5", "+5", "05", "007", "32", "33", "40", "41", "128", "129", "65535",
           "65536", "99999999999999999999", "1" * 4301, "٣", "٣٢", "４０", "²", "", "1.0", " 7",
           "7 ", "1e3", "0x10", "1_0", "-0"]


def pick(*options):
    return rnd.choice(options)


def octet():
    return str(pick(0, 1, 10, 192, 254, 255, 256, rnd.randrange(256)))


def address():
    return pick(".".join(octet() for _ in range(4)), "192.0.2.1", "0.0.0.0", "255.255.255.255",
                "01.2.3.4", "1.2.3", "1.2.3.4.5", " 1.2.3.4", "1.2.3.4\n", "1.2.3.4 ", "٣.2.3.4",
                "1.2.3.04", "1..3.4", "1.2.3.4/24", "1.2.3.-4", "1.2.3.+4", "１.2.3.4",
                "0x1.2.3.4", "1.2.3.1000", "::1", "")


def netmask():
    ones = rnd.randrange(33)
    bits = (0xFFFFFFFF << (32 - ones)) & 0xFFFFFFFF
    bits = pick(bits, bits, bits, bits ^ 0xFFFFFFFF, bits ^ 256, bits | 1)
    return ".".join(str(bits >> shift & 255) for shift in (24, 16, 8, 0))


def text():
    return pick(*TEXTS) * pick(1, 1, 1, 2, 9, 40)


def value():
    return pick(address, netmask, netmask, lambda: pick(*NUMBERS), lambda: pick(*NUMBERS),
                text, text)()


def key():
    return pick(*KEYS).replace("N", pick(*INDICES)) + pick("", "", "", "", "", "\n", ".x", " ")


# `int()` refuses more than 4,300 digits, and so does the original.
LONG = [("validate_value", ["httpd.port", "1" * 4301, None]),
        ("validate_value", ["route6.1.netmask", "9" * 4301, None])]
CALLS = {
    "_v_hostname": lambda: [value()],
    "_v_ssid": lambda: [value()],
    "_is_netmask": lambda: [pick(netmask, netmask, address, value)()],
    "validate_value": lambda: [key(), value(), pick(None, None, "enabled", "disabled", "5", "-1",
                                                    "1.5", "٣", value())],
}

for function, arguments in LONG:
    print(json.dumps({"fn": function, "args": arguments}))
for function, arguments in CALLS.items():
    for _ in range(CASES * (3 if function == "validate_value" else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
