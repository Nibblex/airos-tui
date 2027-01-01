#!/usr/bin/env python3
"""Compare what the Python program and the Rust one send for the same search (E02-REQ-50 to 52) and
through the same steps of their screens (E03-REQ-144 to 149).

usage: python3 tests/compare_journals.py [--rust COMMAND] [CASE ...]

Each case runs `airos-tui` with both, against the same simulated antenna, and compares the journals
of what each one sent: every request with its headers, in order, and every datagram. It does not
look at what they print (compare_programs.py), nor at what the simulator answers (compare_sims.py).

Two sequences are compared of each journal, each in its order: the requests and the datagrams. Two
threads send them, so their mix says nothing. Each entry must be the same but for what the contract
lists (C12, in E02's contract.yaml), and for nothing else: each line of it is beside what does it,
from KINDS on. Where a case has another web beside the antenna's, each one has a journal, and each
is compared apart.

Two programs that send nothing send the same, so a case also says how both must end and which
entries each journal must hold. With one or more CASE, only the cases whose names hold one of them
run.

A case of JOURNEYS goes through the screens of both, each in a tmux of its own, by steps: the keys
of each program and the text that its screen then shows (C21, in E03's contract.yaml). A step may
change the simulator before its keys, through its control API, and say how long its screen stays
open. A journey may start with recent devices, the same ones for both. The journal of each one is
cut where each step ends, and compared step by step:
- in a step that is not live, the same requests in the same order;
- in a live one, the same distinct requests, each first in the same order, and the mean time
  between two equal ones within NEAR; with fewer than LEAST requests in either journal, it says
  nothing of what goes on, and nothing was compared;
- once the differences that the step names (DIFFERENCES), and no other, were taken out. One that is
  named and is not there is a difference too.
Two steps with nothing in them are equal, so a step that searches says of which kind each journal
must have an entry there: with none, nothing was compared.
The journeys run one at a time, once the searches are done, as their seconds are compared. The last
step of each one leaves both programs.

Each program of each case runs in a network namespace of its own (unshare -rn), with only
127.0.0.0/8 and a Rust simulator of its own, with the same flags and --seed. Nothing leaves this
computer (INV-3). The simulator has no HTTPS and is always an antenna, so tls_front.py stands before
it where a case or a journey asks over HTTPS, and a web that only sends to its HTTPS, or that is no
antenna, is the script's own, which writes its requests as the simulator does (C2).

The Rust program is rust/'s debug build, or AIROS_TUI_BIN, and the simulator the debug build, or
AIROS_SIM_BIN. The first lines say which, and when each was built. Both must be today's code
(_binary.py): with a source newer than one of them, nothing is compared. --rust COMMAND runs that in
the Rust program's place, from the repository's root: "python3 -m airos_tui" must be equal, and a
copy of it that sends a header in another place must not. A COMMAND that starts with a Python has
the Python's keys, and then no journey has a named difference.

Exit code: 0, no difference; 1, they differ: the first entries of each kind that do, with both
lines, and how many more; 2, it could not compare: a journal without an entry that its case or its
step names, or with too few in a live step, or that cannot be read, another exit code, a text that a
step waits for and does not come, with the screen that there is, a simulator that does not listen or
ended by itself, a binary that is old or is not there, or unshare, ip or openssl missing or not
allowed, or tmux or dialog for a journey.
With several, 2 goes first, and all are told. Ctrl+C leaves nothing behind, and ends it with 130.
"""
from __future__ import annotations

import argparse
import difflib
import http.client
import itertools
import json
import os
import re
import shlex
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple
from urllib.parse import parse_qsl

import _apart
import _binary
import tls_front
from _apart import DISCOVERY, PATIENCE, PYTHON_TUI, QUERY, RUST_SIM, RUST_TUI

SEED = 1
SHOWN = 3                             # the entries of each kind that are told, where more differ
ANTENNA, LOOPBACK = "127.0.0.20", "127.0.0.1"     # the simulator's web, and its discovery
ANOTHER = "127.0.0.21"                # where its discovery answers too, in a journey
RECENT = "127.0.0.30"                 # a recent device, which nobody asks for anything
# The ports at ANTENNA of another web than the simulator's, of the TLS front, of nobody, and of the
# simulator's where it is not at 80
OTHER, FRONT, CLOSED, ELSEWHERE = 8080, 8443, 8079, 8090
SENDS_TO_HTTPS = (f"HTTP/1.1 302 Found\r\nLocation: https://{ANTENNA}:{FRONT}/\r\n"
                  "Content-Length: 0\r\n\r\n")
NO_ANTENNA = "HTTP/1.1 200 OK\r\nServer: other\r\nContent-Length: 0\r\n\r\n"
SIMULATORS, OTHERS = "the simulator's journal", "the other web's journal"
# The TLS of airOS 6.3.26's web, as tls_front.context takes it: no other version nor cipher
AIROS_6_TLS = ["rsa2048", "1.2", "1.2", "ECDHE-RSA-AES256-GCM-SHA384"]
SPECTRUM = "/airviewdata.cgi"
NEAR = 0.2                            # how much two mean times may differ, of the Python's
LEAST = 3                             # the requests of a live step in each journal, at least
QUIET = 0.5                           # the seconds with no request after which a step is over


class Case(NamedTuple):
    name: str
    args: list[str]                   # of both programs
    code: int                         # the exit code of both
    must_have: dict[str, list[dict]]  # the entries that each journal must hold (what each is like)
    airos: int = 8                    # the simulator's version
    port: int = 80                    # and its port at ANTENNA
    front: int | None = None          # the port at ANTENNA of a TLS front before it
    other: str | None = None          # what another web, at OTHER, answers to every request
    discovery: list[str] = []         # where the simulator answers discovery: LOOPBACK and others
    seed: int | None = SEED


def asks(port: int, host: str, path: str = "/api/info/public") -> dict:
    """What a request of the search is like, at that port of the antenna, with that Host."""
    return {"kind": "http", "at": f"{ANTENNA}:{port}", "method": "GET", "path": path,
            "headers": [["host", host]]}


def query(ip: str) -> dict:
    """What a datagram of discovery is like, to that address."""
    return {"kind": "udp", "at": f"{ip}:{DISCOVERY}", "data": QUERY, "answered": True}


# (nobody answers discovery in these, and --timeout is only its time: the requests have their own)
ACTIVE = ["--active-scan", "--target", ANTENNA, "--timeout", "1"]
CASES = [
    *(Case(f"airOS {airos}, over HTTP at the usual ports", ACTIVE, 0,
           {SIMULATORS: [asks(80, ANTENNA)]}, airos) for airos in (8, 6)),
    *(Case(f"airOS {airos}, over HTTPS at the usual ports", ACTIVE, 0,
           {SIMULATORS: [asks(80, f"{ANTENNA}:443")]}, airos, front=443) for airos in (8, 6)),
    *(Case(f"airOS {airos}, over HTTPS at another port", [*ACTIVE, "--ports", str(FRONT)], 0,
           {SIMULATORS: [asks(80, f"{ANTENNA}:{FRONT}")]}, airos, front=FRONT) for airos in (8, 6)),
    Case("a closed port before the antenna's", [*ACTIVE, "--ports", f"{CLOSED},{ELSEWHERE}"], 0,
         {SIMULATORS: [asks(ELSEWHERE, f"{ANTENNA}:{ELSEWHERE}")]}, port=ELSEWHERE),
    Case("a web that only sends to its HTTPS", [*ACTIVE, "--ports", str(OTHER)], 0,
         {OTHERS: [asks(OTHER, f"{ANTENNA}:{OTHER}")],
          SIMULATORS: [asks(ELSEWHERE, f"{ANTENNA}:{FRONT}")]},
         port=ELSEWHERE, front=FRONT, other=SENDS_TO_HTTPS),
    Case("a web that is no antenna", [*ACTIVE, "--ports", str(OTHER)], 1,
         {OTHERS: [asks(OTHER, f"{ANTENNA}:{OTHER}"), asks(OTHER, f"{ANTENNA}:{OTHER}", "/")]},
         port=ELSEWHERE, other=NO_ANTENNA),
    Case("discovery of one address", ["--discover", "--target", LOOPBACK, "--timeout", "10"], 0,
         {SIMULATORS: [query(LOOPBACK)]}, discovery=[LOOPBACK]),
    Case("discovery of a range where two answer",
         ["--discover", "--target", "127.0.0.0/29", "--timeout", "15"], 0,
         {SIMULATORS: [query(LOOPBACK), query("127.0.0.2")]}, discovery=[LOOPBACK, "127.0.0.2"]),
    Case("discovery and the active search together",
         ["--discover", "--active-scan", "--target", ANTENNA, "--timeout", "10"], 0,
         {SIMULATORS: [asks(80, ANTENNA), query(ANTENNA)]}, discovery=[LOOPBACK, ANTENNA]),
]


# -- the journeys --------------------------------------------------------------------------------

class Keys(NamedTuple):
    """What a program is told in a step, as _apart.Terminal types it, and the text that its screen
    shows once it is there: with none, the program ends; or, with no key either, the step is not
    that program's."""
    keys: list[str]
    there: str | None = None


class Step(NamedTuple):
    name: str
    python: Keys
    rust: Keys
    differs: list[str] = []           # which of DIFFERENCES it has
    stays: float = 0                  # the seconds that its screen stays open, if it is not live
    live: float | None = None         # and if it is
    ends: str | None = None           # of which path is the read that ends it, if not of any
    before: list[tuple[str, dict]] = []    # what the simulator's control API is asked, first of all
    searches: str | None = None       # which of KINDS each journal must have in it, if it searches


class Journey(NamedTuple):
    name: str
    args: list[str]                   # of both programs
    steps: list[Step]
    airos: int = 8
    password: str | None = None       # AIROS_PASSWORD
    recent: list[dict] = []           # what recent.json has, if there is one
    front: int | None = None          # the port at ANTENNA of a TLS front before the simulator
    tls: list[str] = []               # what that one offers, as tls_front.context takes it


USER, PASSWORD = "ubnt", "ubnt"       # the simulator's
KNOWN = ["--user", USER, "--http", ANTENNA]
BY_ITS_ADDRESS = ["--user", USER, ANTENNA]       # (over HTTPS, if it has it)
# What the screens show: the Python's main menu, and the keys of the Rust's list, Status and panel
MENU, LIST, STATUS, PANEL = "Unapplied changes: 0", "Esc exit", "Esc back", "Esc disconnect"
CLEAR = "Unencrypted connection"
# The address that a field has is taken out: dialog's with C-u, a key that the Rust's has not
PYTHON_ADDRESS = ["?IP or name of the device", "C-u", f"={ANTENNA}", "Enter"]
RUST_ADDRESS = ["?" + LIST, "Enter", "?IP or name of the device", *["BSpace"] * 20, f"={ANTENNA}",
                "Enter"]
# (with recent devices, the Python opens on a menu of them; the Rust's focus is on the first one)
A_RECENT_ONE = Step("the recent devices", Keys([], RECENT), Keys([], RECENT))
NOT_THAT_ONE = Step("another address", Keys(["=n", "Enter", *PYTHON_ADDRESS], CLEAR),
                    Keys([RUST_ADDRESS[0], "Down", *RUST_ADDRESS[1:]], CLEAR))
AN_ADDRESS = Step("an address", Keys(PYTHON_ADDRESS, CLEAR), Keys(RUST_ADDRESS, CLEAR))
HTTP_TAKEN = Step("HTTP taken", Keys(["Left", "Enter"], "User:"),
                  Keys(["Left", "Enter"], f"─ Connect to {ANTENNA} ─"))
# (the Rust opens Status by itself, so what it reads there would fall on either side of a cut: the
# password and Status are one step)
AND_STATUS = {"differs": ["daily_check", "status_every_second"], "stays": 3}
CONNECTING = Step("connecting, and Status", Keys(["?" + MENU, "Enter"], "Status · "),
                  Keys([], STATUS), **AND_STATUS)
THE_PANEL = Step("the panel", Keys(["Escape"], MENU), Keys(["Escape"], PANEL))
# (any key leaves a live screen of the Python's, for the menu that it came from)
TOOLS, VIEWS = "The tools of the web", "choose a view"


def alignment(row: int) -> Step:
    """From Status to Alignment, so many rows under it in the Rust's panel."""
    return Step("Alignment",
                Keys(["Escape", "?" + MENU, "=t", "Enter", "?" + TOOLS, "=a", "Enter"], "best "),
                Keys(["Escape", "?" + PANEL, *["Down"] * row, "Enter"], "below the best"), live=3)


# The same spectrum each time: the Python takes a while to work out a new one, and then asks later
AIRVIEW = Step("airView", Keys(["Escape", "?" + TOOLS, "=e", "Enter", "?" + VIEWS, "Enter"],
                               "Waveform View · "),
               Keys(["Escape", "?" + PANEL, "Down", "Enter"], "Waveform View · "), live=10,
               ends=SPECTRUM, before=[("state", {"set": {"airview_period": 3600}})])
RUST_LEAVES = Keys(["Escape", "?" + PANEL, "Escape", "?Disconnect from", "Left", "Enter",
                    "?" + LIST, "Escape"])
LEAVING = Step("leaving", Keys(["Escape", "?" + MENU, "Escape"]), RUST_LEAVES)
FROM_TOOLS = ["Escape", "?" + TOOLS, "Escape", "?" + MENU, "Escape"]
LEAVING_TOOLS = LEAVING._replace(python=Keys(FROM_TOOLS))
FORGETS = ("state", {"sessions": {"clear": True}})
# The searches. What the last one found is in sight as the next one starts: its progress goes first.
LOOKING, FOUND = "?Looking for Ubiquiti antennas on", "device(s) on"
NOBODY = f"No airOS antenna answered on {ANTENNA}."
PYTHON_NOWHERE = ["?IP or name of the device", "C-u", "Enter"]
RUST_NOWHERE = ["?" + LIST, "Enter", "?IP or name of the device", *["BSpace"] * 20, "Enter"]


def hears(ip: str) -> tuple[str, dict]:
    """The simulator hears discovery at that address, and answers if its configuration says so."""
    return "call", {"name": "serve_discovery", "args": [ip, DISCOVERY]}


SILENT = ("state", {"cfg": {"running": {"discovery.status": "disabled"}}})
THE_PASSWORD = Step(
    "the password, and Status",
    Keys(["Enter", f"?Password of {USER}", f"={PASSWORD}", "Enter", "?" + MENU, "Enter"],
         "Status · "),
    Keys(["Enter", f"={PASSWORD}", "Enter"], STATUS), **AND_STATUS)
# (its data, which both have read already, and then the connection to it)
ITS_DATA = Step("its data", Keys(["Enter"], "Addresses"), Keys(["Enter"], "Addresses"))
CONNECT = Step("connecting to it", Keys(["Enter"], CLEAR), Keys(["Enter"], CLEAR))
# The stations. The Rust's list of before is under the progress of a reading: its keys, of the row
# with the focus, are there only once it is over, as the Python's menu
READING, AGAIN = "?Reading the stations…", "Read them again"
ON_A_STATION, ON_AGAIN = "Enter open", "Enter read"
ON_AIROS_6 = [CONNECTING._replace(differs=["status_every_second"]), alignment(1), LEAVING_TOOLS]
JOURNEYS = [
    Journey("a recent device, and then another one, up to airView", [], [
        A_RECENT_ONE, NOT_THAT_ONE, HTTP_TAKEN, THE_PASSWORD, alignment(3), AIRVIEW,
        LEAVING._replace(python=Keys(["Escape", "?" + VIEWS, *FROM_TOOLS]))],
        recent=[{"target": RECENT, "user": USER}]),
    Journey("a wrong password, then the right one", [], [
        AN_ADDRESS, HTTP_TAKEN,
        # (after it, the Python asks for HTTP again)
        Step("a wrong password",
             Keys(["Enter", f"?Password of {USER}", "=wrong", "Enter", "?Could not log in",
                   "Enter", "?" + CLEAR, "Left", "Enter"], "User:"),
             Keys(["Enter", "=wrong", "Enter"], "! Wrong user or password")),
        Step("the right one, and Status",
             Keys(["Enter", f"?Password of {USER}", f"={PASSWORD}", "Enter", "?" + MENU, "Enter"],
                  "Status · "),
             Keys([f"={PASSWORD}", "Enter"], STATUS), **AND_STATUS),
        LEAVING]),
    Journey("only HTTP, refused and then taken", [], [
        AN_ADDRESS,
        Step("HTTP refused", Keys(["Enter"], "IP or name of the device"), Keys(["Enter"], LIST)),
        AN_ADDRESS._replace(name="the same address"), HTTP_TAKEN, THE_PASSWORD, LEAVING]),
    # (the password changes first: Status would log in with the old one in between)
    Journey("a lost session, with another password", KNOWN, [
        CONNECTING, THE_PANEL,
        Step("Status, with another password", Keys(["Enter"], "Access denied"),
             Keys(["Enter"], f"Password of {USER} on"),
             before=[("call", {"name": "set_password", "args": ["another"]}), FORGETS]),
        Step("the new password", Keys([]), Keys(["=another", "Enter"], STATUS),
             ["password_again_login", "password_again_request", "status_every_second"], 3),
        Step("leaving", Keys(["Enter", "?" + MENU, "Escape"]), RUST_LEAVES)], password=PASSWORD),
    Journey("a lost session", KNOWN, [
        CONNECTING, THE_PANEL,
        Step("Status, with the session lost", Keys(["Enter"], "Status · "),
             Keys(["Enter"], STATUS), ["status_every_second"], 3, before=[FORGETS]),
        LEAVING], password=PASSWORD),
    Journey("a connection to airOS 6, over HTTP", KNOWN, ON_AIROS_6, 6, PASSWORD),
    # (a box of an unencrypted connection would keep both from their next step)
    Journey("a connection to airOS 6 over HTTPS, with the TLS of 6.3.26", BY_ITS_ADDRESS,
            ON_AIROS_6, 6, PASSWORD, front=443, tls=AIROS_6_TLS),
    Journey("a closed port, and then another address", ["--user", USER, f"{ANTENNA}:{CLOSED}"], [
        Step("a closed port", Keys([], "Connection error"), Keys([], "Connection error")),
        Step("another address", Keys(["Enter", *PYTHON_ADDRESS], CLEAR),
             Keys(["Enter", *RUST_ADDRESS], CLEAR)),
        Step("HTTP taken, and Status", Keys(["Left", "Enter", "?" + MENU, "Enter"], "Status · "),
             Keys(["Left", "Enter"], STATUS), **AND_STATUS),
        LEAVING], password=PASSWORD),
    # (the Rust's list has the focus on the device found, or on "Search again" with none; the
    # Python's goes to the row of a letter)
    Journey("the search", ["--target", ANTENNA], [
        Step("an empty address", Keys([*PYTHON_NOWHERE, LOOKING], f"1 {FOUND} {ANTENNA}."),
             Keys([*RUST_NOWHERE, LOOKING], f"1 {FOUND} {ANTENNA}."),
             before=[hears(ANTENNA), hears(ANOTHER)], searches="udp"),
        Step("again", Keys(["=r", "Enter", LOOKING], f"1 {FOUND} {ANTENNA}."),
             Keys(["Down", "Down", "Enter", LOOKING], f"1 {FOUND} {ANTENNA}."), searches="udp"),
        Step("at another address",
             Keys(["=d", "Enter", "?IP of the antenna", "C-u", f"={ANOTHER}", "Enter", LOOKING],
                  f"1 {FOUND} {ANOTHER}."),
             Keys(["Down", "Down", "Down", "Enter", "?IP of the antenna", *["BSpace"] * 20,
                   f"={ANOTHER}", "Enter", LOOKING], f"1 {FOUND} {ANOTHER}."), searches="udp"),
        ITS_DATA, CONNECT, HTTP_TAKEN, THE_PASSWORD, LEAVING]),
    Journey("the active search", ["--target", ANTENNA, "--ports", "80"], [
        Step("an empty address, and nobody answers", Keys([*PYTHON_NOWHERE, LOOKING], NOBODY),
             Keys([*RUST_NOWHERE, LOOKING], NOBODY), before=[hears(ANTENNA), SILENT],
             searches="udp"),
        Step("the active search",
             Keys(["=a", "Enter", "?Where to search", "Enter", "?Ports of the web", "Enter"],
                  f"1 {FOUND} {ANTENNA}"),
             Keys(["Down", "Down", "Enter", "?Where to search", "Enter", "?Ports of the web",
                   "Enter", "Enter"], f"1 {FOUND} {ANTENNA}"), searches="http"),
        ITS_DATA, CONNECT, HTTP_TAKEN, THE_PASSWORD, LEAVING]),
    # (the simulator is an access point with one station: Graphs does not ask which one. Any key
    # leaves the Python's)
    Journey("Stations and Graphs", KNOWN, [
        CONNECTING, THE_PANEL,
        Step("Stations", Keys(["=e", "Enter", READING], AGAIN),
             Keys(["Down", "Enter", READING], ON_A_STATION)),
        Step("the station's data", Keys(["Enter"], "Device Name"), Keys(["Enter"], "Device Name")),
        Step("back", Keys(["Escape"], AGAIN), Keys(["Escape"], ON_A_STATION)),
        Step("Read them again", Keys(["=r", "Enter", READING], AGAIN),
             Keys(["End", "Enter", READING], ON_AGAIN)),
        Step("Graphs", Keys(["Escape", "?" + MENU, "=g", "Enter"], "The other end: "),
             Keys(["Escape", "?" + PANEL, "Down", "Enter"], "The other end: "), live=5),
        LEAVING], password=PASSWORD),
]


# -- what is compared of a journal ---------------------------------------------------------------

# C12's two sequences, each in its order, and what it ignores. What it normalizes is below: each
# line of it, as it is there, beside what does it. The last one, the hashes of the files that a
# program dates, waits for the first case that has one (E04).
KINDS = ("http", "udp")
IGNORED = ("seq", "t", "peer")
MULTIPART = "multipart/form-data;"


def compared(journal: list[dict], seeded: bool = True) -> dict[str, list[dict]]:
    """The entries of each kind, in their order, without what two runs do not share. `seeded`:
    whether the simulator had a --seed."""
    out = {kind: [] for kind in KINDS}
    for entry in journal:
        kind, plain = entry["kind"], {k: v for k, v in entry.items() if k not in IGNORED}
        if kind == "http":
            plain = request(plain, seeded)
        # "equal datagrams in a row count as one: how many leave depends on the time"
        elif out[kind][-1:] == [plain]:
            continue
        out[kind].append(plain)
    return out


def request(entry: dict, seeded: bool) -> dict:
    """What is compared of an `http` entry."""
    # "header names in lower case; their order is compared"
    headers = [[name.lower(), value_of(name.lower(), value, seeded)]
               for name, value in entry["headers"]]
    # "the value of `_` and `timestamp` in a query"
    query = [[name, "<time>" if name in ("_", "timestamp") else value]
             for name, value in entry["query"]]
    # "the multipart boundary, in Content-Type and in the body's hash (by its parts)": the parts are
    # `form` and `files`
    cut = any(name == "content-type" and value.startswith(MULTIPART) for name, value in headers)
    of_parts = {"body_sha256": "<of its parts>"} if cut and entry["body_sha256"] else {}
    return {**entry, "query": query, "headers": headers, **of_parts}


def value_of(name: str, value: str, seeded: bool) -> str:
    """What is compared of the value of a header."""
    # "the version after `airos-tui/` in User-Agent"
    if name == "user-agent":
        return re.sub(r"^(airos-tui/)\d[\w.+-]*", r"\1<version>", value)
    # (the boundary in Content-Type, as above)
    if name == "content-type" and value.startswith(MULTIPART):
        return re.sub(r'(\bboundary="?)[^";]+', r"\1<boundary>", value)
    # "session cookies and X-CSRF-ID, only in a case with no --seed"
    if name == "cookie" and not seeded:
        return re.sub(r"\b(AIROS_\w+)=[^;]*", r"\1=<session>", value)
    if name == "x-csrf-id" and not seeded:
        return "<token>"
    return value


def difference(theirs: dict, ours: dict) -> str | None:
    """What differs between two journals as `compared` gives them, the Python's and the Rust's:
    the first entries of each kind that are not the same in both, or that only one has there, and
    how many more."""
    told = []
    for kind in KINDS:
        lines = [[json.dumps(entry) for entry in journal[kind]] for journal in (theirs, ours)]
        differ = []
        for what, *at in difflib.SequenceMatcher(None, *lines, autojunk=False).get_opcodes():
            if what != "equal":
                differ += [both(kind, theirs[kind], i, ours[kind], j) for i, j in
                           itertools.zip_longest(range(at[0], at[1]), range(at[2], at[3]))]
        told += differ[:SHOWN]
        if len(differ) > SHOWN:
            told.append(f"({kind}: {len(differ) - SHOWN} more)")
    return "\n".join(told) or None


def both(kind: str, theirs: list[dict], i: int | None, ours: list[dict], j: int | None) -> str:
    """The lines of an entry of each one that are not the same, with their numbers among what is
    compared of that kind; none, where that one has no such entry there (it may have it elsewhere,
    in another order)."""
    if i is None or j is None:
        what = "only one has it there"
    else:
        a, b = theirs[i], ours[j]
        what = "they differ in " + ", ".join(
            field for field in {**a, **b} if a.get(field) != b.get(field))
    return "\n".join([f"{what}:", *(
        f"  the {name} one has no such entry there" if n is None
        else f"  the {name} one, {kind} entry {n + 1}: {json.dumps(entries[n], ensure_ascii=False)}"
        for name, entries, n in (("Python", theirs, i), ("Rust", ours, j)))])


# -- what is compared of a step ------------------------------------------------------------------

class Sent(NamedTuple):
    """A request of a step: when it came, and what is compared of it."""
    t: float
    entry: dict

    def is_a(self, method: str, path: str) -> bool:
        return (self.entry["method"], self.entry["path"]) == (method, path)

    def is_status(self) -> bool:
        return self.is_a("GET", "/status.cgi")


LOGIN = ("POST", "/api/auth")
DAILY = ("POST", "/api/fw/update-check")


class Taking:
    """The requests of a step, out of which what each of DIFFERENCES has is taken. Each of those
    says what is wrong with it, if something is: that it is not there, too. `refused` is the last
    request before these that the antenna refused."""

    def __init__(self, theirs: list[Sent], ours: list[Sent], refused: Sent | None = None):
        self.theirs, self.ours, self.refused = list(theirs), list(ours), refused
        self.after: int | None = None      # where what follows the login with the new password is

    def daily_check(self) -> str | None:
        """The Python's alone, until E08."""
        left = [one for one in self.theirs if not one.is_a(*DAILY)]
        if len(left) == len(self.theirs):
            return "the Python one did not send it"
        self.theirs = left
        return None

    def password_again_login(self) -> str | None:
        """The Rust's alone: one login more, the last one (AD-49)."""
        logins = [i for i, one in enumerate(self.ours) if one.is_a(*LOGIN)]
        if len(logins) <= sum(one.is_a(*LOGIN) for one in self.theirs):
            return "the Rust one did not log in once more"
        self.after = logins[-1]
        for one in self.ours[:self.after]:
            if one.entry["status"] == 403 and not one.is_a(*LOGIN):
                self.refused = one
        del self.ours[self.after]
        return None

    def password_again_request(self) -> str | None:
        """The request that was refused, once more, right after that login."""
        if self.after is None or self.after >= len(self.ours):
            return "the Rust one sent nothing after that login"
        again = self.ours[self.after].entry
        if self.refused and not self.refused.is_a(again["method"], again["path"]):
            return "what the Rust one sent after that login is not what was refused"
        del self.ours[self.after]
        return None

    def status_every_second(self) -> str | None:
        """The Rust's reads of the status, one a second, that are more than the Python's: the last
        ones (AD-52)."""
        more = sum(map(Sent.is_status, self.ours)) - sum(map(Sent.is_status, self.theirs))
        if more < 1:
            return "the Rust one did not read the status more times than the Python one"
        last = list(itertools.takewhile(Sent.is_status, reversed(self.ours)))
        self.ours = self.ours[:len(self.ours) - min(more, len(last))]
        between = mean_time(last)
        if between is None:
            return "the Rust one read the status once: there is no time between two of its reads"
        if abs(between - 1) > NEAR:
            return f"the Rust one read the status every {between:.2f} s, not every second"
        return None


# The only ones that a step may name, in the order in which they are taken out (C21).
DIFFERENCES = {name: getattr(Taking, name) for name in (
    "daily_check", "password_again_login", "password_again_request", "status_every_second")}


def mean_time(requests: list[Sent]) -> float | None:
    """The mean time between each one and the next; none with less than two."""
    if len(requests) < 2:
        return None
    times = [one.t for one in requests]
    return (max(times) - min(times)) / (len(times) - 1)


def sent(journal: list[dict]) -> list[Sent]:
    return [Sent(entry["t"], request({k: v for k, v in entry.items() if k not in IGNORED}, True))
            for entry in journal if entry["kind"] == "http"]


def live(theirs: list[Sent], ours: list[Sent]) -> str | None:
    """What differs in a live step: which requests there are, in which order each one comes first
    and how often each one is sent."""
    def distinct(requests: list[Sent]) -> dict[str, list[Sent]]:
        out = {}
        for one in requests:
            out.setdefault(json.dumps(one.entry), []).append(one)
        return out
    a, b = distinct(theirs), distinct(ours)
    told = [difference(*({"http": [same[0].entry for same in of.values()], "udp": []}
                         for of in (a, b)))]
    for key in a.keys() & b.keys():
        means = mean_time(a[key]), mean_time(b[key])
        if means == (None, None):
            continue
        said = " and ".join(f"{name} {'once' if mean is None else f'every {mean:.2f} s'}"
                            for name, mean in zip(("the Python one", "the Rust one"), means))
        if None in means or abs(means[1] - means[0]) > NEAR * means[0]:
            told.append(f"they send it at another rate, {said}: {key}")
    return "\n".join(filter(None, told)) or None


def in_step(step: Step, theirs: list[dict], ours: list[dict], named: bool = True,
            refused: Sent | None = None) -> str | None:
    """What differs in a step between both journals of it, once the differences that it names, if
    they are looked at, were taken out."""
    taking, told = Taking(sent(theirs), sent(ours), refused), []
    for name in sorted(step.differs if named else [], key=[*DIFFERENCES].index):
        wrong = DIFFERENCES[name](taking)
        told += [f"{name}: {wrong}"] if wrong else []
    datagrams = [compared(journal)["udp"] for journal in (theirs, ours)]
    if step.live is None:
        told.append(difference(*({"http": [one.entry for one in requests], "udp": udp} for
                                 requests, udp in zip((taking.theirs, taking.ours), datagrams))))
    else:
        told += [live(taking.theirs, taking.ours),
                 difference(*({"http": [], "udp": udp} for udp in datagrams))]
    return "\n".join(filter(None, told)) or None


def lacks(journal: dict, like: dict) -> bool:
    """Whether no entry of a journal has those fields (and, of its headers, those)."""
    return not any(all(
        all(one in entry["headers"] for one in value) if field == "headers"
        else entry.get(field) == value for field, value in like.items())
        for entry in journal[like["kind"]])


# -- inside a namespace ----------------------------------------------------------------------------

def inside(folder: str, case: dict, command: list[str]) -> dict:
    """Runs a program in this namespace, with what its case asks for around it: what came of it,
    and its journals as they are compared."""
    data, port = os.path.join(folder, "data"), case.get("port", 80)
    seeded = case.get("seed", SEED) is not None
    os.mkdir(data)
    flags = ["--airos", str(case["airos"]), "--port", str(port), "--mgmt-ip", ANTENNA, "--control",
             *(["--seed", str(case.get("seed", SEED))] if seeded else [])]
    listens = [("tcp", port)]
    if case.get("discovery"):
        flags += ["--discovery", str(DISCOVERY)]
        listens.append(("udp", DISCOVERY))
    if case.get("recent"):
        os.mkdir(os.path.join(data, "airos-tui"), 0o700)
        with open(os.path.join(data, "airos-tui", "recent.json"), "w", encoding="utf-8") as f:
            json.dump(case["recent"], f)
    with _apart.simulator(folder, flags, *listens) as journal:
        if case["front"]:
            tls_front.say = lambda line: None       # (the standard output is for the result)
            offers = tls_front.context(folder, *case.get("tls", []))
            tls_front.listen((ANTENNA, case["front"]), offers, (ANTENNA, port))
        if "steps" in case:
            return goes_through(folder, case, command, journal, data)
        journals = {SIMULATORS: journal}
        for ip in case["discovery"][1:]:
            answer_discovery(port, ip)
        if case["other"]:
            journals[OTHERS] = os.path.join(folder, "other")
            other_web(journals[OTHERS], case["other"])
        result = _apart.finish(_apart.start(command, data, {}), data)
        return {**result, "journals": {whose: read(whose, path, seeded)
                                       for whose, path in journals.items()}}


def answer_discovery(port: int, ip: str) -> None:
    """The simulator answers discovery at that address too."""
    control(port, "call", {"name": "serve_discovery", "args": [ip, DISCOVERY]})


def control(port: int, what: str, body: dict) -> None:
    """A request to the simulator's control API (C3), which its journal does not have."""
    web = http.client.HTTPConnection(ANTENNA, port, timeout=PATIENCE)
    web.request("POST", f"/__sim/{what}", json.dumps(body))
    answer = web.getresponse()
    said = answer.read().decode("utf-8", "replace")
    if answer.status != 200:
        raise _apart.Failed(f"the simulator does not take {what} {json.dumps(body)}: {said}")


def other_web(journal: str, answer: str) -> None:
    """Another web, at OTHER, that gives each request that answer once it has written its `http`
    entry (C2). As in the simulator's, a head that is cut leaves what came of it, and a connection
    that is reset, or closed before its first byte, or whose request line is blank, leaves none."""
    lines = open(journal, "w", encoding="utf-8", buffering=1)
    count = itertools.count(1)

    def keep(client, peer):
        head = b""
        while b"\r\n\r\n" not in head:
            more = client.recv(65536)
            if not more:
                break
            head += more
        when = time.time()
        first, *headers = head.partition(b"\r\n\r\n")[0].decode("latin-1").split("\r\n")
        if not first.strip():
            return
        method, target = [*first.split(), ""][:2]
        path, _, query = target.partition("?")
        pairs = [header.partition(":") for header in headers]
        lines.write(json.dumps({
            "v": 1, "seq": next(count), "kind": "http", "t": when, "at": f"{ANTENNA}:{OTHER}",
            "peer": f"{peer[0]}:{peer[1]}", "method": method, "path": path,
            "query": parse_qsl(query, keep_blank_values=True),
            "headers": [[name, value.lstrip(" \t")] for name, colon, value in pairs if colon],
            "form": [], "files": [], "body_size": 0, "body_sha256": None, "answered": True,
            "status": int(answer.split()[1]), "cause": None}) + "\n")
    _apart.serve(ANTENNA, OTHER, answer.encode(), keep)


def is_python(command: list[str]) -> bool:
    """Whether a command is the Python program's, by its first word: it has that one's keys."""
    return os.path.basename(command[0]).startswith("python")


def goes_through(folder: str, case: dict, command: list[str], journal: str, data: str) -> dict:
    """A program through the steps of a journey: how it ended, and its journal's lines in each."""
    whose = "python" if is_python(command) else "rust"
    password = case["password"]
    env = {} if password is None else {"AIROS_PASSWORD": password}
    cuts = [0]
    with _apart.Terminal(folder, command, data, env) as terminal:
        for step in case["steps"]:
            keys, there = step[whose]
            for what, body in step["before"]:
                control(80, what, body)
            try:
                terminal.types(keys)
                if keys or there:
                    terminal.waits(there)
                if there:
                    time.sleep(step["live"] or step["stays"])
                reads = whose == "rust" and "status_every_second" in step["differs"]
                cuts.append(cut(journal, reads or step["live"] is not None, step["ends"]))
            except _apart.Failed as e:
                raise _apart.Failed(f"in the step {step['name']!r}, {e}") from e
        code = terminal.ended()
    entries = lines(journal)
    return {"code": code, "err": terminal.shown(),
            "steps": [[json.loads(line) for line in entries[a:b]]
                      for a, b in itertools.pairwise(cuts)]}


def lines(journal: str) -> list[str]:
    """Its whole lines so far."""
    with open(journal, encoding="utf-8") as f:
        return [line for line in f if line.endswith("\n")]


def cut(journal: str, goes_on: bool, path: str | None = None) -> int:
    """Where a step ends: how many lines its journal has once no more come. Or, where its screen
    goes on reading, right after one more read: the next one is its whole wait away. With a `path`,
    right after the next request of that one: airView's status goes just before its spectrum, and a
    step that ended between both would leave the spectrum in the next one."""
    before, late = len(lines(journal)), time.monotonic() + PATIENCE
    while True:
        time.sleep(0.01 if goes_on else QUIET)
        all_of_it = lines(journal)
        now = len(all_of_it)
        if goes_on and path:
            for i, line in enumerate(all_of_it[before:], before + 1):
                if json.loads(line).get("path") == path:
                    return i
        elif (now > before) == goes_on:
            return now
        if time.monotonic() > late:
            raise _apart.Failed("no more requests came" if goes_on else "its requests do not stop")
        before = before if goes_on else now


def read(whose: str, path: str, seeded: bool) -> dict[str, list[dict]]:
    """A journal, as it is compared."""
    try:
        with open(path, encoding="utf-8") as f:
            return compared([json.loads(line) for line in f], seeded)
    except (OSError, ValueError, KeyError, TypeError) as e:   # (no file, a broken line, no kind)
        raise _apart.Failed(f"{whose} cannot be read: {type(e).__name__}: {e}") from e


# -- outside ---------------------------------------------------------------------------------------

def unlike(r: dict, case: Case) -> str | None:
    """Why what came of a program is not what its case names, so that nothing is proved."""
    if "failed" in r:
        return r["failed"]
    said = r["err"].strip()[-2000:]
    if r["code"] is None:
        return f"it did not end in {PATIENCE} s\n{said}"
    if r["code"] != case.code:
        return f"it ended with {r['code']}, not {case.code}\n{said}"
    for whose, entries in case.must_have.items():
        for like in entries:
            if lacks(r["journals"][whose], like):
                return f"{whose} has no entry like {json.dumps(like)}\n{said}"
    if not any(rows for journal in r["journals"].values() for rows in journal.values()):
        return "it sent nothing"
    return None


def outcome(case: Case, theirs: dict, ours: dict) -> tuple[str | None, str | None]:
    """What differs in a case, and why it could not be compared, from what came of the Python
    program and of the Rust one. With both journals, what differs is told in any case."""
    whys = [f"the {name} one: {why}" for name, r in (("Python", theirs), ("Rust", ours))
            if (why := unlike(r, case))]
    differs = []
    if "failed" not in theirs and "failed" not in ours:
        for whose, journal in theirs["journals"].items():
            said = difference(journal, ours["journals"][whose])
            differs += [f"{whose}: {said}"] if said else []
    return "\n".join(differs) or None, "\n".join(whys) or None


def proves_nothing(step: Step, journal: list[dict]) -> str | None:
    """Why the lines of a step in a journal are too few to be compared, if they are."""
    if step.searches and not any(entry["kind"] == step.searches for entry in journal):
        return f"it has no {step.searches} entry"
    requests = sum(entry["kind"] == "http" for entry in journal)
    if step.live is not None and requests < LEAST:
        return f"which is live, it has fewer than {LEAST} requests: {requests}"
    return None


def went(journey: Journey, theirs: dict, ours: dict, named: bool) -> tuple[str | None, str | None]:
    """What differs in a journey, step by step, and why it could not be compared. `named`: whether
    its steps have the differences that they name."""
    whys = []
    for name, r in (("Python", theirs), ("Rust", ours)):
        if "failed" in r:
            whys.append(f"the {name} one: {r['failed']}")
        elif r["code"] != 0:
            whys.append(f"the {name} one: it ended with {r['code']}, not 0. {r['err']}")
        elif not any(r["steps"]):
            whys.append(f"the {name} one: it sent nothing")
        else:
            whys += [f"the {name} one: in the step {step.name!r}, {why}"
                     for step, journal in zip(journey.steps, r["steps"])
                     if (why := proves_nothing(step, journal))]
    differs, refused = [], None
    if "failed" not in theirs and "failed" not in ours:
        for step, a, b in zip(journey.steps, theirs["steps"], ours["steps"]):
            said = in_step(step, a, b, named, refused)
            differs += [f"in the step {step.name!r}: {said}"] if said else []
            for one in sent(b):
                refused = one if one.entry["status"] == 403 and not one.is_a(*LOGIN) else refused
    return "\n".join(differs) or None, "\n".join(whys) or None


def compare(case: Case | Journey, program: list[str]) -> tuple[str | None, str | None]:
    around = {k: v for k, v in case._asdict().items()
              if k not in ("name", "args", "code", "must_have")}
    if isinstance(case, Journey):
        around["steps"] = [step._asdict() for step in case.steps]
    with ThreadPoolExecutor(2) as pool:
        theirs, ours = pool.map(
            lambda command: _apart.result_of(__file__, around, [*command, *case.args]),
            (PYTHON_TUI, program))
    if isinstance(case, Journey):
        return went(case, theirs, ours, named=not is_python(program))
    return outcome(case, theirs, ours)


def main() -> int:
    ap = argparse.ArgumentParser(
        description="Compare what the Python program and the Rust one send for the same search and "
                    "through the same steps of their screens.")
    ap.add_argument("cases", nargs="*", metavar="CASE",
                    help="only the cases whose names hold one of these")
    ap.add_argument("--rust", metavar="COMMAND",
                    help="what runs in the Rust program's place, to prove the comparison")
    args = ap.parse_args()
    cases = _apart.chosen(ap, [*CASES, *JOURNEYS], args.cases)
    program = [RUST_TUI] if args.rust is None else shlex.split(args.rust)
    if not program:
        ap.error("--rust needs a command")
    wrong = _apart.cannot_compare(
        [*([_binary.PROGRAM] if args.rust is None else []), _binary.SIMULATOR],
        ["unshare", "ip", "openssl",
         *(["tmux", "dialog"] if any(isinstance(case, Journey) for case in cases) else [])])
    if wrong:
        print(f"cannot compare: {wrong}", file=sys.stderr)
        return 2
    print(f"the Rust program: {_binary.described(RUST_TUI)}" if args.rust is None
          else f"in the Rust program's place: {args.rust}")
    print(f"its simulator: {_binary.described(RUST_SIM)}", flush=True)
    return _apart.verdict(cases, lambda case: case.args, lambda case: compare(case, program),
                          alone=lambda case: isinstance(case, Journey))


if __name__ == "__main__":
    _apart.run(main, inside)
