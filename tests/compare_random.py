#!/usr/bin/env python3
"""Compare the Python program and the Rust one on random antennas, webs and command lines
(E02-REQ-68 to 70): what nobody thought of writing as a case.

usage: python3 tests/compare_random.py [--rust COMMAND]... [--kind KIND] [--seed N] [--count N]

A seed is a case, the same at every run: a command line, and what there is around it. Of each KIND
there are as many as KINDS says, from 0 on; --seed is the first one, and --count how many:
- web: the active search of 127.0.0.0/29, with webs of airOS 8 and 6 and others, over HTTP and over
  HTTPS, that redirect, refuse, cut their answer or speak no HTTP;
- udp: Ubiquiti discovery, with datagrams that are right, odd, cut or of another protocol;
- both: the two searches together;
- cli: a command line, most of them wrong, where webs hear what they are asked and give no answer.
  Some have the interface's options too, which a search checks and ignores.

Both programs run one after the other, against the same things, in a network namespace of the
seed's own (unshare -rn), with only 127.0.0.0/8: nothing leaves this computer (INV-3). What they
give must be the same: the exit code, both outputs, the entries of debug.log, which many threads
write, in any order, and all that each web and each antenna was sent, in order (equal datagrams in a
row count as one: how many leave depends on the time). Of a cli seed, only what is sent over TCP:
how many addresses of a range get a datagram in a --timeout 1e-3 depends on the time, and the udp
and both kinds compare datagrams. May differ the times, the version of the program and the folder
that each one has for its data and, between the Python and the Rust, what docs/design.md lists
(Where the Rust program differs from the Python one), which is:
- in debug.log, the words of a request that failed, as compare_programs.py has them (WORDS);
- the usage that argparse writes above what is wrong in a command line;
- what is said of a command line that both refuse. Both must end with 2, with nothing on standard
  output and nothing sent, and the Rust's error must be that of the first thing wrong in the line's
  order: the one that the Python's parser gives for the shortest start of the line that it refuses,
  in the language of the whole line, once put in the Rust's words (rust_words).

The command lines leave out what the two do not do alike, which that list has too: -hx, a host in
full-width digits, an argument such as -5 or -.5 that is no option's value, a shortened option
(--disc, and --=x, which shortens them all), a -- that an option separates from the DEVICE before
it, and a -- before --discover, which then asks for the screens, that the Rust does not have yet.
Each one has a --listen, or one for every network would take the 65 s that it listens by default.

The Rust program is rust/'s debug build, or AIROS_TUI_BIN, and must be today's code (_binary.py).
--rust COMMAND runs that in its place, from the repository's root. Twice, it runs one in each place,
for two builds of the Rust program: then nothing passes but the times, the version and the folder.

Exit code: 0, no difference; 1, a seed differs: each one is told, with its command line, both values
and how to run it again; 2, a seed could not be run or, with none that differs, the searches over
HTTP, over HTTPS, by datagrams or by both listed no antenna, so that they prove nothing (also a run
of one seed that has none of them), a binary is old or is not there, or unshare, ip or openssl is
missing or not allowed. A seed that could not be run goes before one that differs.
"""
from __future__ import annotations

import argparse
import contextlib
import json
import os
import random
import re
import shlex
import socket
import ssl
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple

import _apart
import _binary
import tls_front
from _apart import DISCOVERY, PATIENCE, PYTHON_TUI, RUST_TUI
from compare_programs import entries, LOG, TIMES, USAGE

KINDS = {"web": 60, "udp": 30, "both": 30, "cli": 150}      # the seeds of each, in CI
SHOWN = 3000                          # characters of each value that is told
NET = "127.0.0.0/29"                  # where the antennas and the webs are


class Case(NamedTuple):
    args: list[str]                   # of both programs
    env: dict[str, str]
    webs: dict[tuple[str, int], tuple[bool, dict[str, bytes]]]
    # (ip, port): whether it speaks TLS, and what it answers to each path
    antennas: dict[str, list[bytes]]  # the datagrams that each address answers a query with


# -- a seed's texts ------------------------------------------------------------------------------

TEXTS = ["AP-North", "Torre Ñandú", "", "a" * 40, "漢字の塔", "x\x1b[31mred\x07", "l1\nl2\tl3",
         "e\u0301a", "\u202eabc", "😀 tower", "  pad  ", "\x85\xa0z", "null", "\u00ad-", "ﬁ", "\x7f",
         "A|B\\", "0"]
FIRMWARES = ["WA.ar934x.v8.7.19.48279.231214.1024", "XC.qca955x.v8.7.4.45112",
             "XW.ar934x.v6.3.14.33330", "XM.ar7240.v6.1.7", "TI.v6.0.4", "2XC.qca955x.V8.7.17",
             "wa.v8.5", "UNMS.v1.2.3", "v8.7.19", "WA.v8", "XW.ar934x.v6.3.14-cs.33330", ""]


def text(r: random.Random) -> str:
    return r.choice(TEXTS) if r.random() < .6 else "".join(
        chr(r.choice([r.randrange(32, 127), r.randrange(0xa1, 0x250), r.randrange(0x4e00, 0x4f00)]))
        for _ in range(r.randrange(1, 14)))


# -- its antennas, in Ubiquiti discovery -----------------------------------------------------------

def packet(r: random.Random, macs: list[bytes], ip: str) -> bytes:
    """An answer of the antenna at that address, right or not."""
    fields, mac = [], r.choice(macs)
    for kind in r.sample([1, 2, 2, 3, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x14, 0x10, 0x18],
                         r.randrange(5, 13)):
        if kind == 1:
            value = mac if r.random() < .93 else r.randbytes(5)
        elif kind == 2:
            own = r.choice([ip, ip, "0.0.0.0", "169.254.1.2", f"10.0.0.{r.randrange(256)}",
                            "192.168.1.20"])
            value = r.choice([mac, mac, r.choice(macs)]) + socket.inet_aton(own)
        elif kind == 3:
            value = r.choice(FIRMWARES[:7] if r.random() < .8 else FIRMWARES).encode()
        elif kind == 0x0a:
            value = r.choice([0, 59, 86400, 2**32 - 1, r.randrange(2**31)]).to_bytes(4, "big")
        elif kind == 0x0e:
            value = bytes([r.randrange(5)])
        elif kind in (0x10, 0x18):
            value = r.randbytes(r.randrange(6))
        else:
            value = text(r).encode()
            if r.random() < .1:
                value += r.choice([b"\xff\xfe", b"\xc3", b"\x00\x00", b"\xed\xa0\x80"])
        fields.append(bytes([kind]) + len(value).to_bytes(2, "big") + value)
    body = b"".join(fields)
    if r.random() < .08:
        body = body[:r.randrange(len(body) + 1)]
    if r.random() < .05:
        body += r.randbytes(4)
    return (bytes([1, r.choice([0, 0, 0, 0, 6, 1])]) + (len(body) & 0xffff).to_bytes(2, "big")
            + body)


def antennas(r: random.Random) -> dict[str, list[bytes]]:
    macs = [bytes.fromhex("68d79a98fb") + bytes([n]) for n in range(r.randrange(1, 6))]
    return {f"127.0.0.{n}": [packet(r, macs, f"127.0.0.{n}")
                             for _ in range(r.choice([1, 1, 1, 2, 3]))]
            for n in r.sample(range(1, 7), r.randrange(1, 7))}


# -- its webs --------------------------------------------------------------------------------------

def public_info(r: random.Random) -> bytes:
    """What airOS 8 says before any login, right or not."""
    info = {}
    if r.random() < .85:
        info["product_name"] = r.choice([
            text(r), "LiteBeam 5AC", "NanoStation 5AC", "NanoStation 5AC", None, 7, 1.5, True,
            False, ["a", 1], {"b": None}, 10**20, -0.0, 1e22])
    for key in ("first_login", "firstLogin", "first_setup", "is_default", "default_password",
                "setup", "factory", "country", "eula", "current_country", "ui_lang", "steps",
                "supported_languages", "default_login", "is_configured", "default_credentials",
                "change_password", "unlock_password", "countries", "setup_data", "setup_complete"):
        if r.random() < .3 or key.startswith("setup_") and r.random() < .4:
            info[key] = r.choice([True, False, 0, 1, "", "1", "true", None, [], {}, "x", [1]])
    said, how = json.dumps(info, ensure_ascii=r.random() < .5), r.random()
    if how < .04:
        said = said[:-1]
    elif how < .08:
        said = " \r\n" + said + "\n"
    elif how < .10:
        said = "\ufeff" + said
    elif how < .12:
        said = said.replace("}", ', "n": NaN, "i": -Infinity}', 1)
    elif how < .14:
        said = said[:-1] + ', "product_name": "Twice"}' if len(said) > 2 else said
    elif how < .16:
        said = "[" + said + "]"
    raw = said.encode("utf-8", "surrogatepass")
    return raw.replace("ñ".encode(), b"\xf1") if r.random() < .1 else raw


def in_chunks(r: random.Random, body: bytes) -> bytes:
    size = r.randrange(1, 40)
    pieces = [body[i:i + size] for i in range(0, min(len(body), 2000), size)]
    return (b"".join(f"{len(piece):x}{r.choice(['', ';e=1', ' '])}\r\n".encode() + piece + b"\r\n"
                     for piece in pieces)
            + r.choice([b"0\r\n\r\n"] * 4 + [b"", b"0\r\nT: 1\r\n\r\n", b"zz\r\n"]))


def reply(r: random.Random, ip: str, path: str) -> bytes:
    """All that the web of that address answers to a path."""
    public = path == "/api/info/public"
    status = r.choice([200] * (9 if public else 3) + [
        301, 302, 302, 303, 307, 308, 401, 403, 404, 404, 500, 204, 304, 999])
    reason = r.choice([" OK", " Found", "", " ", " Ünicode"])
    version = r.choice(["HTTP/1.1"] * 8 + ["HTTP/1.0", "HTTP/1.1 ", "HTTP/2", "http/1.1",
                                           "HTTP/0.9"])
    body = public_info(r) if public and r.random() < .85 else r.choice(
        [b"", b"<html>login</html>", text(r).encode(), r.randbytes(20), b"x" * 70000])
    heads = []
    mac = r.choice(["68D79A98FBFF", "68d79a98fbff", "0027220000AA", "68D79A98FBF", "68D79A98FBFFA",
                    "SESSIONID"])
    if r.random() < (.1 if public else .5):
        heads.append(r.choice(["Set-Cookie", "set-cookie", "SET-COOKIE"]) + ": "
                     + r.choice(["", "a=b; "])
                     + f"AIROS_{mac}={r.randrange(16**8):08x}; Path=/; Version=1")
    if r.random() < .15:
        heads.append("Set-Cookie: ui_language=en_US; Path=/")
    if status in (301, 302, 303, 307, 308) or r.random() < .08:
        port = r.choice(["", ":443", ":8443", ":8080", ":80", ":0", ":x", ":99999"])
        own = f"https://{ip}{port}/"
        heads.append("Location: " + r.choice([
            own, own, own, f"http://{ip}{port}/", "/login.cgi", "/cookiechecker?uri=/",
            f"//{ip}{port}/", "https:///x", f"HTTPS://{ip}/", "https://[::1", "https://other/",
            f"https://u:p@{ip}{port}/", f" https://{ip}/ ", "", "https:", f"{own}ñ"]))
    for _ in range(r.randrange(3)):
        heads.append(r.choice(
            ["Server: lighttpd/1.4.54", "X-A: b", "X-Ñ: ü", "X-Fold: a\r\n  b", "Date: x",
             "X-Empty:", ": noname", "NoColon", "X-Sp : 1", "Connection: keep-alive"]
            if r.random() < .5 else ["Server: lighttpd/1.4.54", "X-A: b", "X-Empty:"]))
    how = r.random()
    if how < .6:
        heads.append(f"Content-Length: {len(body)}")
    elif how < .68:
        body = in_chunks(r, body)
        heads.append(r.choice(["Transfer-Encoding: chunked", "transfer-encoding: Chunked"]))
    elif how < .74:
        length = r.choice([max(0, len(body) - 3), len(body) + 5, "+3", "-1", "x", " 4 ", "1_0", "٣",
                           "", "007"])
        heads.append(f"Content-Length: {length}")
    end = r.choice(["\r\n"] * 12 + ["\n"])
    raw = (f"{version} {status}{reason}{end}" + "".join(head + end for head in heads)
           + end).encode("latin-1", "replace")
    if r.random() < .15:
        raw = raw.decode("latin-1").encode("utf-8")
    how = r.random()
    if how < .02:
        return b""
    if how < .05:
        return r.choice([b"SSH-2.0-dropbear\r\n", b"\x15\x03\x01\x00\x02\x02\x46", b"HTTP/1.1 200",
                         b"\r\n\r\n", r.randbytes(30)])
    if how < .07:
        raw = b"HTTP/1.1 100 Continue\r\n\r\n" + raw
    return raw + body


def webs(r: random.Random) -> dict[tuple[str, int], tuple[bool, dict[str, bytes]]]:
    out = {}
    for n in r.sample(range(1, 7), r.randrange(1, 7)):
        ip = f"127.0.0.{n}"
        for port in r.sample([80, 443, 8080, 8443], r.randrange(1, 4)):
            tls = str(port).endswith("443") and r.random() < .75 or r.random() < .05
            out[ip, port] = tls, {path: reply(r, ip, path) for path in ("/api/info/public", "/")}
    return out


# -- its command line ------------------------------------------------------------------------------

SEARCHES = ("--discover", "--active-scan")
VALUED = ("--timeout", "--listen", "--target", "--ports", "--lang", "-u", "--user", "--wait")
# (nothing here waits: whoever is asked, nobody answers)
SECONDS = ["0", "1e-3", "-0", "nan", "0_0", "+0", ".0", "0.", "0x1", "", "-", "-1", "-.5", "a b",
           "-a b", "0,5", " 0 ", "\u0660", "\uff10", "1__0", "_1", "-inf", "-nan", "0e", "--", "-x",
           "\u00a00", "0\n", "-\u0663", "- 1"]
PORTS = ["443", "80,", ",", "", " 80 , 81 ", "\u0663\u0660", "1_0", "+80", "-80", "65536", "65535",
         "0080", "80;81", "80,80", "1,,2", "80\n", "443,x", "99999999999999999999", "80 81",
         "-80,1", "8e1"]
TARGETS = ["127.0.0.9", "127.0.0.9/32", "127.0.0.9/255.255.255.255", "http://127.0.0.9:1/x",
           "127.0.0.09", "127.1", "localhost", "127.0.0.8/30", " 127.0.0.9 ", "", "0.0.0.0",
           "255.255.255.255", "127.0.0.9,127.0.0.8", "[::1]", "::1", "127.0.0.9/0", "1.2.3.4/33",
           "127.0.0.8/29 ", "127.0.0.8 / 30", "http://", "https://127.0.0.9", "user@127.0.0.9",
           "127.0.0.9:99999", "127.0.0.9:0", "127.0.0.9:", "127.0.0.9/0.0.0.3", "127.0.0.9/-1",
           "127.0.0.9/a", "127.0.0.9/30/1", "0x7f.0.0.9", "10.0.0.0/8", "10.0.0.0/21",
           "127.0.0.9#a", "127.0.0.9?b", "//127.0.0.9", "http:127.0.0.9", "127.0.0.9\\x", "1",
           "127.0.0.9 /32", "http://[::1]/", "ftp://127.0.0.9"]
# Where the right ones of those send a search: webs in the clear that hear it, and give no answer
HEARD = {(f"127.0.0.{n}", port): (False, {}) for n in (1, *range(8, 16))
         for port in (1, 2, 80, 81, 443, 65535)}
LANGUAGES = ["es", "en", "", "fr", "ES", "es_AR", "-", "e"]
# The interface's options, which a search takes and ignores (E03-REQ-97.4)
USERS = ["ubnt", "", "a b", "-5", "-", "-a b", "=x", "A=B", "--", "-x", "\u00f1and\u00fa", "\n"]
WAITS = ["0", "120", "121", "-1", "1_0", " 7 ", "+5", "5.0", "x", "", "\u0663", "-0", "--", "-x",
         "1__0", "0x1", "\uff15", "120\n", "- 1"]
PROTOCOLS = [["--http"], ["--https"], ["--http", "--https"], ["--https", "--http"],
             ["--http", "--http"]]
ODD = ["-z", "--nope", "--nope=1", "-h=x", "--", "-", "--discover=", "--json=", "---",
       "--https=1"]


def line(r: random.Random) -> tuple[list[str], dict[str, str]]:
    """A command line, and the languages that its environment asks for."""
    def option(name: str, values: list[str]) -> list[str]:
        value = r.choice(values)
        return [f"{name}={value}"] if r.random() < .5 else [name, value]
    parts = [["--discover"]] if r.random() < .7 else [["--active-scan"]]
    if r.random() < .25:
        parts.append(["--active-scan"])
    parts.append(option("--timeout", SECONDS) if r.random() < .35 else ["--timeout", "0"])
    parts.append(option("--listen", SECONDS) if r.random() < .25 else ["--listen", "0"])
    if r.random() < .8:
        parts.append(option("--target", TARGETS) if r.random() < .6 else [r.choice(TARGETS)])
    else:
        parts.append(["--target", "127.0.0.9"])
    if r.random() < .3:
        parts.append(option("--ports", PORTS))
    if r.random() < .3:
        parts.append(option("--lang", LANGUAGES))
    if r.random() < .25:
        user = r.choice(USERS)
        parts.append(r.choice([["-u", user], [f"-u{user or '='}"], [f"-u={user}"],
                               ["--user", user], [f"--user={user}"]]))
    if r.random() < .25:
        parts.append(option("--wait", WAITS))
    if r.random() < .25:
        parts += [[protocol] for protocol in r.choice(PROTOCOLS)]
    for more, how_often in ((["--json"], .3), (["--debug"], .15), ([r.choice(TARGETS)], .07),
                            (["--"], .06), (["--json=1"], .02), ([r.choice(ODD)], .08)):
        if r.random() < how_often:
            parts.append(more)
    r.shuffle(parts)
    first = next(part for part in parts if part[0] in SEARCHES)
    if ["--"] in parts and parts.index(["--"]) < parts.index(first):
        parts.remove(first)
        parts.insert(0, first)
    while ["--"] in parts and any(part[0] == "-" or part[0][:1] != "-" for part in
                                  parts[:max(0, parts.index(["--"]) - 1)]):
        parts.remove(["--"])
    env = {} if r.random() < .6 else {
        "AIROS_LANG": r.choice(["es", "es_AR.UTF-8", "", "fr", "EN"]),
        "LC_ALL": r.choice(["", "es_AR.UTF-8", "C", "en_US.UTF-8"]),
        "LANG": r.choice(["", "es_ES", "C.UTF-8", "español"]),
        "LC_MESSAGES": r.choice(["", "es"])}
    return [arg for part in parts for arg in part], env


def case_of(kind: str, seed: int) -> Case:
    r = random.Random(f"{kind}-{seed}")
    if kind == "cli":
        return Case(*line(r), HEARD, {})
    env = {"AIROS_LANG": "es"} if r.random() < .3 else {}
    more = [option for option in ("--json", "--debug") if r.random() < .5]
    its_webs = webs(r) if kind in ("web", "both") else {}
    its_antennas = antennas(r) if kind in ("udp", "both") else {}
    # (datagrams have 5 s, as every other wait has at least: a busy computer loses none)
    if kind == "web":
        ports = r.sample(["80", "443", "8080", "8443"], r.randrange(1, 5))
        args = ["--active-scan", "--target", NET, "--timeout", "0", "--ports", ",".join(ports)]
    elif kind == "udp":
        args = ["--discover", "--target", r.choice([NET, NET, "127.0.0.1"]), "--timeout", "5"]
    else:
        args = [*SEARCHES, "--target", NET, "--timeout", "5", "--ports",
                r.choice(["80", "80,443", "8443,8080"])]
    return Case([*args, *more], env, its_webs, its_antennas)


# -- inside its namespace --------------------------------------------------------------------------

def serve_web(at: tuple[str, int], ctx: ssl.SSLContext | None, replies: dict[str, bytes],
              came: list[tuple[str, str]]) -> None:
    """A web, over TLS with a context; with no replies, it answers nothing. Each request goes to
    `came`, with where it came, before its answer; what comes in the clear to one over TLS, or over
    TLS to one in the clear, too."""
    server, where = socket.create_server(at, backlog=64), f"{at[0]}:{at[1]}"

    def one(client: socket.socket) -> None:
        with contextlib.suppress(OSError), contextlib.closing(client):     # (who goes away before)
            client.settimeout(PATIENCE)
            is_tls = client.recv(1, socket.MSG_PEEK) == b"\x16"
            if is_tls and not ctx:
                client.recv(65536)
                came.append((where, "(TLS)"))
                if replies:
                    client.sendall(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n")
                return
            web = ctx.wrap_socket(client, server_side=True) if is_tls else client
            asked = b""
            while b"\r\n\r\n" not in asked:
                more = web.recv(65536)
                if not more:
                    break
                asked += more
            if not asked:
                return                                      # (a connection that asked nothing)
            came.append((where, asked.decode("latin-1")))
            if ctx and not is_tls:
                return
            path = asked.split(b" ")[1].decode("latin-1") if asked.count(b" ") > 1 else ""
            web.sendall(replies.get(path, b""))
            if is_tls:
                web.unwrap()
            else:
                web.shutdown(socket.SHUT_WR)
                while web.recv(4096):
                    pass

    def accept() -> None:
        while True:
            threading.Thread(target=one, args=(server.accept()[0],), daemon=True).start()
    threading.Thread(target=accept, daemon=True).start()


def serve_antenna(ip: str, replies: list[bytes], came: list[tuple[str, str]]) -> None:
    """An antenna's discovery: what it is sent goes to `came`."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind((ip, DISCOVERY))

    def hear() -> None:
        while True:
            query, peer = s.recvfrom(2048)
            came.append((f"{ip}:{DISCOVERY}", query.hex()))
            for data in replies:
                s.sendto(data, peer)
    threading.Thread(target=hear, daemon=True).start()


def left() -> int:
    """The connections and the datagrams that have left so far in this namespace."""
    with open("/proc/net/snmp", encoding="ascii") as f:
        lines = [row.split() for row in f]
    counts = {name[0] + what: int(n) for name, values in zip(lines[::2], lines[1::2])
              for what, n in zip(name[1:], values[1:])}
    return counts["Tcp:ActiveOpens"] + counts["Udp:OutDatagrams"]


def sent(came: list[tuple[str, str]]) -> dict[str, list[str]]:
    """What came to each place, in order, with no version and equal datagrams in a row as one."""
    places = {}
    for where, what in came:
        there = places.setdefault(where, [])
        if not (where.endswith(f":{DISCOVERY}") and there[-1:] == [what]):
            there.append(re.sub(r"(?<=User-Agent: airos-tui/)\S+", "(version)", what))
    return dict(sorted(places.items()))


def inside(folder: str, asks: dict, _command: list[str]) -> dict:
    """Runs both programs in this namespace, one after the other, with the seed's webs and antennas:
    what came of each one. Where both refuse the command line, also the first thing wrong in it."""
    case, came = case_of(asks["kind"], asks["seed"]), []
    for at, (tls, replies) in case.webs.items():
        ctx = None
        if tls:
            ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            ctx.load_cert_chain(*(os.path.join(asks["certificate"], name)
                                  for name in ("front.pem", "front.key")))
        serve_web(at, ctx, replies, came)
    for ip, replies in case.antennas.items():
        serve_antenna(ip, replies, came)
    results = []
    for n, program in enumerate(asks["programs"]):
        data, before = os.path.join(folder, str(n)), left()
        os.mkdir(data)
        came.clear()
        result = _apart.finish(_apart.start([*program, *case.args], data, case.env), data)
        log, path = "", os.path.join(data, "airos-tui", "debug.log")
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                log = entries(f.read(), TIMES if asks["strict"] else LOG)
        results.append({**result, "log": sorted(re.split(r"^(?=\(time\) )", log, flags=re.M)),
                        "sent": sent(came), "left": left() - before})
    first = first_wrong(case, folder) if not asks["strict"] and refused(*results) else None
    return {"results": results, "first": first}


# What says, as JSON, which of those starts of a line the Python's parser refuses first, and what it
# says of it, with nothing after it: no search, no screens and no debug log. The language is that of
# the whole line, the first argument.
PARSER = """import contextlib, io, json, sys
from airos_tui import cli
whole, starts = map(json.loads, sys.argv[1:])
language = cli.detect_language(cli._lang_arg(whole))
cli.detect_language = lambda *_: language
cli.cli_discover = cli._run = lambda args: 0
cli.start_debug = lambda: None
for start in starts:
    err = io.StringIO()
    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
        with contextlib.suppress(SystemExit):
            cli.main(start)
    if err.getvalue():
        break
print(json.dumps([start, err.getvalue()]))
"""


def first_wrong(case: Case, folder: str) -> tuple[list[str], str]:
    """The shortest start of a wrong line that the Python's parser refuses, and what it says."""
    command = [sys.executable, "-c", PARSER, json.dumps(case.args), json.dumps(starts(case.args))]
    r = _apart.finish(_apart.start(command, folder, case.env), folder)
    if r["code"] != 0:
        raise _apart.Failed(f"the Python's parser, by starts: {r['err'].strip()[-2000:]}")
    return json.loads(r["out"])


# -- what is a difference --------------------------------------------------------------------------

FIELDS = {"code": "the exit code", "out": "standard output", "err": "standard error",
          "log": "debug.log", "sent": "what was sent"}


def starts(args: list[str]) -> list[list[str]]:
    """The starts of a line, from the shortest to the whole of it; an option goes with its value."""
    found, i = [], 0
    while i < len(args):
        i += 2 if args[i] in VALUED and i + 1 < len(args) and "--" not in args[:i] else 1
        found.append(args[:i])
    return found


def rust_words(error: str, args: list[str]) -> str:
    """What the Rust says where the Python's parser says that of a line, without its usage (a flag
    with a value is one more unknown argument; an unknown option goes without its value; and
    --lang's choices have no quotes, nor a "maybe you meant" before them)."""
    error = USAGE.sub("", error)
    options = args[:args.index("--")] if "--" in args else args
    flag = re.search(r"argument(o?) (\S+): ignored explicit argument ", error)
    if flag:
        what = next(arg for arg in options if arg.partition("=")[0] in flag[2].split("/")
                    and "=" in arg)
        unknown = "argumentos no reconocidos" if flag[1] else "unrecognized arguments"
        return f"airos-tui: error: {unknown}: {what}\n"
    for arg in options:
        if arg.startswith("--") and error.endswith(f": {arg}\n"):
            return error.replace(f": {arg}\n", f": {arg.partition('=')[0]}\n")
    return re.sub(r"( --lang: .*?)(?:, maybe you meant '\w+'\?)? \((choose from|elige entre) "
                  r"'en', 'es'\)$", r"\1 (\2 en, es)", error, flags=re.M)


def refused(theirs: dict, ours: dict) -> bool:
    """Whether both refuse the command line, the Python's parser and the Rust, and do no more."""
    return bool(USAGE.match(theirs["err"])) and all(
        r["code"] == 2 and not r["out"] and not r["left"] for r in (theirs, ours))


def difference(theirs: dict, ours: dict, first: tuple[list[str], str] | None, strict: bool,
               names: tuple[str, str]) -> str | None:
    """What differs between the results of both programs, with both values. `first` is what
    first_wrong says of a line that both refuse. `strict`: they are two builds of the same one, so
    that nothing passes. A line that the Python's parser refuses sends nothing, wherever it was."""
    left_too = {"left": "what left"} if USAGE.match(theirs["err"]) else {}
    if first and refused(theirs, ours):
        start, error = first
        theirs = {**theirs, "err": rust_words(error, start)}
        names = f"{names[0]}, of {start} alone", names[1]
    elif not strict:
        theirs = {**theirs, "err": USAGE.sub("", theirs["err"])}
    said = []
    for field, name in {**FIELDS, **left_too}.items():
        values = theirs[field], ours[field]
        if values[0] != values[1]:
            said.append(f"{name}:" + "".join(f"\n  {who}: {repr(value)[:SHOWN]}" for who, value
                                             in zip(names, where_unlike(*values))))
    return "\n".join(said) or None


def where_unlike(a, b):
    """The parts of two values that are not the same: of two lists, what only one has; of two dicts,
    the keys where they differ; of two texts, from the first line that differs on."""
    if isinstance(a, dict):
        return ({k: v for k, v in x.items() if y.get(k) != v} for x, y in ((a, b), (b, a)))
    if isinstance(a, list):
        return ([v for v in x if v not in y] or x for x, y in ((a, b), (b, a)))
    if isinstance(a, str) and isinstance(b, str):
        same = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        same = a.rfind("\n", 0, same) + 1
        return a[same:], b[same:]
    return a, b


def listed(kind: str, result: dict) -> dict[str, int]:
    """How many antennas a search listed, by how it found them: what a kind is there to prove."""
    ways = {"web": ["over HTTP", "over HTTPS"], "udp": ["by datagrams"],
            "both": ["by both together"], "cli": []}[kind]
    if not ways or result["code"] != 0:
        return dict.fromkeys(ways, 0)
    out = result["out"]
    if out.startswith("["):
        found = [(device["web"] or {"url": ""})["url"] for device in json.loads(out)]
    else:
        found = [row.rpartition(" web ")[2] for row in out.split("\n")[1:-1]]
    if kind != "web":
        return {ways[0]: len(found)}
    https = sum(how.startswith("https:") for how in found)
    return dict(zip(ways, (len(found) - https, https)))


# -- outside ---------------------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description="Compare the Python program and the Rust one on "
                                             "random antennas, webs and command lines.")
    ap.add_argument("--rust", action="append", default=[], metavar="COMMAND",
                    help="what runs in the Rust program's place; twice, what runs in each place: "
                         "two builds of the Rust program, with no difference let pass")
    ap.add_argument("--kind", choices=KINDS, help="only the seeds of this kind")
    ap.add_argument("--seed", type=int, default=0, metavar="N", help="the first seed of each kind")
    ap.add_argument("--count", type=int, metavar="N",
                    help="how many seeds of each kind (default: " + ", ".join(
                        f"{count} of {kind}" for kind, count in KINDS.items()) + ")")
    args = ap.parse_args()
    given, strict = [shlex.split(command) for command in args.rust], len(args.rust) == 2
    if len(given) > 2 or not all(given):
        ap.error("--rust needs a command, and goes twice at most")
    if args.count is not None and args.count < 1:
        ap.error("--count: one seed at least")
    wrong = _apart.cannot_compare([] if given else [_binary.PROGRAM], ["unshare", "ip", "openssl"])
    if wrong:
        print(f"cannot compare: {wrong}", file=sys.stderr)
        return 2
    if strict:
        names, programs = ("the first one", "the second one"), given
        print(f"two builds of one program: {args.rust[0]}\nand: {args.rust[1]}", flush=True)
    else:
        names, programs = ("the Python one", "the Rust one"), [PYTHON_TUI, *(given or [[RUST_TUI]])]
        print(f"in the Rust program's place: {args.rust[0]}" if given
              else f"the Rust program: {_binary.described(RUST_TUI)}", flush=True)
    counts = {kind: args.count or KINDS[kind] for kind in ([args.kind] if args.kind else KINDS)}
    # (the kinds mixed: some of them wait, and others work)
    seeds = sorted(((kind, args.seed + n) for kind, count in counts.items() for n in range(count)),
                   key=lambda one: (one[1] - args.seed) / counts[one[0]])
    started, differ, failed, found = time.monotonic(), dict.fromkeys(counts, 0), 0, {}
    with (tempfile.TemporaryDirectory(prefix="airos-tui-random-") as certificate,
          ThreadPoolExecutor(2 * (os.cpu_count() or 1)) as pool):
        tls_front.context(certificate)               # (its key and its certificate, for every web)

        def run(one: tuple[str, int]) -> dict:
            return _apart.result_of(__file__, {
                "kind": one[0], "seed": one[1], "programs": programs, "strict": strict,
                "certificate": certificate}, [])
        for (kind, seed), got in zip(seeds, pool.map(run, seeds)):
            why = got.get("failed") or next(
                (f"{name} did not end in {PATIENCE} s" for name, r in zip(names, got["results"])
                 if r["code"] is None), None)
            said = why or difference(*got["results"], got["first"], strict, names)
            if not why:
                for way, n in listed(kind, got["results"][0]).items():
                    found[way] = found.get(way, 0) + n
            if said:
                case = case_of(kind, seed)
                again = ["python3", "tests/compare_random.py", "--kind", kind, "--seed", str(seed),
                         "--count", "1", *(arg for one in args.rust for arg in ("--rust", one))]
                env = "".join(f"{name}={value!r} " for name, value in case.env.items())
                print(f"{'CANNOT COMPARE' if why else 'DIFFERENCE':<15}{kind}, seed {seed}\n"
                      f"  {env}airos-tui {case.args}\n  again: {shlex.join(again)}\n  "
                      + said.rstrip("\n").replace("\n", "\n  "), flush=True)
            failed += bool(why)
            differ[kind] += bool(said and not why)
    nothing = [way for way, n in found.items() if not n]
    for kind, count in counts.items():
        print(f"{kind}: {count} seeds, {differ[kind]} differ")
    ways = ", ".join(f"{n} {way}" for way, n in found.items())
    print(f"antennas listed: {ways or 'none asked'}\n{len(seeds)} seeds in "
          f"{time.monotonic() - started:.0f} s, {failed} could not be run")
    if failed:
        return 2
    if any(differ.values()):
        return 1
    for way in nothing:
        print(f"cannot compare: the searches listed no antenna {way}, so they prove nothing",
              file=sys.stderr)
    return 2 if nothing else 0


if __name__ == "__main__":
    _apart.run(main, inside)
