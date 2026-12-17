"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
core-debuglog's exports (AD-36): what `--debug` shows, with a made-up secret in each place where the
module hides one (INV-4), odd names around it and what only looks like one.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). The
original's module can open `debug.log`, so it is recorded with no network, the repository read-only
and the Data folder in a scratch one (AD-8). After a change here, record again; it keeps the
`--messages` of the first time:

    XDG_DATA_HOME=$(mktemp -d) rust-anything record rust/units/core-debuglog --sandbox"""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))

# A call for each kind of secret, and for each odd name beside one: tests/recording.rs looks for
# them.
FORM = "application/x-www-form-urlencoded"
KINDS = [
    ("hide_secrets", "users.1.name=ubnt\nusers.1.password=made-up-1\nwireless.1.ssid=made-up-2"),
    ("hide_secrets", '{"username": "ubnt", "password": "made-up-1", "psk" : 12345678, "n": 1}'),
    ("hide_secrets", "username=ubnt&password=made-up-1&uri=/"),
    ("hide_secrets", "/status.cgi?token=made-up-1&_=5"),
    ("hide_secrets", "ubnt:$1$madeup12$madeupmadeupmadeup1234:0:0"),
    ("_headers", [["Cookie", "AIROS_0418D6AABBCC=madeup1; ok=1"],
                  ["Set-Cookie", "AIROS_0418D6AABBCC=madeup1; Path=/; HttpOnly"]]),
    ("_headers", [["X-CSRF-ID", "madeup1"], ["Accept", "*/*"]]),
    ("_headers", [["Authorization", "Basic madeup1"]]),
    ("_body", "username=ubnt&password=made%2Dup+1&uri=%2F", FORM),
    ("_body", "--xx\r\nname=\"cfgfile\"\r\n\r\nradio.1.status=enabled\r\n--xx--",
     "multipart/form-data; boundary=xx"),
    ("_body", {"$bytes": [31, 139, 8, 0, 0]}, "application/octet-stream"),
]
# In any case, U+017F is an s and U+212A (the Kelvin sign) a k; U+0131 and U+0130, an i only in
# Python.
KINDS += [("hide_secrets", f"{name}=made-up-1") for name in [
    "ñpassword", "ſpass", "ſecret", "to\u212aen", "commUNıTY", "commun\u0130ty", "cfgfıle",
    "pass\u0301word", "\u0301password", "password\u0301", "password\u0345", "password²", "①psk",
    "৴key", "\ua7cekey", "\U00010940key", "key\U000323b0", "\U00011de0key", "😀key"]]

WORDS = ["pass", "password", "pwd", "wpa.psk", "secret", "key", "apikey", "token", "community",
         "new_config", "cfgfile"]
PLAIN = ["ssid", "users.1.name", "netconf.1.ip", "status", "mode", "compass-x", "host", "pas", "ñ",
         ""]
AROUND = ["ñ", "ſ", "²", "①", "٣", "\u0301", "\u0345", "\ua7ce", "\U00010940", "\U000323b0", "😀",
          "\u200b", "/", " ", "\x1c", "\""]
VALUES = ["made-up-1", "x y", "ñandú", "a=b", "", "'q'", "$1$abcdefgh$madeupmadeupmadeup1234",
          "$6$salt$hash/of.nothing", "$5$", "$2y$10$abc", "$3$no$hash", "a&b;c", "%2Bz+%C3%B1%ff",
          "%", "%4", "%%41", "%zz", "%C3ñ%B1", "😀", "\\\"esc\\\"", "\\", "\"", "[1]", "x\x1fy"]
SPACES = ["", "", "", " ", "\t", "\x1c", "\x1f", "\xa0", "\u2003", "\n"]
TYPES = ["", "text/plain", "text/html; charset=utf-8", "application/json", "Application/JSON",
         "application/javascript", "text/xml", "application/xhtml+xml", FORM,
         "application/x-www-form-urlencoded; charset=UTF-8", "multipart/form-data; boundary=xx",
         "Multipart/Form-Data", "application/octet-stream", "image/png", "ñ"]


def pick(*options):
    return rnd.choice(options)


def some(make, most):
    """From one to `most` of what `make` gives."""
    return [make() for _ in range(rnd.randrange(most) + 1)]


def name():
    """The name of a field or a key: most times, a secret's."""
    word = pick(pick(*WORDS), pick(*WORDS), pick(*PLAIN))
    word = pick(word, word, word.upper(), word.title())
    if rnd.random() < 0.15:
        word = word.replace("i", pick("ı", "İ")).replace("s", "ſ").replace("k", "\u212a")
    return (pick("", "", "", "users.1.", "x-", pick(*AROUND)) + word
            + pick("", "", "", ".1", "_2", pick(*AROUND)))


def value():
    return pick(*VALUES)


def line():
    return pick(*SPACES) + name() + pick(*SPACES) + "=" + value()


def lines():
    return pick("\n", "\n", "\n", "\r\n", "\x85").join(some(line, 5))


def data_of_json(depth=0):
    make = pick(value, value, lambda: rnd.randrange(999), lambda: pick(True, None, 1.5),
                lambda: [value()] if depth else {name(): data_of_json(1)})
    return make()


def json_text():
    """What a device answers, whole or cut."""
    text = json.dumps({name(): data_of_json() for _ in range(rnd.randrange(1, 5))},
                      ensure_ascii=pick(True, False), indent=pick(None, None, 1))
    return pick(text, text, text[:rnd.randrange(len(text) + 1)], text.replace(": ", " \x1f: \n"))


def form():
    return "&".join(some(lambda: pick(name() + pick("=", "=", "=", "") + value().replace(" ", "+"),
                                      ""), 5))


def url():
    return pick("/status.cgi", "http://192.0.2.1/x.cgi", "") + pick("?", "?", "") + form()


def long_text():
    """A text about as long as what is shown of one."""
    return "x" * pick(590, 599, 600, 601) + pick("", "\n" + line(), "ñ😀")


def text():
    return pick(lines, lines, json_text, json_text, form, url, long_text,
                lambda: value() * rnd.randrange(1, 60))()


def data():
    """A body: a text or bytes, also broken UTF-8, binary data and nothing."""
    content = text()
    raw = content.encode("utf-8")
    junk = bytes(rnd.randrange(256) for _ in range(rnd.randrange(5)))
    broken = raw[:rnd.randrange(len(raw) + 1)] + junk + raw[:20]
    control = raw + b"x" * pick(0, 2040, 2048) + bytes([pick(0, 8, 9, 13, 14, 31, 127)])
    return pick(content, {"$bytes": list(raw)}, {"$bytes": list(raw)}, {"$bytes": list(broken)},
                {"$bytes": list(control)}, pick(None, "", {"$bytes": []}))


def cookies():
    return "; ".join(some(lambda: pick(
        "AIROS_0418D6AABBCC=madeup1", "ok=1", "Path=/", "path=/x", "Max-Age=5", "SameSite=Lax",
        "Expires=Thu, 01 Jan 2026 00:00:00 GMT", "Domain=x", "HttpOnly", "ñ=ñ", "a=b=c", "=x", "",
        " x = y ", "\x1cpath=/", "p\u0430th=/"), 5))


def header():
    pair = pick([pick("Cookie", "Set-Cookie", "cookie", "SET-COOKIE"), cookies()],
                [pick("Cookie", "Set-Cookie", "cooKie"), cookies()],
                [pick("X-CSRF-ID", "x-csrf-id", "Authorization", "authorization"), value()],
                [pick("Content-Type", "Host", "X-Ñ", "X-CSRF-ID2", ""), value()])
    return pick(pair, {"$tuple": pair})


CALLS = {
    "hide_secrets": lambda: [text()],
    "_headers": lambda: [[header() for _ in range(rnd.randrange(5))]],
    "_body": lambda: [data(), pick(FORM, *TYPES)],
}

for function, *arguments in KINDS:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, arguments in CALLS.items():
    for _ in range(CASES * (2 if function == "hide_secrets" else 1)):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
