#!/usr/bin/env python3
"""Compare what the Python program and the Rust one send for the same search (E02-REQ-50 to 52).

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

Each program of each case runs in a network namespace of its own (unshare -rn), with only
127.0.0.0/8 and a Rust simulator of its own, with the same flags and --seed. Nothing leaves this
computer (INV-3). The simulator has no HTTPS and is always an antenna, so tls_front.py stands before
it where a case asks over HTTPS, and a web that only sends to its HTTPS, or that is no antenna, is
the script's own, which writes its requests as the simulator does (C2).

The Rust program is rust/'s debug build, or AIROS_TUI_BIN, and the simulator the debug build, or
AIROS_SIM_BIN. The first lines say which, and when each was built. Both must be today's code
(_binary.py): with a source newer than one of them, nothing is compared. --rust COMMAND runs that in
the Rust program's place, from the repository's root: "python3 -m airos_tui" must be equal, and a
copy of it that sends a header in another place must not.

Exit code: 0, no difference; 1, they differ: the first entries of each kind that do, with both
lines, and how many more; 2, it could not compare: a journal without an entry that its case names,
or that cannot be read, another exit code, a simulator that does not listen or ended by itself, a
binary that is old or is not there, or unshare, ip or openssl missing or not allowed. With several,
2 goes first, and all are told.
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
# The ports at ANTENNA of another web than the simulator's, of the TLS front, of nobody, and of the
# simulator's where it is not at 80
OTHER, FRONT, CLOSED, ELSEWHERE = 8080, 8443, 8079, 8090
SENDS_TO_HTTPS = (f"HTTP/1.1 302 Found\r\nLocation: https://{ANTENNA}:{FRONT}/\r\n"
                  "Content-Length: 0\r\n\r\n")
NO_ANTENNA = "HTTP/1.1 200 OK\r\nServer: other\r\nContent-Length: 0\r\n\r\n"
SIMULATORS, OTHERS = "the simulator's journal", "the other web's journal"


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
    data, port, seeded = os.path.join(folder, "data"), case["port"], case["seed"] is not None
    os.mkdir(data)
    flags = ["--airos", str(case["airos"]), "--port", str(port), "--mgmt-ip", ANTENNA, "--control",
             *(["--seed", str(case["seed"])] if seeded else [])]
    listens = [("tcp", port)]
    if case["discovery"]:
        flags += ["--discovery", str(DISCOVERY)]
        listens.append(("udp", DISCOVERY))
    with _apart.simulator(folder, flags, *listens) as journal:
        journals = {SIMULATORS: journal}
        for ip in case["discovery"][1:]:
            answer_discovery(port, ip)
        if case["front"]:
            tls_front.say = lambda line: None       # (the standard output is for the result)
            tls_front.listen((ANTENNA, case["front"]), tls_front.context(folder), (ANTENNA, port))
        if case["other"]:
            journals[OTHERS] = os.path.join(folder, "other")
            other_web(journals[OTHERS], case["other"])
        result = _apart.finish(_apart.start(command, data, {}), data)
        return {**result, "journals": {whose: read(whose, path, seeded)
                                       for whose, path in journals.items()}}


def answer_discovery(port: int, ip: str) -> None:
    """The simulator answers discovery at that address too (its control API, C3)."""
    web = http.client.HTTPConnection(ANTENNA, port, timeout=PATIENCE)
    web.request("POST", "/__sim/call",
                json.dumps({"name": "serve_discovery", "args": [ip, DISCOVERY]}))
    answer = web.getresponse()
    said = answer.read().decode("utf-8", "replace")
    if answer.status != 200:
        raise _apart.Failed(f"the simulator does not answer discovery at {ip}: {said}")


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


def compare(case: Case, program: list[str]) -> tuple[str | None, str | None]:
    around = {k: v for k, v in case._asdict().items()
              if k not in ("name", "args", "code", "must_have")}
    with ThreadPoolExecutor(2) as pool:
        theirs, ours = pool.map(
            lambda command: _apart.result_of(__file__, around, [*command, *case.args]),
            (PYTHON_TUI, program))
    return outcome(case, theirs, ours)


def main() -> int:
    ap = argparse.ArgumentParser(
        description="Compare what the Python program and the Rust one send for the same search.")
    ap.add_argument("cases", nargs="*", metavar="CASE",
                    help="only the cases whose names hold one of these")
    ap.add_argument("--rust", metavar="COMMAND",
                    help="what runs in the Rust program's place, to prove the comparison")
    args = ap.parse_args()
    cases = _apart.chosen(ap, CASES, args.cases)
    program = [RUST_TUI] if args.rust is None else shlex.split(args.rust)
    if not program:
        ap.error("--rust needs a command")
    wrong = _apart.cannot_compare(
        [*([_binary.PROGRAM] if args.rust is None else []), _binary.SIMULATOR],
        ["unshare", "ip", "openssl"])
    if wrong:
        print(f"cannot compare: {wrong}", file=sys.stderr)
        return 2
    print(f"the Rust program: {_binary.described(RUST_TUI)}" if args.rust is None
          else f"in the Rust program's place: {args.rust}")
    print(f"its simulator: {_binary.described(RUST_SIM)}", flush=True)
    return _apart.verdict(cases, lambda case: case.args, lambda case: compare(case, program))


if __name__ == "__main__":
    _apart.run(main, inside)
