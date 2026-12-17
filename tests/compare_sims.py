#!/usr/bin/env python3
"""Compare the Python simulator with the Rust one on random requests (E01-REQ-56).

usage: python3 tests/compare_sims.py [--seed N] [--devices N] [--steps N] [--jobs N]
                                     [--rust-flags "FLAGS"] [--journals DIR]

Each seed is a device: it draws the flags of both simulators and the requests that both get, one
after another. What a request needs to know (the session, the token, the configuration) comes from
the Python's answers, so a seed always sends the same requests, whatever runs beside it; the digest
printed at the end is theirs. CI runs seeds 0 to 199.

Every byte of the two answers must be the same, but for:
- the values of Date and Server, whose lines stay;
- the values that the clock writes (CLOCK, and the first part of a backup), which may be MARGIN
  seconds apart. The same key with a constant is compared as any other byte;
- Content-Length, which in each answer must be the length of its own body;
- /support.cgi's compressed bytes and its files' times: the names, types, modes, owners (uid, gid
  and their names) and contents of its files are compared.
Whether a connection with no answer was closed or reset is not told apart: TCP decides it.

A panic of the Rust one is a difference too, also in a request that neither answers: its standard
error is read after each request, and once more when it has had the last one. A panic that comes
late is told with the request after which it was seen.

A run as long as CI's (SEEDS devices and STEPS requests, or more) must get somewhere: a 200 for each
page of both versions (PAGES), and in each version a device that gives back a configuration it was
sent and did not have. On airOS 6 a 200 alone proves little: its pages give it, and do nothing, when
the token or the button is missing. A shorter run says that it required none of this.

Each simulator runs in a network namespace of its own (unshare -rn), with only 127.0.0.0/8: both
take the same addresses and ports, whatever a configuration asks for, and nothing leaves this
computer (INV-3). The users and passwords are made up (INV-4). An integer past 64 bits in
--test-time is a known difference, which the maintainer accepted: none is drawn.

The Python simulator runs on this script's Python, 3.10 or newer, and the Rust one reproduces it on
3.15 (PYTHON): on another, the pages of http.server's errors differ.

The Rust one is rust/'s debug build, or AIROS_SIM_BIN; the first line says which, and when it was
built. The debug build must be today's code (_binary.py): with a source newer than it, nothing is
compared. One that AIROS_SIM_BIN names may be as old as it is. --rust-flags are given to it alone:
with "--password other" the comparison must fail.

--journals DIR keeps in DIR, a folder that is new or empty, the Rust one's journal of each seed
(SEED.jsonl) without the fields that the contract says to ignore (IGNORED): a seed leaves the same
file each time, so after two runs, each with its own AIROS_SIM_BIN, `diff -r` of their folders says
whether the two binaries journal alike. The passwords in it are made up, but DIR is no part of the
repository (INV-4).

Exit code: 0, no difference; 1, a difference, with the command that repeats it (an answer that
cannot be read, such as a broken archive, is one, and so is a panic); 2, it could not compare (a
simulator ended with no panic, unshare or ip is missing or not allowed, or the debug build is old),
or it did not get where a run as long as CI's must. With several of them, a device that could not be
compared goes first, and then a difference: a device stops at its first one, so a page may be
missing because of it.
"""
from __future__ import annotations

import argparse
import calendar
import collections
import gzip
import hashlib
import io
import json
import os
import random
import re
import shlex
import shutil
import signal
import socket
import subprocess
import sys
import tarfile
import tempfile
import time
import traceback
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple
from urllib.parse import quote, urlencode

import _binary

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PYTHON_SIM = [sys.executable, os.path.join(ROOT, "airos_simulator", "__main__.py")]
RUST_SIM = _binary.path()
PYTHON = (3, 15)                      # the one whose http.server and email the Rust one follows
SEEDS, STEPS = 200, 80                # what CI runs
PORT = 8080
MARGIN = 300                          # seconds between the two clocks' values
PATIENCE = 60                         # seconds that a simulator has to start, or to answer
LOST = 12                             # a device that leaves these many in a row is over
IGNORED = ("seq", "t", "peer")        # a journal's fields that no two runs share (contract C2)
PF_EXITING = 4                        # in /proc/PID/stat's flags (Linux's sched.h)
# What Rust writes of a panic: this line, and its message below
PANIC = re.compile(r"^thread .* panicked at ", re.M)
# The pages of each version, which a run as long as CI's must reach. They are written here, and not
# taken from the simulators: test_compare_sims.py checks that they are the ones these serve.
PAGES = {
    8: """/ /airviewdata.cgi /api/auth /api/dhcp-server/leases /api/firewall/port-forward
        /api/firewall/user-rules /api/fw/download /api/fw/download-eula /api/fw/download-progress
        /api/fw/update-check /api/info/public /api/pppoe/info /api/pppoe/restart /api/provmode
        /api/regdomain /api/regdomain/country /api/traceroute /api/unms/disable /api/unms/enable
        /api/warnings /api/warnings/dismiss /apply.cgi /cfg.cgi /cfgupl.cgi /changelog.md
        /discard.cgi /discovery.cgi /fwflash.cgi /fwupl.cgi /getcfg.cgi /ipscan.cgi
        /pingtest_action.cgi /poll.cgi /pwd.cgi /reboot.cgi /reset.cgi /sptest_action.cgi
        /stakick.cgi /status.cgi /support.cgi /survey.json.cgi /test_mode.cgi
        /writecfg.cgi""".split(),
    6: """/ /apply.cgi /cc_change.cgi /cfg.cgi /discard.cgi /getboardinfo.sh /index.cgi /login.cgi
        /poll.cgi /pppinfo.cgi /reboot.cgi /regdomain_by_country.cgi /status.cgi
        /system.cgi""".split()}
# (an answer's status otherwise)
NO_ANSWER, REFUSED, UNREADABLE = "no answer", "refused", "unreadable"

# -- what is sent -------------------------------------------------------------------------------

MAC = "68D79A98FBFF"
STATION = "68:d7:9a:11:22:33"
FORM = "application/x-www-form-urlencoded"
PPPOE = {"ppp.status": "enabled", "ppp.1.status": "enabled", "ppp.1.devname": "eth0",
         "ppp.1.name": "customer", "ppp.1.password": "secret", "radio.status": "enabled",
         "radio.1.status": "enabled"}
USERS = [("ubnt", "ubnt")] * 3 + [("admin", "Clave 1&x=\u00f1"), ("\u00f1and\u00fa", " p "),
                                  ("a", "")]
ODD = ["", "0", "1", "x", "-1", "1.5", "\u0663", "99999999999999999999", "enabled", "disabled",
       "\u00e9\u00f1", " 5 ", "1_0", "None", "0x10", "1e3", "\x1c5", "master", "sta", "80", "20",
       "40", "5745", "255.255.255.0", "127.0.0.9", "999.1.1.1", "lan", "wan", "mlan", "br0",
       "ath0", "eth0", "eth0.10", "router", "bridge", "soho", "484", "840", "724", "a=b",
       "\U0001f4a9", "\u2028"]
RULES = {                             # (and a few that no web writes)
    "ebtables": ["-A FIREWALL -i ath0 -p 0x0800 --ip-protocol 6 --ip-dst 10.0.0.0/8 --ip-dport 22 "
                 "-j DROP",
                 "-A FIREWALL -p 0x86dd --ip6-src ! fe80::/10 --ip6-protocol 58 -j ACCEPT",
                 "-p 0x0806 -j RETURN", "-A FIREWALL6 -p 0x86dd", "-A FIREWALL -m p2p -j DROP",
                 "! ! -i", ""],
    "iptables": ["-A FIREWALL -i eth0 --protocol 6 ! --src 10.0.0.0/8 --dport 1000:2000 -j ACCEPT",
                 "-A FIREWALL --protocol 17 --sport ! 53 --src 1.2.3.4/32 -j",
                 "-A FIREWALL --protocol 0 -i ath0 -o br0 --dst 0.0.0.0/0",
                 "-A FIREWALL -m ipp2p --protocol 6", "-A FIREWALL --src 1.2.3.4/32"]}
FORWARDS = {"host": ["192.168.1.50", "10.0.0.9/32", ""], "proto": ["tcp", "udp", "icmp", ""],
            "port": ["8080", "1:2", ""], "dport": ["80", "1000:2000", ""],
            "src": ["0.0.0.0/0", "!1.2.3.4", "10.0.0.0/8", ""], "dst": ["1.1.1.1/32", ""],
            "devname": ["eth0", ""], "status": ["enabled", "disabled"]}
KEYS = """netmode ppp.status ppp.1.status ppp.1.name ppp.1.password system.height radio.1.freq
    radio.1.chanbw radio.1.txpower radio.1.polling_ff_dur radio.1.polling_ff_flex radio.1.ptpmode
    radio.1.center.1.freq radio.1.antenna.gain radio.1.cable.loss ntpclient.status
    ebtables.sys.fw.status ebtables.sys.fw6.status iptables.sys.fw.status
    iptables.sys.portfw.status iptables.sys.portfw.1.host iptables.sys.portfw.1.dport
    iptables.sys.portfw.1.port iptables.sys.portfw.1.src iptables.sys.portfw.1.status
    iptables.sys.portfw.02.host dhcpd.status dhcpd.1.status dhcpd.1.devname dhcpd.1.start
    dhcpc.status dhcpc.1.status dhcpc.1.devname netconf.1.role netconf.1.ip netconf.1.devname
    netconf.2.up netconf.2.devname netconf.3.role netconf.3.ip netconf.3.status
    netconf.10.devname wireless.1.ssid wireless.1.hide_ssid wireless.1.mode radio.1.mode
    radio.1.ieee_mode gui.language radio.countrycode radio.1.countrycode resolv.host.1.name
    users.1.name users.1.password unms.status radio.1.obey radio.1.reg_obey airview.status
    system.airview.status httpd.port discovery.status""".split()
# A boundary, and how its header writes it: the simulators must cut the body, or not, alike.
BOUNDARIES = [("----fz", "----fz")] * 6 + [("a", "a(b)c"), ("a:b", '"a:b"'), ("XX", '"XX'),
                                           ("a b", "a b"), ("a", "a;x=1")]
FILE_NAMES = ["f", "f", "copia-\u00f1.cfg", 'a\\"b', "a;b"]
FIRMWARES = ["UBNT WA.v8.7.21.1", "UBNT XC.v8.7.20", "UBNT", "x WA.v1.2.3", "UBNTWA.v8.7.20",
             "UBNT-WA.v8.7.20-beta third-party"]
PING = ["192.168.1.1", "8.8.8.8", "192.168.1.20", "x", "", "::1", " 1.1.1.1\x1c", "0.0.0.0"]
HOPS = ["1", "2", "3", "4", "0", "-1", "\u0661", "x", "", " 2 ", "99999999999999999999"]
MALFORMED = "(malformed)"             # (these are counted together, whatever their path)


def request(method, path, headers=(), body=None, ctype=FORM) -> bytes:
    raw = body.encode() if isinstance(body, str) else body
    head = f"{method} {path} HTTP/1.1\r\nHost: x\r\n"
    head += "".join(f"{k}: {v}\r\n" for k, v in headers)
    if raw is not None:
        head += f"Content-Type: {ctype}\r\nContent-Length: {len(raw)}\r\n"
    return head.encode("latin-1", "replace") + b"\r\n" + (raw or b"")


def config_text(cfg: dict) -> str:
    return "".join(f"{k}={v}\n" for k, v in cfg.items())


def without_passwords(cfg: dict) -> dict:
    """(which a device gives back masked)"""
    return {k: v for k, v in cfg.items() if not k.endswith(".password")}


class Client:
    """A seed's client: the flags of its device, its requests, and what it has learned."""

    def __init__(self, seed: int):
        self.r = r = random.Random(seed)
        self.version = r.choice([8, 8, 8, 6])
        self.user, self.password = r.choice(USERS)
        self.dhcp_ip = r.choice(["127.0.0.77", "127.0.0.77", "127.0.0.78"])
        self.ip = r.choice(["127.0.0.151"] * 4 + ["127.0.0.1"])
        self.flags = self._flags(seed)
        # (kicks and PPPoE sessions open windows of time, which this one waits for)
        self.slow = r.random() < 0.2
        self.headers: list[tuple[str, str]] = []      # its session
        self.logged_in = False                        # (airOS 6: a session starts without login)
        self.token = ""                               # airOS 6's, of its forms
        self.cfg: dict[str, str] = {}
        self.sent: dict[str, str] | None = None       # the last one of changed(), if it is another
        self.given_back = 0                           # how many of those the device has given back
        self.then: list = []                          # what shows what it has just changed

    def _flags(self, seed) -> list[str]:
        r = self.r
        flags = ["--airos", str(self.version), "--port", str(PORT), "--seed", str(seed),
                 "--restart", "0", "--airview-period", "0"]
        if self.ip != "127.0.0.1":
            flags += ["--mgmt-ip", self.ip]
        if r.random() < 0.4:
            flags += ["--mode", "router"]
        for flag, share in (("--station", 0.3), ("--advanced", 0.2), ("--web-follow", 0.3)):
            if r.random() < share:
                flags.append(flag)
        if self.version == 8:
            flags += r.choice([[], [], ["--first-setup"], ["--factory-password"],
                               ["--no-setup-wizard"]])
            flags += r.choice([[], [], ["--fw-update", "v8.7.20"], ["--fw-update", "offline"]])
            flags += r.choice([[]] * 4 + [["--emergency", str(code)] for code in range(4)])
        if self.user != "ubnt":
            flags += ["--user", self.user, "--password", self.password]
        if self.dhcp_ip != "127.0.0.77":
            flags += ["--dhcp-ip", self.dhcp_ip]
        test_time = r.choice([None, None, "0", "-5", "86400", "1000000000000"])
        return flags + (["--test-time", test_time] if test_time else [])

    # -- the pieces of a request: each gives what it is counted as, and its bytes --

    def get(self, path, **query):
        return path, request("GET", path + ("?" + urlencode(query) if query else ""), self.headers)

    def post(self, path, **form):
        return path, request("POST", path, self.headers, urlencode(form))

    def upload(self, path, field, text, **form):
        """A multipart POST with a file."""
        cut, written = self.r.choice(BOUNDARIES)
        parts = "".join(f'--{cut}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'
                        for k, v in form.items())
        parts += (f'--{cut}\r\nContent-Disposition: form-data; name="{field}"; '
                  f'filename="{self.r.choice(FILE_NAMES)}"\r\n'
                  f"Content-Type: application/octet-stream\r\n\r\n{text}\r\n--{cut}--\r\n")
        return path, request("POST", path, self.headers, parts,
                             f"multipart/form-data; boundary={written}")

    def changed(self) -> str:
        """The device's configuration with keys taken away or given odd values, rules of its
        firewall and other ports."""
        r, cfg = self.r, dict(self.cfg)
        for _ in range(r.randint(0, 7)):
            key = r.choice(r.choice([list(cfg) or KEYS, KEYS]))
            if r.random() < 0.25:
                cfg.pop(key, None)
            elif key.endswith((".status", ".up")) and r.random() < 0.5:
                cfg[key] = r.choice(["enabled", "disabled"])
            else:
                cfg[key] = r.choice(ODD)
        if r.random() < 0.5:
            table = r.choice(["ebtables" if cfg.get("netmode") == "bridge" else "iptables"] * 3
                             + list(RULES))
            # (with a number such as 03, the Python's listing fails)
            numbers = r.sample(["1", "2", "10", "11"], r.randint(1, 3))
            for n in numbers + (["03"] if r.random() < 0.1 else []):
                cfg[f"{table}.{n}.cmd"] = r.choice(RULES[table])
                if r.random() < 0.4:
                    cfg[f"{table}.{n}.status"] = r.choice(["enabled", "disabled", ""])
            cfg[f"{table}.sys.fw.status"] = "enabled"
        if r.random() < 0.2:
            cfg["iptables.sys.portfw.status"] = "enabled"
            for n in r.sample(["1", "2", "03", "10"], r.randint(1, 3)):
                for field, values in FORWARDS.items():
                    if r.random() < 0.7:
                        cfg[f"iptables.sys.portfw.{n}.{field}"] = r.choice(values)
        if r.random() < 0.12:
            cfg["httpd.port"] = "8099"
        if r.random() < 0.85:
            cfg["radio.status"] = "enabled"
        sent = without_passwords(cfg)
        self.sent = sent if sent != without_passwords(self.cfg) else None
        return config_text(cfg)

    # -- the requests --

    def next(self) -> tuple[str, bytes]:
        """The next request: what it is counted as, and its bytes."""
        r, x = self.r, self.r.random()
        then, self.then = self.then, []
        if then and r.random() < 0.6:
            return r.choice(then)()
        in_session = self.logged_in if self.version == 6 else bool(self.headers)
        if in_session and not self.cfg:
            return self.get("/getcfg.cgi" if self.version == 8 else "/cfg.cgi")
        if x < 0.05 or (not in_session and x < 0.7):
            return self.login()
        if x < 0.14:
            return MALFORMED, self.malformed()
        return self.airos8() if self.version == 8 else self.airos6()

    def shows(self, path) -> list:
        """The requests that show what one has changed, for the next to be one of them: at random
        alone, hardly a listing would have a rule in it."""
        get, post, token = self.get, self.post, self.token
        if self.version == 6:
            return {
                "/system.cgi": [lambda: post("/apply.cgi", token=token)],
                "/apply.cgi": [lambda: get("/status.cgi"), lambda: get("/pppinfo.cgi")],
            }.get(path, [])
        return {
            "/writecfg.cgi": [
                lambda: get("/api/firewall/user-rules"), lambda: get("/api/firewall/user-rules"),
                lambda: get("/api/firewall/port-forward"), lambda: get("/api/dhcp-server/leases"),
                lambda: get("/test_mode.cgi"), lambda: get("/status.cgi")],
            "/cfgupl.cgi": [lambda: post("/apply.cgi", x="1"), lambda: get("/getcfg.cgi")],
            "/fwupl.cgi": [lambda: post("/fwflash.cgi", do_update="1"),
                           lambda: get("/api/warnings")],
            "/sptest_action.cgi": [
                lambda: get("/sptest_action.cgi", action="status", ticket="7")],
        }.get(path, [])

    def login(self):
        r = self.r
        form = {"username": self.user, "password": self.password}
        if r.random() < 0.15:
            form["password"] = r.choice(["x", "", "\u00e9"])
        if r.random() < 0.3:
            form["uri"] = r.choice(["/status.cgi", "/\u00e9", "/\u4e2d", ""])
        if self.version == 6:
            return self.post("/login.cgi", **form)
        return "/api/auth", request("POST", "/api/auth", (), urlencode(form))

    def malformed(self) -> bytes:
        """Malformed HTTP, and what is well formed but odd."""
        r, mine = self.r, self.headers
        path = r.choice(["/status.cgi", "/getcfg.cgi", "/", "/api/auth", "/nothing", "/cfg.cgi"])
        version = r.choice(["2.0", "1", "x.y", "0.9", "1.1.1", "1.0"])
        length = r.choice(["x", "-1", "", " 3 ", "1_0", "+2"])
        quoted = [(k.lower(), f'"{v}"' if k == "Cookie" else v) for k, v in mine]
        login = {"username": self.user, "password": self.password}
        return r.choice([
            lambda: request(r.choice(["HEAD", "PUT", "OPTIONS", "get", "DELETE"]), path, mine),
            lambda: f"GET {path}\r\n".encode(),
            lambda: f"GET  {path} HTTP/1.1\r\n\r\n".encode(),
            lambda: f"GET {path} HTTP/{version}\r\n\r\n".encode(),
            lambda: b"\r\n",
            lambda: b"\r\nGET / HTTP/1.1\r\n\r\n",
            lambda: b"GARBAGE\r\n\r\n",
            lambda: request("GET", quote(path[:-1]) + "%" + r.choice(["2", "zz", "00", "C3%A9"]),
                            mine),
            lambda: request("GET", "http://h" + path, mine),
            lambda: request("GET", "/" + path, mine),
            lambda: request("GET", path + "?a=1;b=2&cc=%zz&&=&cc=84+0#frag", mine),
            lambda: request("GET", path, mine + mine),
            lambda: request("GET", path, [("Cookie", "a=b; =; x"), *mine]),
            lambda: request("GET", path, quoted),
            lambda: f"POST {path} HTTP/1.1\r\nContent-Length: {length}\r\n\r\nabc".encode(),
            lambda: request("POST", path, mine, urlencode([("username", "x"), *login.items()])),
            lambda: request("POST", path, mine, b"\xff\xfe=%ff&" + urlencode(login).encode()),
            lambda: request("POST", path, mine, json.dumps(login), "application/json"),
            lambda: request("POST", "/cfgupl.cgi", mine, "--b\r\n\r\nx\r\n--b--",
                            "multipart/form-data; boundary=b"),
            lambda: request("POST", "/cfgupl.cgi", mine, "x", "multipart/form-data"),
        ])()

    def airos8(self):
        r, get, post = self.r, self.get, self.post
        parts = ["", "### PART ###\n##WA.v8.7.19\n### PART ###\n", "### PART ###\r\n"]
        asks = [
            lambda: get("/status.cgi"), lambda: get("/status.cgi"), lambda: get("/support.cgi"),
            lambda: get("/getcfg.cgi"), lambda: get("/cfg.cgi"), lambda: get("/poll.cgi"),
            lambda: get("/changelog.md"), lambda: get("/ipscan.cgi"),
            lambda: get("/test_mode.cgi"), lambda: get("/airviewdata.cgi"),
            lambda: get("/api/info/public", **r.choice([{}, {"include_langs": "true",
                                                            "force_setup_data": "true"}])),
            lambda: get("/api/firewall/user-rules"), lambda: get("/api/firewall/port-forward"),
            lambda: get("/api/dhcp-server/leases"), lambda: get("/api/pppoe/info"),
            lambda: get("/api/warnings"), lambda: post("/api/warnings/dismiss"),
            lambda: get("/api/regdomain", cc=r.choice(ODD)),
            lambda: get("/survey.json.cgi", update=r.choice(["", "x", "last", "last"])),
            lambda: self.write(r.choice(["yes", "no", ""])),
            lambda: self.write(r.choice(["yes", "no", ""])),
            lambda: self.write("yes"),
            lambda: post("/apply.cgi", x="1"),
            lambda: post("/discard.cgi", testmode=r.choice(["yes", "no"])),
            lambda: self.upload("/cfgupl.cgi", "cfgfile", r.choice(parts) + self.changed()),
            lambda: self.upload("/fwupl.cgi", "fwfile", r.choice(FIRMWARES)),
            lambda: post("/fwflash.cgi", **r.choice([{"do_update": "1"}, {"discard": "1"}, {}])),
            lambda: post("/api/fw/update-check", force=r.choice(["yes", "no"])),
            lambda: post("/api/fw/download"), lambda: post("/api/fw/download-progress"),
            lambda: post("/api/fw/download-eula"),
            lambda: post("/api/regdomain/country", ccode=r.choice(
                ["484", "840", "724", "1", " 840 ", "x", "\u0668\u0664\u0660"])),
            lambda: self.new_password(),
            lambda: post("/api/unms/enable", unms_key=r.choice(
                ["", "wss://uisp.example.com+k", "\u00e9"])),
            lambda: post("/api/unms/disable"),
            lambda: post("/api/provmode", action=r.choice(["start", "stop", "x"])),
            lambda: post("/pingtest_action.cgi", ip_addr=r.choice(PING)),
            lambda: post("/api/traceroute", target=r.choice(
                ["8.8.8.8", "gateway.lan", "192.168.1.20", "1.1.1.1", "x"]), hop=r.choice(HOPS),
                resolve=r.choice(["yes", "no"])),
            lambda: self.speed_test(),
            lambda: post("/discovery.cgi", discover=r.choice(["y", "n"]), duration="500"),
            lambda: self.first_setup(),
            lambda: post("/reset.cgi", reset=r.choice(["yes", "no", "no"])),
            lambda: post("/reboot.cgi", reboot=r.choice(["yes", "no", "no"])),
            lambda: post("/api/pppoe/restart"),
        ]
        if self.slow:
            asks += [
                lambda: post("/stakick.cgi", staif=r.choice(["ath0", "ath0", "ath0", "x"]),
                             staid=r.choice([STATION, "ff:ff:ff:ff:ff:ff", "AA", ""])),
                lambda: post("/writecfg.cgi", cfgData=config_text({**self.cfg, **PPPOE})),
            ]
        return r.choice(asks)()

    def write(self, testmode):
        return self.post("/writecfg.cgi", cfgData=self.changed(), testmode=testmode)

    def new_password(self):
        """(The new one is the old one: the client goes on logging in.)"""
        r = self.r
        return self.post("/pwd.cgi", change="yes", ro=r.choice(["0", "1"]),
                         oldPwd=r.choice([self.password, "x"]), pwd=self.password)

    def speed_test(self):
        """(Of no seconds, or less: one that lasts tells how far the clock is.)"""
        r = self.r
        return self.get("/sptest_action.cgi", action=r.choice(
            ["remote", "start", "start", "status", "stop", "x"]), ticket=r.choice(
            ["7", "7", "7", "\u0667", "1000", "\u00b2", ""]), duration=r.choice(
            ["0", "0", "-5", "x"]), direction=r.choice(["tx", "rx", "dx", ""]),
            target="192.168.1.21", port="80", login=self.user,
            passwd=r.choice([self.password, "x"]))

    def first_setup(self):
        r = self.r
        form = {"device_setup": r.choice(["first", "cfg", "user"]), "username": self.user,
                "password": r.choice([self.password, self.password, "x"])}
        if r.random() < 0.8:
            form["new_ccode"] = r.choice(["484", "999", "x"])
        if r.random() < 0.7:
            form.update(new_username=self.user, new_password=self.password)
        if r.random() < 0.3:
            form["new_config"] = "##WA.v8.7.1\n### PART ###\n" + self.changed()
        return "/api/auth", request("POST", "/api/auth", (), urlencode(form))

    def airos6(self):
        r, get = self.r, self.get
        token = self.token if r.random() < 0.9 else "bad"

        def post(path, *forms):
            return self.post(path, token=token, **r.choice(forms or [{}]))

        def upload(text):
            button = r.choice([{"cfgupload": "1"}] * 5 + [{}])
            return self.upload("/system.cgi", "cfgfile", text, token=token, **button)
        asks = [
            lambda: get("/status.cgi"), lambda: get("/status.cgi"), lambda: get("/cfg.cgi"),
            lambda: get("/getboardinfo.sh"), lambda: get(r.choice(["/", "/index.cgi"])),
            lambda: get("/system.cgi"), lambda: get("/poll.cgi"), lambda: get("/cc_change.cgi"),
            lambda: get("/regdomain_by_country.cgi", chanbw=r.choice(
                ["20", "40", "5", "x", "", "99999999999999999999", "\u0662\u0660"]),
                country=r.choice(["484", "840", "724", "x", "1"])),
            lambda: upload(self.changed()), lambda: upload(self.changed()),
            lambda: post("/apply.cgi", {}, {}, {}, {"testmode": "on"}, {"testmode": "on"},
                         {"testmode": ""}),
            lambda: post("/apply.cgi", {}, {}, {"testmode": "on"}),
            lambda: post("/discard.cgi", {}, {"testmode": "on"}),
            lambda: get("/pppinfo.cgi"),
            lambda: post("/pppinfo.cgi", {"action": "restartppp"}, {"action": "x"}, {}),
            lambda: get("/reboot.cgi"),
            lambda: post("/reboot.cgi") if r.random() < 0.5 else get("/reboot.cgi"),
        ]
        if self.slow:
            asks += [lambda: upload(config_text({**self.cfg, **PPPOE}))] * 2
        return r.choice(asks)()

    def learn(self, path, answer: bytes) -> None:
        """Take its session, its token and its configuration from an answer."""
        head, _, body = answer.partition(b"\r\n\r\n")
        self.then = self.shows(path) if b" 200 " in head[:20] else []
        session = re.search(rb"AIROS_" + MAC.encode() + rb"=([0-9a-f]{32})", head)
        if session:
            self.headers = [("Cookie", f"AIROS_{MAC}={session.group(1).decode()}")]
            csrf = re.search(rb"X-CSRF-ID: (\w+)", head)
            if csrf:
                self.headers.append(("X-CSRF-ID", csrf.group(1).decode()))
        to = re.search(rb"\r\nLocation: (\S*)", head)
        if session or (to and to.group(1).startswith(b"/login.cgi")):
            self.logged_in = False
        elif path == "/login.cgi" and to:
            self.logged_in = True
        token = re.search(rb'name="token" value="(\w+)"', body)
        if token:
            self.token = token.group(1).decode()
        if b" 403 " in head[:20] and path not in ("/api/auth", MALFORMED):
            self.headers = []                         # (airOS 8: its sessions went with a reboot)
        if path == "/reset.cgi" and b" 200 " in head[:20]:
            self.user = self.password = "ubnt"
        if path in ("/getcfg.cgi", "/cfg.cgi") and b" 200 " in head[:20] and b"=" in body:
            text = body.decode("utf-8", "replace").rsplit("###\n", 1)[-1]
            # (a password that it masks is left out: the device keeps it, and the client gets in)
            self.cfg = dict(line.split("=", 1) for line in text.split("\n")
                            if "=" in line and not line.endswith(".password=-"))
            if self.sent is not None and without_passwords(self.cfg) == self.sent:
                self.sent = None
                self.given_back += 1


class Windows:
    """The states that a simulator leaves by itself a moment after a request: the two would leave
    them between different requests. What can see one waits until it is over in both."""

    SEES = {"kick": (b"/status.cgi", b"/support.cgi", b"/discovery.cgi", b"/stakick.cgi"),
            "survey": (b"/survey.json.cgi",),
            "ppp": (b"/status.cgi", b"/support.cgi", b"/api/pppoe/info", b"/pppinfo.cgi")}

    def __init__(self, version: int):
        # what puts PPPoE in a configuration: its right user or, on airOS 6, any of its keys (its
        # page tells the configuration of before for 2 seconds after the new one)
        self.mark, self.lasts = (b"customer", 1.0) if version == 8 else (b"ppp.", 2.0)
        self.pppoe = self.restarts = False
        self.over = dict.fromkeys(self.SEES, 0.0)

    def wait(self, raw: bytes) -> None:
        line = raw.split(b"\r\n\r\n", 1)[0]
        over = max((self.over[name] for name, paths in self.SEES.items()
                    if any(path in line for path in paths)), default=0.0)
        time.sleep(max(0.0, over - time.monotonic()))

    def opened(self, path: str, raw: bytes, answered: bool) -> None:
        """After a request, and both answers."""
        posted = raw.startswith(b"POST")
        self.pppoe |= posted and self.mark in raw
        # a POST may restart the device, and the first request after it, whichever it is, may end
        # a test of no seconds and restart it again
        if self.pppoe and (posted or self.restarts):
            self._open("ppp", self.lasts)
        self.restarts = posted or (self.restarts and not answered)
        if path == "/stakick.cgi":
            self._open("kick", 3.0)
        elif path == "/survey.json.cgi":
            self._open("survey", 1.0)

    def _open(self, name, seconds):
        self.over[name] = max(self.over[name], time.monotonic() + seconds + 0.3)


# -- in a network namespace -----------------------------------------------------------------------

class CannotCompare(Exception):
    """Exit code 2: what failed."""


def serve_requests(ip, port, command) -> None:
    """Inside the namespace: start one simulator, and send it each request of the standard input,
    [address, port, request]. Each line it writes is [answer, what went wrong, what the simulator
    has said of a panic], or {"failed": why}, and then there are no more: the first one says that
    the simulator is ready, then there is one for each request, and the last one comes when there
    are no more requests and the simulator has been ended. A panic ends it too."""
    def say(what):
        print(json.dumps(what), flush=True)
    try:
        up = subprocess.run(["ip", "link", "set", "lo", "up"], capture_output=True, text=True)
    except OSError as e:
        return say({"failed": f"ip: {e}"})
    if up.returncode:
        return say({"failed": f"ip link set lo up: {up.stderr.strip()}"})
    with tempfile.TemporaryFile() as errors:
        simulator = subprocess.Popen(command, stdin=subprocess.DEVNULL,
                                     stdout=subprocess.DEVNULL, stderr=errors)

        def end() -> bool:
            """End it; whether it had ended by itself."""
            simulator.kill()
            return simulator.wait() != -signal.SIGKILL

        def written() -> str:
            # (not with seek and read: the simulator writes where this file is at)
            size = os.fstat(errors.fileno()).st_size
            return os.pread(errors.fileno(), size, 0).decode("utf-8", "replace")

        def panic() -> str:
            """The first one that it has written, if any: whole, as it is ended first."""
            if not PANIC.search(written()):
                return ""
            end()
            text = written()
            return text[PANIC.search(text).start():].strip()[:2000]

        def has_ended() -> bool:
            """Whether it has ended, or is ending: its sockets close, and so its client has no
            answer, a moment before it can be waited for."""
            if simulator.poll() is None:
                with open(f"/proc/{simulator.pid}/stat", encoding="latin-1") as f:
                    flags = int(f.read().rpartition(")")[2].split()[6])
                if not flags & PF_EXITING:
                    return False
                simulator.wait()
            return True

        def tell(answer=b"", wrong="", last=False) -> bool:
            """Say a line; whether the simulator goes on."""
            ended = has_ended()
            if last:
                ended = end() or ended
            panicked = panic()
            if ended and not panicked:
                said = written().strip()[-2000:]
                say({"failed": f"the simulator ended with {simulator.returncode}: {said}"})
            else:
                say([answer.decode("latin-1"), wrong, panicked])
            return not (ended or panicked)
        try:
            late = time.monotonic() + PATIENCE
            while True:
                try:
                    socket.create_connection((ip, port), PATIENCE).close()
                    break
                except OSError as e:
                    if has_ended() or panic():
                        tell()
                        return
                    if time.monotonic() > late:
                        return say({"failed": f"the simulator does not listen: {e}"})
                    time.sleep(0.02)
            goes_on = tell()
            while goes_on and (line := sys.stdin.readline()):
                address, to_port, raw = json.loads(line)
                goes_on = tell(*exchange(address, to_port, raw.encode("latin-1")))
            if goes_on:
                tell(last=True)
        finally:
            end()


def exchange(ip, port, raw: bytes) -> tuple[bytes, str]:
    """The bytes that a request gets, and what went wrong other than having no answer."""
    out = b""
    try:
        with socket.create_connection((ip, port), PATIENCE) as s:
            try:
                s.sendall(raw)
                s.shutdown(socket.SHUT_WR)
            except OSError:
                pass                              # (closed before it read all, maybe answered)
            while chunk := s.recv(1 << 16):
                out += chunk
    except ConnectionRefusedError:
        return b"", REFUSED
    except ConnectionResetError:
        pass
    except TimeoutError:
        return out, f"nothing more in {PATIENCE} s"
    except OSError as e:
        return out, str(e)
    return out, ""


class Told(NamedTuple):
    """A line of serve_requests()."""
    answer: bytes
    wrong: str
    panic: str


class Simulator:
    """One of the two, in its namespace, from outside."""

    def __init__(self, name: str, command: list[str], ip: str):
        self.name = name
        # (-E -s, and not -I, which would not find _binary.py beside this script)
        inside = [sys.executable, "-E", "-s", os.path.abspath(__file__), "--inside", ip, str(PORT)]
        self.process = subprocess.Popen(["unshare", "-rn", *inside, *command], text=True,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE)

    def put(self, at, raw: bytes) -> None:
        try:
            self.process.stdin.write(json.dumps([*at, raw.decode("latin-1")]) + "\n")
            self.process.stdin.flush()
        except OSError:
            pass                                  # (it has ended: take() says why)

    def take(self) -> Told:
        line = self.process.stdout.readline()
        told = json.loads(line) if line else {"failed": self.process.stderr.read().strip()
                                              or "its namespace ended"}
        if isinstance(told, dict):
            raise CannotCompare(f"the {self.name} one: {told['failed']}")
        answer, wrong, panic = told
        return Told(answer.encode("latin-1"), wrong, panic)

    def finish(self) -> Told:
        """What it tells once it has no more requests and its simulator has ended."""
        try:
            self.process.stdin.close()
        except OSError:
            pass
        return self.take()

    def end(self) -> None:
        try:
            self.process.stdin.close()            # (its simulator ends with it)
        except OSError:
            pass
        self.process.stdout.close()               # (or it would wait to write an answer not taken)
        self.process.wait()
        self.process.stderr.close()


# -- what is compared ----------------------------------------------------------------------------

def _uptime(text):
    """(3 days or 2 hours, and what it has run; any other is a constant: None)"""
    return int(text) if any(0 <= int(text) - base < 3600 for base in (259200, 7200)) else None


def _local(text):
    return calendar.timegm(time.strptime(text, "%Y-%m-%d %H:%M:%S"))


def _countdown(days, hours, minutes, seconds):
    return int(days or 0) * 86400 + int(hours) * 3600 + int(minutes) * 60 + int(seconds)


# Where the clock writes a value: its name, what is around it, and its seconds. The byte counters
# are the ones that tell rx first: a PPPoE session's are constants, the other way round.
CLOCK = [(name, re.compile(pattern), seconds) for name, pattern, seconds in (
    ("uptime", r'(?<="uptime": )(\d+)', _uptime),
    ("rx_bytes", r'(?<="rx_bytes": )(\d+)(?=,\s+"tx_bytes": )', lambda n: int(n) / 250_000),
    ("tx_bytes", r'(?<="tx_bytes": )(\d+)(?=,\s+"rx_pps": |\s*\})', lambda n: int(n) / 500_000),
    ("time", r'(?<="time": ")(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d)(?=")', _local),
    ("last_sync", r'(?<="last_sync": ")(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d)(?=")', _local),
    ("timestamp", r'(?<="timestamp": )(\d+)', lambda n: int(n) / 1000),
    ("time_left", r'(?<="time_left": )([1-9]\d*)', int),
    ("timeout", r'(?<="timeout": )(\d+)', int),
    ("PPPoE's duration", r'(?<="dns2": "100\.64\.0\.54", "duration": )(\d+)', int),
    ("PPPoE's countdown", r"(?<=<td>)(?:(\d+) days? )?(\d\d):(\d\d):(\d\d)(?=</td>)",
     _countdown),
    ("the uptime file", r"(?<=\n<uptime> )(\d+)(?=\n)", int),
)]
WRAP = 2 ** 32 / 1000                 # the seconds at which `timestamp` starts again


def unpacked(body: bytes) -> str:
    """/support.cgi's archive as text: its names, types, modes, owners and contents."""
    out = []
    with tarfile.open(fileobj=io.BytesIO(gzip.decompress(body))) as tar:
        for member in tar:
            data = tar.extractfile(member).read().decode("latin-1") if member.isfile() else ""
            if member.name.endswith("/uptime"):
                data = f"\n<uptime> {data}"
            owner = f"{member.uid}:{member.gid} {member.uname!r}:{member.gname!r}"
            out.append(f"{member.name} {member.type!r} {member.mode:o} {owner}\n{data}")
    return "\n".join(out)


def without_its_time(backup: str, clock: list) -> str:
    """airOS 8's /cfg.cgi with no time in its first part, nor the md5 that follows it (if it is
    the one of that part)."""
    found = re.match(r"### PART ###\n(## (\d+)\n(?:#.*\n)*?)#([0-9a-f]{32})\n(?=### PART)", backup)
    if not found:
        return backup
    head = "".join(line[1:] for line in found.group(1).splitlines(keepends=True))
    if hashlib.md5(head.encode("latin-1")).hexdigest() != found.group(3):
        return backup
    clock.append(("the backup's time", int(found.group(2))))
    rest = found.group(1).split("\n", 1)[1]
    return f"### PART ###\n## <clock>\n{rest}#<its md5>\n{backup[found.end():]}"


def comparable(answer: bytes, wrong: str, is_head: bool) -> tuple[str, str, list]:
    """An answer as it is compared: its status (or why it has none), its text and the values of
    the clock that were in it, each with its name and in seconds."""
    if wrong:
        return wrong, f"({wrong}) {answer.decode('latin-1')}", []
    if not answer:
        return NO_ANSWER, f"({NO_ANSWER})", []
    head, body = "", answer
    if answer.startswith(b"HTTP/"):               # (HTTP/0.9 has no head)
        raw, _, body = answer.partition(b"\r\n\r\n")
        head = raw.decode("latin-1")
    text, clock = body.decode("latin-1"), []
    if body.startswith(b"\x1f\x8b"):
        text = unpacked(body)
    text = without_its_time(text, clock)
    for name, pattern, seconds in CLOCK:
        def value(found, name=name, seconds=seconds):
            value = seconds(*found.groups())
            if value is None:
                return found.group()
            clock.append((name, value))
            return "<clock>"
        text = pattern.sub(value, text)

    def length(found):
        if int(found.group(2)) == len(body):
            return found.group(1) + "<its body's>"
        return f"{found.group()} (WRONG: its body has {len(body)})"
    head = re.sub(r"(?mi)^((?:date|server): ).*?(?=\r?$)", r"\1<any>", head)
    if not is_head:
        head = re.sub(r"(?mi)^(content-length: )(\d+)", length, head)
    status = head.split(" ")[1] if " " in head else "0.9"
    return status, f"{head}\n\n{text}", clock


def read(answer: bytes, wrong: str, is_head: bool) -> tuple[str, str, list]:
    """What `comparable` gives or, for an answer that it cannot read, why."""
    try:
        return comparable(answer, wrong, is_head)
    except Exception as e:                        # (a broken archive, a month 13…: any bytes)
        return UNREADABLE, f"{type(e).__name__}: {e}", []


def difference(theirs, ours) -> str | None:
    """What differs between two answers as `read` gives them, the Python's and the Rust's."""
    unreadable = [f"the {name} answer cannot be read: {why}" for name, (status, why, _)
                  in (("Python", theirs), ("Rust", ours)) if status == UNREADABLE]
    if unreadable:
        return "\n".join(unreadable)
    (_, a, clock_a), (_, b, clock_b) = theirs, ours
    if a != b:
        at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        around = slice(max(0, at - 200), at + 200)
        return (f"they differ at character {at}:\n  Python: {a[around]!r}\n"
                f"  Rust:   {b[around]!r}")
    for (name, x), (_, y) in zip(clock_a, clock_b):
        apart = abs(x - y)
        if name == "timestamp":
            apart = min(apart, abs(apart - WRAP))
        if apart > MARGIN:
            return (f"{name}, which the clock writes, is {round(apart)} s away: {round(x)} s in "
                    f"the Python's answer, {round(y)} s in the Rust's")
    if "(WRONG: " in a.split("\n\n", 1)[0]:
        return "both have a Content-Length that is not their body's"
    if "nothing more in" in theirs[0]:
        return f"neither has answered in {PATIENCE} s"
    return None


# -- a device -----------------------------------------------------------------------------------

class Sent(NamedTuple):
    """A request, and what came of it."""
    step: int
    at: tuple[str, int]
    raw: bytes
    told: list[Told]                              # (the Python's and the Rust's)


class Result:
    def __init__(self, seed, client):
        self.seed, self.client = seed, client
        self.counts = collections.Counter()       # by path (or MALFORMED) and status
        self.pages = collections.Counter()        # the 200s of both, by the path that was asked for
        self.digest = hashlib.sha256()
        self.last: Sent | None = None             # the last request, if there was any
        self.difference: str | None = None        # (after the last request)
        self.failed: str | None = None


def run_device(seed: int, steps: int, rust_flags: list[str], journals: str | None) -> Result:
    client = Client(seed)
    result = Result(seed, client)
    sims = []
    journal = os.path.join(journals, f"{seed}.jsonl") if journals else None
    if journal:
        rust_flags = [*rust_flags, "--journal", journal]
    try:
        for name, command in (("Python", [*PYTHON_SIM, *client.flags]),
                              ("Rust", [RUST_SIM, *client.flags, *rust_flags])):
            sims.append(Simulator(name, command, client.ip))
        compare(client, sims, steps, result)
    except CannotCompare as e:
        result.failed = str(e)
    finally:
        for sim in sims:
            sim.end()
    if journal and not result.failed:
        wrong = without_ignored(journal)
        # (one that panicked before its first request may have left none: the panic's doing)
        result.failed = None if result.difference and not result.last else wrong
    return result


def without_ignored(journal: str) -> str | None:
    """Take the IGNORED fields out of a journal; what is wrong with it, if it cannot be read or its
    lines are not numbered from 1."""
    try:
        with open(journal, encoding="utf-8") as f:
            entries = [json.loads(line) for line in f]
        if [entry["seq"] for entry in entries] != list(range(1, len(entries) + 1)):
            return f"the numbers of {journal} are not 1 to {len(entries)}"
        with open(journal, "w", encoding="utf-8") as f:
            for entry in entries:
                kept = {name: value for name, value in entry.items() if name not in IGNORED}
                f.write(json.dumps(kept) + "\n")
    except (OSError, ValueError, KeyError, TypeError) as e:  # (no file, a broken line, no seq)
        return f"its journal {journal} cannot be read: {type(e).__name__}: {e}"
    return None


def asked(raw: bytes) -> str:
    """The path of a request's first line, with no query."""
    words = raw.split(b"\r\n", 1)[0].split(b" ")
    return words[1].split(b"?", 1)[0].decode("latin-1") if len(words) > 1 else ""


def panicked(told: list[Told]) -> str | None:
    """The Rust one's panic, as a difference."""
    return f"the Rust simulator panicked:\n{told[1].panic}" if told[1].panic else None


def compare(client: Client, sims, steps: int, result: Result) -> None:
    r, windows = client.r, Windows(client.version)
    here, silent = (client.ip, PORT), 0
    result.difference = panicked([sim.take() for sim in sims])      # (they are ready)
    for step in range(steps):
        if result.difference or silent == LOST:   # (after a difference, it would only be repeated)
            break
        path, raw = client.next()
        # now and then, more often once it is lost, somewhere it may have been or have gone
        at = here
        if r.random() < (0.5 if silent else 0.05):
            at = r.choice([(client.ip, PORT), (client.ip, 8099), (client.ip, 80),
                           (client.dhcp_ip, PORT), ("127.0.0.9", PORT)])
        result.digest.update(json.dumps([at, raw.decode("latin-1")]).encode())
        windows.wait(raw)
        for sim in sims:
            sim.put(at, raw)
        told = [sim.take() for sim in sims]
        result.last = Sent(step, at, raw, told)
        theirs, ours = (read(t.answer, t.wrong, raw.startswith(b"HEAD")) for t in told)
        result.counts[path, theirs[0]] += 1
        result.difference = panicked(told) or difference(theirs, ours)
        if result.difference:
            continue
        if theirs[0] == "200":
            result.pages[asked(raw)] += 1
        answered = theirs[0] not in (NO_ANSWER, REFUSED)
        windows.opened(path, raw, answered and path != MALFORMED)
        if answered:
            here, silent = at, 0
            client.learn(path, told[0].answer)
        else:
            silent += 1
    if not result.difference:
        result.difference = panicked([sim.finish() for sim in sims])


# -- the command line ------------------------------------------------------------------------------

def shown(data: bytes, limit=3000) -> str:
    text = data.decode("utf-8", "backslashreplace").replace("\r\n", "\n")
    text = "".join(c if c.isprintable() or c == "\n" else repr(c)[1:-1] for c in text)
    more = f"\n(… {len(text) - limit} characters more)" if len(text) > limit else ""
    return "    " + (text[:limit] + more).rstrip("\n").replace("\n", "\n    ")


def report_difference(result: Result, args) -> None:
    again = ["python3", "tests/compare_sims.py", "--seed", str(result.seed), "--devices", "1"]
    again += ["--steps", str(args.steps)] if args.steps != STEPS else []
    again += [f"--rust-flags={args.rust_flags}"] if args.rust_flags else []
    binary = os.environ.get("AIROS_SIM_BIN")
    sent = result.last
    print(f"\nDIFFERENCE: seed {result.seed}, " + (
        f"request {sent.step + 1}, to {sent.at[0]}:{sent.at[1]}" if sent
        else "before the first request"))
    print("flags:", shlex.join(result.client.flags))
    if sent:
        print(f"request:\n{shown(sent.raw)}")
        for name, (answer, wrong, _) in zip(("Python", "Rust"), sent.told):
            print(f"the {name} answer:\n"
                  + (shown(answer) if answer else f"    ({wrong or NO_ANSWER})"))
    print(result.difference)
    print("again:", (f"AIROS_SIM_BIN={shlex.quote(binary)} " if binary else "") + shlex.join(again))


def pages(devices: list[Result]) -> set[str]:
    """What has given a 200 in any of them."""
    return {path for result in devices for path, count in result.pages.items() if count}


def given_back(devices: list[Result]) -> int:
    """How many of them gave back a configuration that they were sent."""
    return sum(result.client.given_back > 0 for result in devices)


def not_reached(results: list[Result]) -> list[str]:
    """What a run as long as CI's had to reach, and did not."""
    out = []
    for version, wanted in PAGES.items():
        devices = [result for result in results if result.client.version == version]
        got = pages(devices)
        out += [f"airOS {version}: no 200 for {path}" for path in wanted if path not in got]
        if not given_back(devices):
            out.append(f"airOS {version}: no device gave back a configuration that it was sent")
    return out


def report(results: list[Result], seconds: float) -> None:
    """The requests by version, path and status, and the devices by flag."""
    flags = collections.Counter()
    for version in (8, 6):
        counts = collections.defaultdict(collections.Counter)
        devices = [result for result in results if result.client.version == version]
        for result in devices:
            for (path, status), count in result.counts.items():
                counts[path][status] += count
            flags.update(flag for flag in result.client.flags if flag.startswith("--"))
        total = sum(sum(statuses.values()) for statuses in counts.values())
        reached = len(pages(devices) & set(PAGES[version]))
        print(f"airOS {version}: {len(devices)} devices, {total} requests; a 200 from {reached} of "
              f"its {len(PAGES[version])} pages, and {given_back(devices)} devices that gave back "
              "a configuration they were sent")
        for path, statuses in sorted(counts.items()):
            print(f"  {path:<30}", ", ".join(f"{status}: {count}"
                                              for status, count in sorted(statuses.items())))
    print("devices by flag:", ", ".join(f"{flag} {count}" for flag, count in sorted(flags.items())))
    digest = hashlib.sha256(b"".join(result.digest.digest() for result in results)).hexdigest()
    total = sum(sum(result.counts.values()) for result in results)
    print(f"{total} requests to {len(results)} devices in {seconds:.0f} s; their digest: {digest}")


def verdict(results: list[Result], args) -> int:
    """Say what differs, what could not be compared and what was not reached; the exit code."""
    different = [result for result in results if result.difference]
    failed = [result for result in results if result.failed]
    for result in different[:5]:
        report_difference(result, args)
    if different:
        seeds = ", ".join(str(result.seed) for result in different)
        print(f"\n{len(different)} of {len(results)} devices differ: seeds {seeds}")
    for result in failed[:5]:
        print(f"cannot compare: seed {result.seed}, {result.failed}\n  flags: "
              + shlex.join(result.client.flags), file=sys.stderr)
    if different and sys.version_info[:2] != PYTHON:
        print("(this is Python {}.{}, and the Rust simulator follows {}.{}: http.server's error "
              "pages differ)".format(*sys.version_info[:2], *PYTHON))
    missing = []
    if args.devices >= SEEDS and args.steps >= STEPS:
        missing = not_reached(results)
    else:
        print(f"(shorter than CI's run, of {SEEDS} devices and {STEPS} requests: no page was "
              "required, nor a configuration given back)")
    if failed:
        print(f"{len(failed)} of {len(results)} devices could not be compared", file=sys.stderr)
        return 2
    if different:
        return 1
    if missing:
        print("no difference, but it did not get where it must:\n  " + "\n  ".join(missing),
              file=sys.stderr)
        return 2
    print("no difference")
    return 0


def main() -> int:
    if sys.argv[1:2] == ["--inside"]:
        serve_requests(sys.argv[2], int(sys.argv[3]), sys.argv[4:])
        return 0
    ap = argparse.ArgumentParser(
        description="Compare the Python simulator with the Rust one on random requests.")
    ap.add_argument("--seed", type=int, default=0, help="the first device's (default 0)")
    ap.add_argument("--devices", type=int, default=SEEDS,
                    help=f"how many, one for each seed from that one (default {SEEDS})")
    ap.add_argument("--steps", type=int, default=STEPS,
                    help=f"the most requests to each device (default {STEPS})")
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 1,
                    help="how many devices at a time (default: the computer's cores)")
    ap.add_argument("--rust-flags", default="", metavar="FLAGS",
                    help="more flags for the Rust simulator alone, to see the comparison fail")
    ap.add_argument("--journals", metavar="DIR",
                    help="keep there the Rust simulator's journal of each seed, without what no "
                    "two runs share: `diff -r` compares the folders of two binaries")
    args = ap.parse_args()
    if min(args.devices, args.steps, args.jobs) < 1:
        ap.error("--devices, --steps and --jobs are 1 or more")
    if args.journals:
        args.journals = os.path.abspath(args.journals)
        os.makedirs(args.journals, exist_ok=True)
        if os.listdir(args.journals):             # (another run's would pass for this one's)
            ap.error(f"--journals: {args.journals} is not empty")
    missing = [tool for tool in ("unshare", "ip") if not shutil.which(tool)]
    if missing or not os.access(RUST_SIM, os.X_OK):
        print(f"cannot compare: there is no {missing[0] if missing else RUST_SIM}",
              file=sys.stderr)
        return 2
    print(f"the Rust simulator: {_binary.described(RUST_SIM)}", flush=True)
    old = None if os.environ.get("AIROS_SIM_BIN") else _binary.outdated(RUST_SIM)
    if old:
        print(f"cannot compare: {old}", file=sys.stderr)
        return 2
    started, rust_flags = time.monotonic(), shlex.split(args.rust_flags)
    pool = ThreadPoolExecutor(args.jobs)
    try:
        results = list(pool.map(
            lambda seed: run_device(seed, args.steps, rust_flags, args.journals),
            range(args.seed, args.seed + args.devices)))
    finally:
        pool.shutdown(cancel_futures=True)        # (Ctrl+C: no more devices)
    report(results, time.monotonic() - started)
    return verdict(results, args)


if __name__ == "__main__":
    try:
        code = main()
    except Exception:                             # (1 would say that they differ)
        traceback.print_exc()
        code = 2
    sys.exit(code)
