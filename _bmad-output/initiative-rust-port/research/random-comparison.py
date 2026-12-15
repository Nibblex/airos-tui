"""Random request sequences to the Python and the Rust simulator with the same --seed: every
answer compared once the clock's values are set aside. 127.0.0.0/8 only."""
import json
import random
import re
import socket
import subprocess
import sys
import time
from urllib.parse import quote, urlencode

REPO, FIRST, COUNT, STEPS = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
PY = [sys.executable, f"{REPO}/airos_simulator/__main__.py"]
RS = [f"{REPO}/rust/target/debug/airos-tui-simulator"]
MAC = "68D79A98FBFF"
NOISE = [(rb'"uptime": (2592\d\d|72\d\d)\b', b'"uptime": T'),
         (rb'"(time|last_sync)": "\d{4}-\d\d-\d\d \d\d:\d\d:\d\d"', rb'"\1": T'),
         (rb'"timestamp": \d+', b'"timestamp": T'), (rb'"(time_left|timeout)": [1-9]\d*', rb'"\1": T'),
         (rb'"(rx|tx)_bytes": \d+', rb'"\1_bytes": T'), (rb'(?m)^## \d{10}$', b'## T'),
         (rb'(?m)^#[0-9a-f]{32}$', b'#MD5'), (rb'"duration": \d+', b'"duration": T'),
         (rb'\d\d:\d\d:\d\d(</td>)', rb'T\1'), (rb'http://127[\d.]+:\d+/', b'http://AT/')]
ODD = ["", "0", "1", "x", "-1", "1.5", "\u0663", "99999999999999999999", "enabled", "disabled",
       "\u00e9\u00f1", " 5 ", "1_0", "None", "0x10", "1e3", "\x1c5", "master", "sta", "80", "20", "40",
       "5745", "255.255.255.0", "127.0.0.9", "999.1.1.1", "lan", "wan", "mlan", "br0", "ath0", "eth0",
       "eth0.10", "router", "bridge", "soho", "484", "840", "724", "a=b", "\U0001f4a9", "\u2028"]
RULES = ["-A FIREWALL -i ath0 -p 0x0800 --ip-protocol 6 --ip-dst 10.0.0.0/8 --ip-dport 22 -j DROP",
         "-A FIREWALL -i eth0 --protocol 6 ! --src 10.0.0.0/8 --dport 1000:2000 -j ACCEPT",
         "-A FIREWALL --protocol 17 --sport ! 53 -j", "-A FIREWALL6 -p 0x86dd", "! ! -i", "",
         "-A FIREWALL -p 0x86dd --ip6-src ! fe80::/10 --ip6-protocol 58 -j ACCEPT",
         "-A FIREWALL --protocol 0 -i ath0 -o br0 --dst 0.0.0.0/0", "-p 0x0806 -j RETURN",
         "-A FIREWALL -m ipp2p --protocol 6", "-A FIREWALL --src 1.2.3.4/32"]
EXTRA = ["netmode", "ppp.status", "ppp.1.status", "ppp.1.name", "ppp.1.password", "system.height",
         "radio.1.freq", "radio.1.chanbw", "radio.1.txpower", "radio.1.polling_ff_dur",
         "radio.1.polling_ff_flex", "radio.1.ptpmode", "radio.1.center.1.freq", "radio.1.antenna.gain",
         "radio.1.cable.loss", "ntpclient.status", "ebtables.sys.fw.status", "ebtables.sys.fw6.status",
         "iptables.sys.fw.status", "iptables.sys.portfw.status", "iptables.sys.portfw.1.host",
         "iptables.sys.portfw.1.dport", "iptables.sys.portfw.1.port", "iptables.sys.portfw.1.src",
         "iptables.sys.portfw.1.status", "iptables.sys.portfw.02.host", "dhcpd.status", "dhcpd.1.status",
         "dhcpd.1.devname", "dhcpd.1.start", "dhcpc.status", "dhcpc.1.status", "dhcpc.1.devname",
         "netconf.1.role", "netconf.1.ip", "netconf.1.devname", "netconf.2.up", "netconf.2.devname",
         "netconf.3.role", "netconf.3.ip", "netconf.3.status", "netconf.10.devname", "wireless.1.ssid",
         "wireless.1.hide_ssid", "wireless.1.mode", "radio.1.mode", "radio.1.ieee_mode", "gui.language",
         "radio.countrycode", "radio.1.countrycode", "resolv.host.1.name", "users.1.name",
         "users.1.password", "unms.status", "radio.1.obey", "radio.1.reg_obey", "airview.status",
         "system.airview.status", "httpd.port", "discovery.status"]


def start(cmd, ip, port, flags):
    p = subprocess.Popen([*cmd, "--mgmt-ip", ip, "--port", str(port), *flags],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(400):
        try:
            socket.create_connection((ip, port), 1).close()
            return p
        except OSError:
            time.sleep(0.02)
    raise SystemExit(f"{cmd[0]} does not start")


def send(ip, port, raw):
    with socket.create_connection((ip, port), 10) as s:
        s.settimeout(10)
        s.sendall(raw)
        try:
            s.shutdown(socket.SHUT_WR)
        except OSError:
            pass
        out = b""
        try:
            while chunk := s.recv(1 << 16):
                out += chunk
        except (ConnectionResetError, TimeoutError) as e:
            return b"", type(e).__name__
    return out, None


def norm(out, ip):
    if not out:
        return "UNANSWERED"
    head, _, body = out.partition(b"\r\n\r\n")
    lines = [ln for ln in head.split(b"\r\n")
             if not ln.lower().startswith((b"date:", b"server:", b"content-length:"))]
    length = [ln for ln in head.split(b"\r\n") if ln.lower().startswith(b"content-length:")]
    sane = (not length) or int(length[0].split(b":")[1]) == len(body)
    for pat, to in NOISE:
        body = re.sub(pat, to, body)
    body = body.replace(ip.encode(), b"IP")
    return (b"\n".join(lines).replace(ip.encode(), b"IP").decode("latin-1"), sane,
            body.decode("utf-8", "replace"))


def mutate(r, cfg):
    cfg = dict(cfg)
    for _ in range(r.randint(0, 7)):
        k = r.choice(r.choice([list(cfg) or EXTRA, EXTRA]))
        what = r.random()
        if what < 0.25:
            cfg.pop(k, None)
        else:
            cfg[k] = r.choice(ODD)
    if r.random() < 0.4:
        t = r.choice(["ebtables", "iptables"])
        for n in r.sample(["1", "2", "03", "10"], r.randint(1, 3)):
            cfg[f"{t}.{n}.cmd"] = r.choice(RULES)
            if r.random() < 0.4:
                cfg[f"{t}.{n}.status"] = r.choice(["enabled", "disabled", ""])
        cfg[f"{t}.sys.fw.status"] = "enabled"
    if r.random() < 0.85:
        cfg["radio.status"] = "enabled"
    return "".join(f"{k}={v}\n" for k, v in cfg.items())


def multipart(r, field, data, extra=()):
    b = "----fz"
    parts = [f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n' for k, v in extra]
    parts.append(f'--{b}\r\nContent-Disposition: form-data; name="{field}"; filename="f"\r\n'
                 f"Content-Type: application/octet-stream\r\n\r\n{data}\r\n")
    return "".join(parts) + f"--{b}--\r\n", f"multipart/form-data; boundary={b}"


FORM = "application/x-www-form-urlencoded"


def request(method, path, headers, body=None, ctype=FORM):
    raw = body.encode() if isinstance(body, str) else body
    head = f"{method} {path} HTTP/1.1\r\nHost: x\r\n" + "".join(f"{k}: {v}\r\n" for k, v in headers)
    if raw is not None:
        head += f"Content-Type: {ctype}\r\nContent-Length: {len(raw)}\r\n"
    return head.encode("latin-1", "replace") + b"\r\n" + (raw or b"")


class Run:
    def __init__(self, n):
        self.r = r = random.Random(n)
        self.v = r.choice([8, 8, 8, 6])
        f = ["--airos", str(self.v), "--seed", str(n), "--restart", "0", "--airview-period", "0"]
        if r.random() < 0.4:
            f += ["--mode", "router"]
        for flag, p in (("--station", 0.3), ("--advanced", 0.2)):
            if r.random() < p:
                f.append(flag)
        if self.v == 8:
            f += r.choice([[], [], ["--first-setup"], ["--factory-password"], ["--no-setup-wizard"]])
            f += r.choice([[], [], ["--fw-update", "v8.7.20"], ["--fw-update", "offline"]])
            f += r.choice([[], [], ["--emergency", "2"]])
        self.flags, self.auth, self.cfg, self.token = f, [], {}, None

    def login(self, good=True):
        pw = "ubnt" if good else self.r.choice(["x", "", "\u00e9"])
        extra = {} if self.r.random() < 0.7 else {"uri": self.r.choice(["/status.cgi", "/\u00e9", ""])}
        path = "/api/auth" if self.v == 8 else "/login.cgi"
        return request("POST", path, self.auth if self.v == 6 else [],
                       urlencode({"username": "ubnt", "password": pw, **extra}))

    def step(self):
        r = self.r
        x = r.random()
        if x < 0.07 or (not self.auth and x < 0.7):
            return "login", self.login(r.random() < 0.85)
        return self.odd() if x < 0.15 else (self.step8() if self.v == 8 else self.step6())

    def odd(self):
        r, a = self.r, self.auth
        path = r.choice(["/status.cgi", "/getcfg.cgi", "/", "/api/auth", "/nothing", "/cfg.cgi"])
        return "odd", r.choice([
            lambda: request(r.choice(["HEAD", "PUT", "OPTIONS", "get", "DELETE"]), path, a),
            lambda: f"GET {path}\r\n".encode(),
            lambda: f"GET  {path} HTTP/1.1\r\n\r\n".encode(),
            lambda: f"GET {path} HTTP/{r.choice(['2.0', '1', 'x.y', '0.9', '1.1.1', '1.0'])}\r\n\r\n".encode(),
            lambda: b"\r\n", lambda: b"\r\nGET / HTTP/1.1\r\n\r\n", lambda: b"GARBAGE\r\n\r\n",
            lambda: request("GET", quote(path[:-1]) + "%" + r.choice(["2", "zz", "00", "C3%A9"]), a),
            lambda: request("GET", "http://h" + path, a), lambda: request("GET", "/" + path, a),
            lambda: request("GET", path + "?a=1;b=2&cc=%zz&&=&cc=84+0#frag", a),
            lambda: request("GET", path, a + a), lambda: request("GET", path, [("Cookie", "a=b; =; x"), *a]),
            lambda: request("GET", path, [(k.lower(), f'"{v}"' if k == "Cookie" else v) for k, v in a]),
            lambda: f"POST {path} HTTP/1.1\r\nContent-Length: {r.choice(['x', '-1', '', ' 3 ', '1_0', '+2'])}\r\n\r\nabc".encode(),
            lambda: request("POST", path, a, "username=ubnt&username=x&password=ubnt"),
            lambda: request("POST", path, a, b"\xff\xfe=%ff&username=ubnt&password=ubnt"),
            lambda: request("POST", path, a, "{\"username\": \"ubnt\"}", "application/json"),
            lambda: request("POST", "/cfgupl.cgi", a, "--b\r\n\r\nx\r\n--b--", "multipart/form-data; boundary=b"),
            lambda: request("POST", "/cfgupl.cgi", a, "x", "multipart/form-data"),
        ])()

    def step8(self):
        r, a = self.r, self.auth
        post = lambda p, **f: request("POST", p, a, urlencode(f))
        get = lambda p: request("GET", p, a)
        return r.choice([
            lambda: ("status", get("/status.cgi")), lambda: ("status", get("/status.cgi")),
            lambda: ("getcfg", get("/getcfg.cgi")), lambda: ("cfg", get("/cfg.cgi")),
            lambda: ("rules", get("/api/firewall/user-rules")), lambda: ("portfw", get("/api/firewall/port-forward")),
            lambda: ("leases", get("/api/dhcp-server/leases")), lambda: ("pppoe", get("/api/pppoe/info")),
            lambda: ("airview", get("/airviewdata.cgi")), lambda: ("testmode", get("/test_mode.cgi")),
            lambda: ("public", get(r.choice(["/api/info/public", "/api/info/public?include_langs=true&force_setup_data=true"]))),
            lambda: ("regdomain", get("/api/regdomain?cc=" + quote(r.choice(ODD)))),
            lambda: ("write", post("/writecfg.cgi", cfgData=mutate(r, self.cfg), testmode=r.choice(["yes", "no", ""]))),
            lambda: ("write", post("/writecfg.cgi", cfgData=mutate(r, self.cfg), testmode=r.choice(["yes", "no", ""]))),
            lambda: ("write", post("/writecfg.cgi", cfgData=mutate(r, self.cfg), testmode="yes")),
            lambda: ("apply", post("/apply.cgi", x="1")), lambda: ("discard", post("/discard.cgi", testmode=r.choice(["yes", "no"]))),
            lambda: ("backup", request("POST", "/cfgupl.cgi", a, *multipart(r, "cfgfile", r.choice(["", "### PART ###\n##WA.v8.7.19\n### PART ###\n", "### PART ###\r\n"]) + mutate(r, self.cfg)))),
            lambda: ("fwupl", request("POST", "/fwupl.cgi", a, *multipart(r, "fwfile", r.choice(["UBNT WA.v8.7.21.1", "UBNT XC.v8.7.20", "UBNT", "x WA.v1.2.3", "UBNTWA.v8.7.20", "UBNT-WA.v8.7.20-beta third-party"])))),
            lambda: ("flash", post("/fwflash.cgi", **r.choice([{"do_update": "1"}, {"discard": "1"}, {}]))),
            lambda: ("fwcheck", post("/api/fw/update-check", force=r.choice(["yes", "no"]))),
            lambda: ("fwdown", post("/api/fw/download")), lambda: ("fwprog", post("/api/fw/download-progress")),
            lambda: ("warnings", get("/api/warnings")), lambda: ("dismiss", post("/api/warnings/dismiss")),
            lambda: ("country", post("/api/regdomain/country", ccode=r.choice(["484", "840", "724", "1", " 840 ", "x", "\u0668\u0664\u0660"]))),
            lambda: ("pwd", post("/pwd.cgi", change="yes", ro=r.choice(["0", "1"]), oldPwd=r.choice(["ubnt", "x"]), pwd="ubnt")),
            lambda: ("unms", post("/api/unms/enable", unms_key=r.choice(["", "wss://uisp.example.com+k", "\u00e9"]))),
            lambda: ("unmsoff", post("/api/unms/disable")), lambda: ("provmode", post("/api/provmode", action=r.choice(["start", "stop", "x"]))),
            lambda: ("ping", post("/pingtest_action.cgi", ip_addr=r.choice(["192.168.1.1", "8.8.8.8", "192.168.1.20", "x", "", "::1", " 1.1.1.1\x1c", "0.0.0.0"]))),
            lambda: ("trace", post("/api/traceroute", target=r.choice(["8.8.8.8", "gateway.lan", "192.168.1.20", "1.1.1.1", "x"]), hop=r.choice(["1", "2", "3", "4", "0", "-1", "\u0661", "x", "", " 2 ", "99999999999999999999"]), resolve=r.choice(["yes", "no"]))),
            lambda: ("sptest", get("/sptest_action.cgi?" + urlencode({"action": r.choice(["remote", "start", "status", "stop", "x"]), "ticket": r.choice(["7", "7", "\u0667", "1000", "\u00b2", ""]), "duration": "0", "direction": r.choice(["tx", "rx", "dx", ""]), "target": "192.168.1.21", "port": "80", "login": "ubnt", "passwd": r.choice(["ubnt", "x"])}))),
            lambda: ("discovery", post("/discovery.cgi", discover=r.choice(["y", "n"]), duration="500")),
            lambda: ("setup", request("POST", "/api/auth", [], urlencode({"device_setup": r.choice(["first", "cfg", "user"]), "username": "ubnt", "password": r.choice(["ubnt", "x"]), **({"new_ccode": r.choice(["484", "999", "x"])} if r.random() < .8 else {}), **({"new_username": "ubnt", "new_password": "ubnt"} if r.random() < .7 else {}), **({"new_config": "##WA.v8.7.1\n### PART ###\n" + mutate(r, self.cfg)} if r.random() < .3 else {})}))),
            lambda: ("reset", post("/reset.cgi", reset=r.choice(["yes", "no", "no"]))), lambda: ("reboot", post("/reboot.cgi", reboot=r.choice(["yes", "no", "no"]))),
            lambda: ("pppoerestart", post("/api/pppoe/restart")), lambda: ("poll", get("/poll.cgi")),
        ])()

    def step6(self):
        r, a = self.r, self.auth
        t = self.token if r.random() < 0.9 else "bad"
        post = lambda p, **f: request("POST", p, a, urlencode({"token": t or "", **f}))
        get = lambda p: request("GET", p, a)
        return r.choice([
            lambda: ("status", get("/status.cgi")), lambda: ("status", get("/status.cgi")),
            lambda: ("cfg", get("/cfg.cgi")), lambda: ("board", get("/getboardinfo.sh")),
            lambda: ("index", get(r.choice(["/", "/index.cgi"]))), lambda: ("system", get("/system.cgi")),
            lambda: ("poll", get("/poll.cgi")), lambda: ("rebootpage", get("/reboot.cgi")),
            lambda: ("upload", request("POST", "/system.cgi", a, *multipart(r, "cfgfile", mutate(r, self.cfg), [("token", t or "")]))),
            lambda: ("upload", request("POST", "/system.cgi", a, *multipart(r, "cfgfile", mutate(r, self.cfg), [("token", t or "")]))),
            lambda: ("apply", post("/apply.cgi", **r.choice([{}, {"testmode": "on"}, {"testmode": ""}]))),
            lambda: ("discard", post("/discard.cgi", **r.choice([{}, {"testmode": "on"}]))),
            lambda: ("regd", get("/regdomain_by_country.cgi?" + urlencode({"chanbw": r.choice(["20", "40", "5", "x", "", "99999999999999999999", "\u0662\u0660"]), "country": r.choice(["484", "840", "724", "x", "1"])}))),
            lambda: ("cc", get("/cc_change.cgi")), lambda: ("ppp", get("/pppinfo.cgi")),
            lambda: ("pppr", post("/pppinfo.cgi", **r.choice([{"restart": "1"}, {"reconnect": "1"}, {}]))),
            lambda: ("reboot", post("/reboot.cgi") if r.random() < 0.3 else get("/reboot.cgi")),
        ])()

    def learn(self, name, out):
        head, _, body = out.partition(b"\r\n\r\n")
        m = re.search(rb"AIROS_" + MAC.encode() + rb"=([0-9a-f]{32})", head)
        if m:
            self.auth = [("Cookie", f"AIROS_{MAC}={m.group(1).decode()}")]
            c = re.search(rb"X-CSRF-ID: (\w+)", head)
            if c:
                self.auth.append(("X-CSRF-ID", c.group(1).decode()))
        m = re.search(rb'name="token" value="(\w+)"', body)
        if m:
            self.token = m.group(1).decode()
        if name in ("getcfg", "cfg") and b" 200 " in head[:20] and b"=" in body:
            text = body.decode("utf-8", "replace").rsplit("###\n", 1)[-1]
            self.cfg = dict(ln.split("=", 1) for ln in text.split("\n") if "=" in ln)


total, unanswered, bad, names = 0, 0, {}, {}
for n in range(FIRST, FIRST + COUNT):
    run = Run(n)
    ports = (18300 + n % 90, 18400 + n % 90)     # (each its own: with DHCP both open 127.0.0.77)
    ips = ("127.0.0.151", "127.0.0.151")
    procs = []
    try:
        for cmd, ip, port in zip((PY, RS), ips, ports):
            procs.append(start(cmd, ip, port, run.flags))
        trail = []
        for i in range(STEPS):
            if run.auth and not run.cfg:
                name, raw = ("getcfg" if run.v == 8 else "cfg"), request(
                    "GET", "/getcfg.cgi" if run.v == 8 else "/cfg.cgi", run.auth)
            else:
                name, raw = run.step()
            trail.append(name)
            outs = [send(ip, port, raw) for ip, port in zip(ips, ports)]
            a, b = norm(outs[0][0], ips[0]), norm(outs[1][0], ips[1])
            total += 1
            names[name] = names.get(name, 0) + 1
            unanswered += a == "UNANSWERED"
            if a != b:
                key = (run.v, name)
                bad.setdefault(key, []).append((n, i, raw[:700], a, b, run.flags))
                break                       # (what follows would only repeat it)
            if outs[0][0]:
                run.learn(name, outs[0][0])
    finally:
        for p in procs:
            p.kill()
            p.wait()
print(json.dumps({"requests": total, "unanswered by both": unanswered, "differences": sum(map(len, bad.values())),
                  "kinds": len(names)}))
for key, cases in bad.items():
    print("=====", key, len(cases), "cases; seeds", [c[0] for c in cases][:12])
    n, i, raw, a, b, flags = cases[0]
    print("flags", " ".join(flags), "| step", i)
    print("request:", raw)
    if isinstance(a, tuple) and isinstance(b, tuple):
        if a[0] != b[0]:
            print("PY head:", a[0], "\nRS head:", b[0])
        if a[2] != b[2]:
            k = next((j for j, (x, y) in enumerate(zip(a[2], b[2])) if x != y), min(len(a[2]), len(b[2])))
            print("PY body @", k, repr(a[2][max(0, k - 80):k + 120]), "\nRS body @", k, repr(b[2][max(0, k - 80):k + 120]))
        if a[1] != b[1]:
            print("content-length sane:", a[1], b[1])
    else:
        print("PY:", str(a)[:500], "\nRS:", str(b)[:500])
