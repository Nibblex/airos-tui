#!/usr/bin/env python3
"""The whole Python program against the whole Rust one, on random antennas, webs and command lines.

usage: fuzz.py KIND FIRST COUNT [--workers N]      KIND: web, udp, both, cli

Each seed is a case, in a network namespace of its own with only 127.0.0.0/8 (tests/_apart.py).
Both programs run in it, one after the other, against the same things.

As E02's retrospective ran it (2026-12-19), kept as its evidence. To compare the programs, run
tests/compare_random.py, which E02's story 11 made of it: CI runs that one. This one needs a cert.pem
beside it, with a key and a self-signed certificate (tests/tls_front.py makes one).
"""
import json
import os
import random
import re
import socket
import ssl
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[os.pardir] * 3))
sys.path.insert(0, os.path.join(ROOT, "tests"))
import _apart                                     # noqa: E402
import compare_programs as cp                     # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
CERT = os.path.join(HERE, "cert.pem")
RUST = _apart.RUST_TUI

TEXTS = ["AP-North", "Torre Ñandú", "", "a" * 40, "漢字の塔", "x\x1b[31mred\x07", "l1\nl2\tl3", "e\u0301a",
         "\u202eabc", "😀 tower", "  pad  ", "\x85\xa0z", "null", "\u00ad-", "ﬁ", "\x7f", "A|B\\", "0"]
FWS = ["WA.ar934x.v8.7.19.48279.231214.1024", "XC.qca955x.v8.7.4.45112", "XW.ar934x.v6.3.14.33330",
       "XM.ar7240.v6.1.7", "TI.v6.0.4", "2XC.qca955x.V8.7.17", "wa.v8.5", "UNMS.v1.2.3", "v8.7.19",
       "WA.v8", "XW.ar934x.v6.3.14-cs.33330", ""]


def text(r):
    return r.choice(TEXTS) if r.random() < .6 else "".join(
        chr(r.choice([r.randrange(32, 127), r.randrange(0xa1, 0x250), r.randrange(0x4e00, 0x4f00)]))
        for _ in range(r.randrange(1, 14)))


# -- Ubiquiti discovery ----------------------------------------------------------------------------

def tlv(kind, value):
    return bytes([kind]) + len(value).to_bytes(2, "big") + value


def packet(r, macs, src):
    out = []
    mac = r.choice(macs)
    for kind in r.sample([1, 2, 2, 3, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x14, 0x10, 0x18], r.randrange(5, 13)):
        if kind == 1:
            v = mac if r.random() < .93 else r.randbytes(5)
        elif kind == 2:
            ip = r.choice([src, src, "0.0.0.0", "169.254.1.2", f"10.0.0.{r.randrange(256)}", "192.168.1.20"])
            v = r.choice([mac, mac, r.choice(macs)]) + socket.inet_aton(ip)
        elif kind == 3:
            v = r.choice(FWS[:7] if r.random() < .8 else FWS).encode()
        elif kind == 0x0a:
            v = r.choice([0, 59, 86400, 2**32 - 1, r.randrange(2**31)]).to_bytes(4, "big")
        elif kind == 0x0e:
            v = bytes([r.randrange(5)])
        elif kind in (0x10, 0x18):
            v = r.randbytes(r.randrange(6))
        else:
            v = text(r).encode()
            if r.random() < .1:
                v += r.choice([b"\xff\xfe", b"\xc3", b"\x00\x00", b"\xed\xa0\x80"])
        out.append(tlv(kind, v))
    body = b"".join(out)
    if r.random() < .08:
        body = body[:r.randrange(len(body) + 1)]
    if r.random() < .05:
        body += r.randbytes(4)
    return bytes([1, r.choice([0, 0, 0, 0, 6, 1])]) + (len(body) & 0xffff).to_bytes(2, "big") + body


def answers(r):
    """For each address, the datagrams that it answers a query with."""
    macs = [bytes.fromhex("68d79a98fb") + bytes([n]) for n in range(r.randrange(1, 6))]
    return {f"127.0.0.{n}": [packet(r, macs, f"127.0.0.{n}") for _ in range(r.choice([1, 1, 1, 2, 3]))]
            for n in r.sample(range(1, 7), r.randrange(1, 7))}


# -- webs --------------------------------------------------------------------------------------------

def info(r):
    d = {}
    if r.random() < .85:
        d["product_name"] = r.choice([text(r), "LiteBeam 5AC", "NanoStation 5AC", "NanoStation 5AC",
                                      None, 7, 1.5, True, False, ["a", 1], {"b": None}, 10**20, -0.0, 1e22])
    for key in ("first_login", "firstLogin", "first_setup", "is_default", "default_password",
                "setup", "factory", "country", "eula", "current_country", "ui_lang", "steps",
                "supported_languages", "default_login", "is_configured", "default_credentials",
                "change_password", "unlock_password", "countries", "setup_data", "setup_complete"):
        if r.random() < .3 or key.startswith("setup_") and r.random() < .4:
            d[key] = r.choice([True, False, 0, 1, "", "1", "true", None, [], {}, "x", [1]])
    s = json.dumps(d, ensure_ascii=r.random() < .5)
    k = r.random()
    if k < .04:
        s = s[:-1]
    elif k < .08:
        s = " \r\n" + s + "\n"
    elif k < .10:
        s = "\ufeff" + s
    elif k < .12:
        s = s.replace("}", ', "n": NaN, "i": -Infinity}', 1)
    elif k < .14:
        s = s[:-1] + ', "product_name": "Twice"}' if len(s) > 2 else s
    elif k < .16:
        s = "[" + s + "]"
    raw = s.encode("utf-8", "surrogatepass")
    return raw.replace("ñ".encode(), b"\xf1") if r.random() < .1 else raw


def reply(r, ip, path):
    """What a web answers to a path, whole."""
    public = path == "/api/info/public"
    status = r.choice([200] * (9 if public else 3) + [301, 302, 302, 303, 307, 308, 401, 403, 404, 404, 500,
                                                      204, 304, 999])
    reason = r.choice([" OK", " Found", "", " ", " Ünicode"])
    version = r.choice(["HTTP/1.1"] * 8 + ["HTTP/1.0", "HTTP/1.1 ", "HTTP/2", "http/1.1", "HTTP/0.9"])
    body = info(r) if public and r.random() < .85 else r.choice(
        [b"", b"<html>login</html>", text(r).encode(), r.randbytes(20), b"x" * 70000])
    heads = []
    mac = r.choice(["68D79A98FBFF", "68d79a98fbff", "0027220000AA", "68D79A98FBF", "68D79A98FBFFA", "SESSIONID"])
    if r.random() < (.1 if public else .5):
        heads.append(r.choice(["Set-Cookie", "set-cookie", "SET-COOKIE"]) + ": " + r.choice(["", "a=b; "])
                     + f"AIROS_{mac}={r.randrange(16**8):08x}; Path=/; Version=1")
    if r.random() < .15:
        heads.append("Set-Cookie: ui_language=en_US; Path=/")
    if status in (301, 302, 303, 307, 308) or r.random() < .08:
        port = r.choice(["", ":443", ":8443", ":8080", ":80", ":0", ":x", ":99999"])
        heads.append("Location: " + r.choice([
            f"https://{ip}{port}/", f"https://{ip}{port}/", f"https://{ip}{port}/", f"http://{ip}{port}/", "/login.cgi",
            "/cookiechecker?uri=/", f"//{ip}{port}/", "https:///x", f"HTTPS://{ip}/", "https://[::1", "https://other/",
            f"https://u:p@{ip}{port}/", f" https://{ip}/ ", "", "https:", f"https://{ip}{port}/ñ"]))
    for _ in range(r.randrange(3)):
        heads.append(r.choice(["Server: lighttpd/1.4.54", "X-A: b", "X-Ñ: ü", "X-Fold: a\r\n  b", "Date: x",
                               "X-Empty:", ": noname", "NoColon", "X-Sp : 1", "Connection: keep-alive"]
                              if r.random() < .5 else ["Server: lighttpd/1.4.54", "X-A: b", "X-Empty:"]))
    k = r.random()
    if k < .6:
        heads.append(f"Content-Length: {len(body)}")
    elif k < .68:
        n = r.randrange(1, 40)
        body = b"".join(f"{len(body[i:i + n]):x}{r.choice(['', ';e=1', ' '])}\r\n".encode() + body[i:i + n] + b"\r\n"
                        for i in range(0, min(len(body), 2000), n)) + r.choice([b"0\r\n\r\n"] * 4 + [b"", b"0\r\nT: 1\r\n\r\n", b"zz\r\n"])
        heads.append(r.choice(["Transfer-Encoding: chunked", "transfer-encoding: Chunked"]))
    elif k < .74:
        heads.append(f"Content-Length: {r.choice([max(0, len(body) - 3), len(body) + 5, '+3', '-1', 'x', ' 4 ', '1_0', '٣', '', '007'])}")
    end = r.choice(["\r\n"] * 12 + ["\n"])
    raw = (f"{version} {status}{reason}" + end + "".join(h + end for h in heads) + end).encode("latin-1", "replace")
    if r.random() < .15:
        raw = raw.decode("latin-1").encode("utf-8")
    k = r.random()
    if k < .02:
        return b""
    if k < .05:
        return r.choice([b"SSH-2.0-dropbear\r\n", b"\x15\x03\x01\x00\x02\x02\x46", b"HTTP/1.1 200", b"\r\n\r\n", r.randbytes(30)])
    if k < .07:
        raw = b"HTTP/1.1 100 Continue\r\n\r\n" + raw
    return raw + body


def webs(r):
    """The webs: (ip, port) -> (whether it is TLS, what it answers to each path)."""
    out = {}
    for n in r.sample(range(1, 7), r.randrange(1, 7)):
        ip = f"127.0.0.{n}"
        for port in r.sample([80, 443, 8080, 8443], r.randrange(1, 4)):
            tls = str(port).endswith("443") and r.random() < .75 or r.random() < .05
            out[ip, port] = tls, {p: reply(r, ip, p) for p in ("/api/info/public", "/")}
    return out


# -- command lines -----------------------------------------------------------------------------------

SECONDS = ["0", "1e-3", "-0", "nan", "0_0", "+0", ".0", "0.", "0x1", "", "-", "-1", "-.5", "a b", "-a b", "0,5", " 0 ",
           "\u0660", "\uff10", "1__0", "_1", "-inf", "-nan", "0e", "--", "-x", "\u00a00", "0\n", "-\u0663", "- 1"]
PORTS = ["443", "80,", ",", "", " 80 , 81 ", "\u0663\u0660", "1_0", "+80", "-80", "65536", "65535", "0080", "80;81", "80,80", "1,,2",
         "80\n", "443,x", "99999999999999999999", "80 81", "-80,1", "8e1"]
TARGETS = ["127.0.0.9", "127.0.0.9/32", "127.0.0.9/255.255.255.255", "http://127.0.0.9:1/x", "127.0.0.09", "127.1",
           "localhost", "127.0.0.8/30", " 127.0.0.9 ", "", "0.0.0.0", "255.255.255.255", "127.0.0.9,127.0.0.8", "[::1]", "::1",
           "127.0.0.9/0", "1.2.3.4/33", "127.0.0.8/29 ", "127.0.0.8 / 30", "http://", "https://127.0.0.9", "user@127.0.0.9",
           "127.0.0.9:99999", "127.0.0.9:0", "127.0.0.9:", "127.0.0.9/0.0.0.3", "127.0.0.9/-1", "127.0.0.9/a", "127.0.0.9/30/1",
           "0x7f.0.0.9", "10.0.0.0/8", "10.0.0.0/21", "127.0.0.9#a", "127.0.0.9?b", "//127.0.0.9", "http:127.0.0.9",
           "127.0.0.9\\x", "1", "\uff11.2.3.4", "127.0.0.9 /32", "http://[::1]/", "ftp://127.0.0.9"]
LANGS = ["es", "en", "", "fr", "ES", "es_AR", "-", "e"]


def line(r):
    args = [["--discover"]] if r.random() < .7 else [["--active-scan"]]
    if r.random() < .25:
        args.append(["--active-scan"])

    def option(name, values):
        v = r.choice(values)
        return [f"{name}={v}"] if r.random() < .5 else [name, v]
    args.append(option("--timeout", SECONDS) if r.random() < .35 else ["--timeout", "0"])
    if r.random() < .25:
        args.append(option("--listen", SECONDS))
    if r.random() < .8:
        args.append(option("--target", TARGETS) if r.random() < .6 else [r.choice(TARGETS)])
    else:
        args.append(["--target", "127.0.0.9"])
    if r.random() < .3:
        args.append(option("--ports", PORTS))
    if r.random() < .3:
        args.append(option("--lang", LANGS))
    for extra, p in ((["--json"], .3), (["--debug"], .15), ([r.choice(TARGETS)], .07), (["--"], .06), (["--json=1"], .02),
                     ([r.choice(["-z", "--nope", "--nope=1", "-5", "-hx", "-h=x", "--", "-", "--discover=", "--json=", "---", "--=x"])], .08)):
        if r.random() < p:
            args.append(extra)
    r.shuffle(args)
    env = {} if r.random() < .6 else {"AIROS_LANG": r.choice(["es", "es_AR.UTF-8", "", "fr", "EN"]),
                                      "LC_ALL": r.choice(["", "es_AR.UTF-8", "C", "en_US.UTF-8"]),
                                      "LANG": r.choice(["", "es_ES", "C.UTF-8", "español"]),
                                      "LC_MESSAGES": r.choice(["", "es"])}
    return [a for part in args for a in part], env


# -- inside a namespace --------------------------------------------------------------------------------

def serve_web(ip, port, tls, replies, came):
    server = socket.create_server((ip, port), backlog=64)
    ctx = None
    if tls:
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(CERT)

    def one(c):
        try:
            c.settimeout(20)
            if ctx:
                c = ctx.wrap_socket(c, server_side=True)
            data = b""
            while b"\r\n\r\n" not in data:
                more = c.recv(65536)
                if not more:
                    break
                data += more
                if data[:1] == b"\x16":                  # (TLS to a web in the clear: refused at once)
                    came.append((f"{ip}:{port}", "(TLS)"))
                    c.sendall(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n")
                    return
            if not data:
                return                                   # (a connection that asked nothing)
            came.append((f"{ip}:{port}", data.decode("latin-1")))
            path = data.split(b" ")[1].decode("latin-1") if data.count(b" ") > 1 and data.isascii() else None
            c.sendall(replies.get(path, b""))
            if ctx:
                c.unwrap()
            else:
                c.shutdown(socket.SHUT_WR)
                while c.recv(4096):
                    pass
        except OSError:
            pass
        finally:
            c.close()

    def accept():
        while True:
            c, _ = server.accept()
            threading.Thread(target=one, args=(c,), daemon=True).start()
    threading.Thread(target=accept, daemon=True).start()


def serve_udp(ip, replies):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind((ip, _apart.DISCOVERY))

    def hear():
        while True:
            _, peer = s.recvfrom(2048)
            for data in replies:
                s.sendto(data, peer)
    threading.Thread(target=hear, daemon=True).start()


def case_of(kind, seed):
    r = random.Random(f"{kind}-{seed}")
    env = {"AIROS_LANG": "es"} if r.random() < .3 else {}
    more = [x for x, p in (("--json", .5), ("--debug", .5)) if r.random() < p]
    w = webs(r) if kind in ("web", "both") else {}
    u = answers(r) if kind in ("udp", "both") else {}
    if kind == "cli":
        args, env = line(r)
    elif kind == "web":
        ports = r.sample(["80", "443", "8080", "8443"], r.randrange(1, 5))
        args = ["--active-scan", "--target", "127.0.0.0/29", "--timeout", "0", "--ports", ",".join(ports), *more]
    elif kind == "udp":
        args = ["--discover", "--target", r.choice(["127.0.0.0/29", "127.0.0.0/29", "127.0.0.1"]), "--timeout", "2", *more]
    else:
        args = ["--discover", "--active-scan", "--target", "127.0.0.0/29", "--timeout", "2", "--ports",
                r.choice(["80", "80,443", "8443,8080"]), *more]
    return args, env, w, u


def inside(folder, case, command):
    args, env, w, u = case_of(case["kind"], case["seed"])
    came = []
    for (ip, port), (tls, replies) in w.items():
        serve_web(ip, port, tls, replies, came)
    for ip, replies in u.items():
        serve_udp(ip, replies)
    out = {}
    for name, program in (("python", _apart.PYTHON_TUI), ("rust", [RUST])):
        data = os.path.join(folder, name)
        os.mkdir(data)
        came.clear()
        started = time.monotonic()
        result = _apart.finish(_apart.start([*program, *args], data, env), data)
        took = time.monotonic() - started
        log = os.path.join(data, "airos-tui", "debug.log")
        entries = cp.entries(open(log, encoding="utf-8").read()) if os.path.exists(log) else ""
        entries = re.sub(r"(?<= → )(?!\d{3} \()(?!TimeoutError: timed out \()(?!ConnectionRefusedError).*?(?= \(\(time\) s\)$)",
                         "(failed)", entries, flags=re.M | re.S)
        blocks = sorted(re.split(r"^(?=\(time\) )", entries, flags=re.M))
        requests = {}
        for where, data_ in came:
            requests.setdefault(where, []).append(re.sub(r"airos-tui/\S+", "airos-tui/<v>", data_))
        out[name] = {**result, "log": blocks, "sent": dict(sorted(requests.items())), "took": round(took, 2)}
    return out


# -- outside -------------------------------------------------------------------------------------------

def compare(kind, seed):
    got = _apart.result_of(__file__, {"kind": kind, "seed": seed}, ["x"])
    if "failed" in got:
        return seed, "FAILED " + got["failed"][-600:], {}
    a, b = got["python"], got["rust"]
    a["err"] = cp.USAGE.sub("", a["err"])
    diffs = [k for k in ("code", "out", "err", "log", "sent") if a[k] != b[k]]
    said = ""
    for k in diffs:
        if k == "log":
            x, y = [e for e in a[k] if e not in b[k]], [e for e in b[k] if e not in a[k]]
        elif k == "sent":
            x, y = ({w: v for w, v in p[k].items() if q[k].get(w) != v} for p, q in ((a, b), (b, a)))
        else:
            x, y = a[k], b[k]
        said += f"    {k}:\n      py {x!r}\n      rs {y!r}\n"[:3000]
    return seed, said, {"code": a["code"], "found": a["out"].count("\n"), "took": (a["took"], b["took"])}


def main():
    kind, first, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    workers = int(sys.argv[5]) if "--workers" in sys.argv else 3
    codes, found, differ, started, py, rs = {}, 0, 0, time.monotonic(), 0, 0
    with ThreadPoolExecutor(workers) as pool:
        for seed, said, what in pool.map(lambda s: compare(kind, s), range(first, first + count)):
            codes[what.get("code")] = codes.get(what.get("code"), 0) + 1
            found += what.get("found", 0)
            py, rs = max(py, what.get("took", (0, 0))[0]), max(rs, what.get("took", (0, 0))[1])
            if said:
                differ += 1
                print(f"-- {kind} {seed}: {case_of(kind, seed)[0]} {case_of(kind, seed)[1]}\n{said}", flush=True)
    print(f"{kind}: {count} cases in {time.monotonic() - started:.0f} s, {differ} differ; the Python's exit codes {codes}; "
          f"{found} lines listed; the longest, {py} s the Python and {rs} s the Rust")
    return 0


if __name__ == "__main__":
    _apart.run(main, inside)
