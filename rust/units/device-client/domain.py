"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-client's exports: the bodies, pages, redirects, addresses and JSON answers that the client
reads from an antenna, made up, with odd values, broken UTF-8 and non-ASCII texts. The JSON texts
hold ints beyond 64 bits, which `_json` gives back whole, as `$int`; no JSON escapes a surrogate
(tests/client.rs holds what the port does with one).

The recording runs apart, as AD-8 asks of a unit whose module can open sockets:

    XDG_DATA_HOME=$(mktemp -d) rust-anything record rust/units/device-client --messages --sandbox

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function)."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))


def pick(*options):
    return rnd.choice(options)


def raw(text):
    return {"$bytes": list(text.encode("utf-8") if isinstance(text, str) else text)}


def scalar():
    return pick(0, 1, -7, 26, 3600, 59, 1.5, -0.0, 1e-7, 2.0, "", "x", "ñandú", "10.0.0.1", True,
                False, None, "3600", " 61 ")


def json_value(depth=0):
    if depth > 3 or rnd.random() < .4:
        return scalar()
    if rnd.random() < .5:
        return [json_value(depth + 1) for _ in range(rnd.randrange(4))]
    keys = ["a", "ñ", "error", "interfaces", "name", "iplocal", "duration", "rd", ""]
    return {pick(*keys): json_value(depth + 1) for _ in range(rnd.randrange(4))}


NUMBERS = ["0", "-0", "-0.0", "1.0", "1e5", "1E400", "-1e309", "1.5e-400", "0.1",
           "1.7976931348623157e308", "5e-324", "18446744073709551615", "9223372036854775808",
           "-9223372036854775809", "123456789012345678901234567890", "NaN", "Infinity",
           "-Infinity", "01", "1.", ".5", "-", "+1", "1e", "1e+", "2.50", "-12"]
TEXTS = ['"\\u00f1\\n\\t\\"\\\\\\/\\b\\f\\r"', '"a\tb"', '"\\x"', '"\\u12"', '"\\u0000"', '"ñ"',
         '"\\u00E9"', '"', '"ok']


def json_text():
    """What an antenna's API answers, written as Python and other encoders write it, or broken."""
    kind = rnd.random()
    if kind < .45:
        text = json.dumps(json_value(), ensure_ascii=pick(True, False), allow_nan=True,
                          indent=pick(None, 1, "\t"), separators=pick(None, (",", ":")))
    elif kind < .7:
        text = pick("[{0}]", "{{\"n\": {0}}}", "{0}", " {0} ", "[{0}, {1}]").format(
            pick(*NUMBERS), pick(*NUMBERS, *TEXTS))
    elif kind < .85:
        text = pick(*TEXTS, '{"a": 1, "a": 2, "b": [1, 2,]}', '{"a" 1}', "{1: 2}", "[1, 2]",
                    '{"a": 1} x', "", "   ", "nul", "tru", "null", "true", "false", "[]", "{}",
                    "\u00a01", "[" * 40 + "]" * 40, "[" * 30 + "1" + "]" * 29, "1" * 4301,
                    '{"rd": ["5745 5745 149 A 20 30.0 128"], "ccode": 724}')
    else:
        text = json.dumps(json_value())
        at = rnd.randrange(len(text) + 1)
        text = text[:at] + pick(",", "]", "}", '"', "\\", "\x00", "ñ", "") + text[at:]
    data = text.encode("utf-8")
    if rnd.random() < .15:
        data = pick(b"\xef\xbb\xbf", b"\xef\xbb\xbf\xef\xbb\xbf", b"\xef\xbb") + data
    if rnd.random() < .1 and data:
        at = rnd.randrange(len(data))
        data = data[:at] + pick(b"\xff", b"\xc3", b"\xe2\x82", b"\x80") + data[at:]
    return raw(data)


HOSTS = ["10.0.0.1", "192.168.1.20", "fe80::1", "2001:db8::20", "::1", "::ffff:1.2.3.4",
         "antena.local", "ñandú", "1:2:3:4:5:6:7:8:9", "fe80::1%eth0", "fe80::1%", "::1/", "",
         "[::1]", "10.0.0.01", "1::2::3", "fe80::1%%a"]


def target():
    host = pick(*HOSTS)
    return pick(host, f"https://{host}", f"http://{host}/", f"{host}:8443", f"a://b://{host}",
                f" {host}", f"{host}//", "https://", "", f"HTTP://{host}")


def location():
    host = pick("10.0.0.1", "[::1]", "[fe80::1%eth0]", "antena", "ñ", "\uff48", "\u2100",
                "a\uff0fb", "[::1", "::1]", "[1.2.3.4]", "[v1.x]", "[vg.x]", "[v1.]", "user@10.0.0.1",
                "[::1]x", "x[::1]")
    port = pick("", ":443", ":80", ":8080", ":0", ":65535", ":65536", ":x", ":", ":٣", ":-1",
                ": 80", ":0443")
    scheme = pick("http://", "https://", "HTTPS://", "//", "ftp://", "1http://", " \x01https://",
                  "ht\ttps://", "", "h\u00e9://")
    return pick(None, "", "/login.cgi", "login.cgi?uri=/", f"{scheme}{host}{port}/index.cgi",
                f"{scheme}{host}{port}", f"{scheme}{host}{port}?a#b", f"{scheme}{host}{port}#x")


def page_text():
    words = ["PPPoE", "conectado", "&amp;", "&nbsp;", "&#241;", "&#x41;", "&ntilde;", "&ntilde",
             "&notit;", "&#128;", "&#0;", "&#1;", "&#xD800;", "&#1114112;", "&bogus;", "&", "<b>",
             "</b>", "\u3000", "\x1c", "\n", "\t", " ", "  ", "ünïcode", "10.0.0.1", "Name:"]
    return "".join(pick(*words) for _ in range(rnd.randrange(1, 9)))


def short_body():
    text = "".join(pick("<p>", "</p>", "<a href='x'>", "<", ">", page_text(), "error", " ", "\r\n")
                   for _ in range(rnd.randrange(12)))
    data = text.encode("utf-8")
    if rnd.random() < .2:
        data += pick(b"\xff\xfe", b"\xc3", b"x" * pick(150, 159, 160, 161, 300))
    return raw(data)


def login_page():
    label = pick("User Name", "Administrator User Name", "Nombre de usuario", "<b>User</b> Name",
                 "Benutzer&shy;name", page_text(), "")
    real = pick("User Name", "Nombre de usuario", label, page_text(), "Administrator User Name")
    colon = pick(":", "", " :", "::")
    before = pick("", " ", ' class="x" ', ' data-', ' x', " ²", " -", "\n")
    attr = pick("id", "id", "ID")
    parts = [pick("<html>", ""), f'<label for="username">{label}{colon}</label>',
             f'<input type="text"{before}{attr}="username" realname="{real}">',
             pick("", "Administrator User Name", '<input id="username">')]
    if rnd.random() < .2:
        parts.reverse()
    if rnd.random() < .15:
        parts = parts[1:]
    return pick("", "\n").join(parts)


def pppoe_v6():
    if rnd.random() < .25:
        return f'<table><tr><td valign="top" colspan="2">{page_text()}</td></tr></table>'
    values = [pick("ppp0", "ppp1", page_text()), pick("10.0.0.2", ""), pick("10.0.0.1", "<b>x</b>"),
              pick("192.0.2.53", ""), pick("192.0.2.54", "01:02:03", "0.0.0.0", "1.2.3.04", "x", ""),
              pick("01:02:03", "1d 02:03:04", page_text())]
    rows = [f'<tr><td class="f">{page_text()}</td>{pick("", " ", chr(10))}<td>{v}</td></tr>'
            for v in values[:rnd.randrange(3, 7)]]
    return "<table>" + "".join(rows) + "</table>"


def pppoe_v8():
    iface = {k: pick(scalar(), "10.0.0.2", "ppp0", "192.0.2.53") for k in
             rnd.sample(["name", "iplocal", "ipremote", "dns1", "dns2", "duration"], rnd.randrange(7))}
    if "iplocal" in iface and rnd.random() < .6:
        iface["iplocal"] = "10.0.0.2"
    return pick(None, "x", [], 3, {"error": pick("PPPoE is not enabled.", "Not connected", "", 0, 5,
                                                 None, [1], {"a": 1}, 1.5)},
                {"interfaces": [iface]}, {"interfaces": [iface, {}]}, {"interfaces": []},
                {"interfaces": [5]}, {"interfaces": "x"}, iface, {"interfaces": [iface], "error": ""})


def public_info():
    info = {}
    if rnd.random() < .6:
        info["setup_data"] = pick({}, {"cc": 724}, {"cc": 724}, True, None, [], "x")
    for key in ("setup_complete", "default_password"):
        if rnd.random() < .6:
            info[key] = pick(True, False, 0, 1, "", "x", None, [], [0], {})
    return info if rnd.random() < .85 else pick(None, [], "x", 0)


CALLS = {
    "_json": lambda: [json_text()],
    "_bracket_ipv6": lambda: [target()],
    "_elsewhere": lambda: [location(), pick("http", "https"), pick(80, 443, 8080, 8443)],
    "_short": lambda: [short_body()] + pick([], [], [pick(160, 10, 0, 1, -3, 5)]),
    "_v6_username_changeable": lambda: [login_page()],
    "parse_pppoe_v8": lambda: [pppoe_v8()],
    "parse_pppoe_v6": lambda: [pppoe_v6()],
    "setup_steps": lambda: [public_info()],
}

for function, arguments in CALLS.items():
    for _ in range(CASES * (3 if function in ("_json", "_elsewhere") else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
