"""Tests of the comparison of what both programs send (compare_journals.py; E02-REQ-50.2 to 53 and
E03-REQ-144 to 149): what it lets pass and what it does not, and what it says of it, on journals
written by hand; the script itself, with stand-ins for the simulator and for both programs, in a
folder of its own (AIROS_TEST_WORK/journals); and, with AIROS_SIM=rust, the whole of it on the real
simulator, with the Python program in the Rust one's place, with copies of it that send a header in
another place and one request more, and with programs that do not go through their steps: this needs
tmux and dialog. Whatever opens a socket runs in a network namespace of its own (unshare -rn;
INV-3)."""
import contextlib
import io
import itertools
import json
import os
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

import _apart
import compare_journals as C
from _common import check, fails, HERE, PACKAGE, RUST_SIM, SIM_CMD, WORK

BOX = os.path.join(os.path.realpath(WORK), "journals")
NAME = "airos-tui-simulator"


def flat(text):
    """What a failed check shows, in one line."""
    return " | ".join(line.strip() for line in str(text).splitlines())[-1500:]


# -- journals written by hand --------------------------------------------------------------------

AGENT = "airos-tui/2.1.2"
HEADERS = [["Host", "127.0.0.20"], ["Accept-Encoding", "identity"], ["User-Agent", AGENT],
           ["Accept", "*/*"], ["Connection", "close"]]


def http(**fields):
    return {"v": 1, "seq": 1, "kind": "http", "t": 1_790_000_000.5, "at": "127.0.0.20:80",
            "peer": "127.0.0.1:40000", "method": "GET", "path": "/api/info/public", "query": [],
            "headers": HEADERS, "form": [], "files": [], "body_size": 0, "body_sha256": None,
            "answered": True, "status": 200, "cause": None, **fields}


def udp(**fields):
    return {"v": 1, "seq": 1, "kind": "udp", "t": 1_790_000_000.5, "at": "127.0.0.1:10001",
            "peer": "127.0.0.1:40001", "data": "01000000", "answered": True, **fields}


def session(cookie="0" * 32, token="1" * 32, language="en"):
    """A request of a session."""
    cookies = f"ui_language={language}; AIROS_68D79A98FBFF={cookie}"
    return http(headers=[*HEADERS, ["Cookie", cookies], ["X-CSRF-ID", token]])


FILE = {"name": "cfgfile", "filename": "a.cfg", "content_type": "application/octet-stream",
        "size": 3, "sha256": "a" * 64}


def upload(boundary="----airostui01", body="b" * 64, **fields):
    return http(**{"method": "POST", "path": "/cfgupl.cgi", "body_size": 321, "body_sha256": body,
                   "headers": [*HEADERS, ["Content-Length", "321"],
                               ["Content-Type", f"multipart/form-data; boundary={boundary}"]],
                   "form": [["x", "1"]], "files": [FILE], **fields})


def post(**fields):
    return http(**{"method": "POST", "path": "/apply.cgi", "form": [["a", "1"], ["_", "1"]],
                   "body_size": 7, "body_sha256": "c" * 64, **fields})


def result(journal, seeded=True, code=0, err=""):
    return {"code": code, "out": "", "err": err,
            "journals": {C.SIMULATORS: C.compared(journal, seeded)}}


CASE = C.Case("a case by hand", ["--discover"], 0, {})


def verdict(*cases):
    """The exit code and the output for these cases: (the case, what came of the Python program,
    what came of the Rust one)."""
    outcomes = {case.name: C.outcome(case, theirs, ours) for case, theirs, ours in cases}
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = _apart.verdict([case for case, _, _ in cases], lambda case: case.args,
                              lambda case: outcomes[case.name])
    return code, out.getvalue()


def told(theirs, ours, seeded=True):
    """The exit code and the output for two journals."""
    return verdict((CASE, result(theirs, seeded), result(ours, seeded)))


def may_differ():
    print("=== what C12 lists ===")
    query = [["cc", "840"], ["_", "1"], ["timestamp", "2"]]
    later = {"seq": 7, "t": 1_790_000_009.25, "peer": "127.0.0.1:50000"}
    renamed = [[name.upper(), value] for name, value in HEADERS]
    other = [[name, value.replace("2.1.2", "0.0.0")] for name, value in HEADERS]
    pairs = [
        ("seq, t and peer of a request", [http()], [http(**later)], True),
        ("seq, t and peer of a datagram", [udp()], [udp(**later)], True),
        ("the version in User-Agent", [http()], [http(headers=other)], True),
        ("the headers' names in another case", [http()], [http(headers=renamed)], True),
        ("the multipart boundary, in Content-Type and in the body's hash", [upload()],
         [upload("----airostui02", "d" * 64)], True),
        ("the value of _ and timestamp in a query", [http(query=query)],
         [http(query=[["cc", "840"], ["_", "3"], ["timestamp", "4"]])], True),
        ("how many equal datagrams there are in a row", [udp(), udp(at="127.0.0.2:10001")],
         [udp(), udp(**later), udp(), udp(at="127.0.0.2:10001"), udp(at="127.0.0.2:10001")], True),
        ("the mix of requests and datagrams", [http(), udp(), http(path="/")],
         [udp(), http(), http(path="/")], True),
        ("the session's cookie and X-CSRF-ID, with no --seed", [session()],
         [session("2" * 32, "3" * 32)], False)]
    for what, theirs, ours, seeded in pairs:
        both_ways = [told(theirs, ours, seeded), told(ours, theirs, seeded)]
        check(f"{what}: equal, exit code 0", theirs != ours
              and all(code == 0 and "equal " in out for code, out in both_ways), flat(both_ways))
    code, out = told([entry for _, theirs, _, _ in pairs for entry in theirs],
                     [entry for _, _, ours, _ in pairs for entry in ours], False)
    check("all of it at once: equal, exit code 0", code == 0, flat(out))


def may_not_differ():
    print("=== and nothing else ===")
    entries = {"a request": http(), "a POST": post(), "an upload": upload(), "a datagram": udp()}
    for what, entry in entries.items():
        free = set()
        for field in entry.keys() - {"kind"}:
            other = [*entry[field], ["x", "1"]] if field in ("query", "headers") else "other"
            code, _ = told([entry], [{**entry, field: other}])
            if code == 0:
                free.add(field)
        parts = {"body_sha256"} if what == "an upload" else set()
        check(f"{what}, each field changed: a difference, but in {', '.join(C.IGNORED)}"
              + (" and the body's hash" if parts else ""), free == {*C.IGNORED, *parts}, str(free))
    unanswered = {"answered": False, "status": None, "cause": "failed"}
    agent = [[name, value + " (x)" if name == "User-Agent" else value] for name, value in HEADERS]
    brand = [[name, value.replace("tui", "gui")] for name, value in HEADERS]
    second = udp(at="127.0.0.2:10001")
    pairs = [
        ("at", http(), http(at="127.0.0.20:8080")), ("the method", http(), http(method="HEAD")),
        ("the path", http(), http(path="/")), ("the status", http(), http(status=404)),
        ("the cause", http(**unanswered), http(**{**unanswered, "cause": "moved"})),
        ("a query's value", http(query=[["cc", "840"]]), http(query=[["cc", "484"]])),
        ("the name of what may have another value in a query", http(query=[["_", "1"]]),
         http(query=[["timestamp", "1"]])),
        ("a query with no _", http(query=[["_", "1"]]), http()),
        ("a form's value", post(), post(form=[["a", "2"], ["_", "1"]])),
        ("the value of _ in a form", post(), post(form=[["a", "1"], ["_", "2"]])),
        ("the order of a form", post(), post(form=[["_", "1"], ["a", "1"]])),
        ("the body's size", post(), post(body_size=8)),
        ("the body's hash", post(), post(body_sha256="d" * 64)),
        ("a file's hash", upload(), upload(files=[{**FILE, "sha256": "d" * 64}])),
        ("a file's name", upload(), upload(files=[{**FILE, "filename": "b.cfg"}])),
        ("a part of an upload", upload(), upload(form=[["x", "2"]])),
        ("an upload's size", upload(), upload(body_size=322)),
        ("the boundary in quotes", upload(), upload('"----airostui01"')),
        ("what follows the version in User-Agent", http(), http(headers=agent)),
        ("the program's name in User-Agent", http(), http(headers=brand)),
        ("a datagram", udp(), udp(data="02000000")),
        ("the session's cookie, with --seed", session(), session("2" * 32)),
        ("X-CSRF-ID, with --seed", session(), session(token="3" * 32))]
    there = ("only one has it there:\n", "the Python one has no such entry there\n",
             "the Rust one has no such entry there\n")
    pairs = [(what, [theirs], [ours], True) for what, theirs, ours in pairs] + [
        ("another cookie, with no --seed", [session()], [session(language="es")], False),
        ("a session's cookie and its token missing, with no --seed", [session()], [http()], False),
        ("the order of two requests, each of which only one has there", [http(), http(path="/")],
         [http(path="/"), http()], True, *there),
        ("the order of two datagrams, each of which only one has there", [udp(), second],
         [second, udp()], True, *there),
        ("a datagram sent again after another", [udp(), second], [udp(), second, udp()], True),
        ("how many equal requests there are in a row", [http()], [http(), http()], True)]
    for what, theirs, ours, seeded, *words in pairs:
        both_ways = [told(theirs, ours, seeded), told(ours, theirs, seeded)]
        check(f"{what}: different, exit code 1", all(
            code == 1 and all(word in out for word in ("DIFFERENCE ", *words))
            for code, out in both_ways), flat(both_ways))


def line(entry):
    """An entry as it is compared, which is what is shown of it."""
    [plain] = C.compared([entry])[entry["kind"]]
    return json.dumps(plain)


def said():
    print("=== what is said of a difference ===")
    host, encoding, agent, accept, close = HEADERS
    for what, headers in (
            ("changed", [host, encoding, agent, ["Accept", "text/html"], close]),
            ("moved", [host, encoding, accept, agent, close]),
            ("removed", [host, encoding, agent, close]),
            ("added", [host, encoding, agent, accept, ["Accept-Language", "en"], close])):
        theirs, ours = http(path="/"), http(path="/", headers=headers)
        for who, pair in (("the Rust one", (theirs, ours)), ("the Python one", (ours, theirs))):
            code, out = told(*([http(), entry, udp()] for entry in pair))
            check(f"a header {what}, in {who}: exit code 1, with the case, the number of the entry "
                  "and both lines", code == 1 and f"DIFFERENCE     {CASE.name}\n" in out
                  and "they differ in headers:\n" in out and all(
                      f"  {name}, http entry 2: {line(entry)}\n" in out for name, entry
                      in zip(("the Python one", "the Rust one"), pair)), flat(out))
    whole = [http(), http(path="/"), udp()]
    for what, entry, at in (("a request", http(path="/poll.cgi"), 1), ("the last one", http(), 2),
                            ("a datagram to another address", udp(at="127.0.0.2:10001"), 3)):
        more = [*whole[:at], entry, *whole[at:]]
        number = 1 + sum(one["kind"] == entry["kind"] for one in whole[:at])
        for has, lacks in (("Python", "Rust"), ("Rust", "Python")):
            code, out = told(more, whole) if has == "Python" else told(whole, more)
            check(f"one entry more, {what}, in the {has} one: exit code 1, with that entry alone, "
                  "and that the other has none there", code == 1
                  and f"the {has} one, {entry['kind']} entry {number}: {line(entry)}\n" in out
                  and f"the {lacks} one has no such entry there\n" in out
                  and out.count("only one has it there:") == 1 and "they differ" not in out,
                  flat(out))
    datagrams = udp(), udp(data="02000000")
    code, out = told(*([*(http(path=f"/{who}{n}") for n in range(9)), datagrams[who]]
                       for who in (0, 1)))
    check("many requests and a datagram: the first requests, how many more, and the datagram",
          code == 1 and out.count("they differ in path:") == C.SHOWN
          and f"(http: {9 - C.SHOWN} more)\n" in out and "they differ in data:\n" in out
          and all(f"one, udp entry 1: {line(entry)}\n" in out for entry in datagrams)
          and "(udp: " not in out, flat(out))


class Client:
    """A client made by hand, with no socket: what it sends, piece by piece, and then it closes."""

    def __init__(self, *pieces):
        self.pieces = list(pieces)

    def recv(self, _size):
        return self.pieces.pop(0) if self.pieces else b""


def other_web():
    print("=== the journal of the script's own web ===")
    path, reads, serve = os.path.join(BOX, "other"), [], _apart.serve
    _apart.serve = lambda ip, port, answer, read: reads.append(read)
    try:
        C.other_web(path, C.NO_ANTENNA)
    finally:
        _apart.serve = serve

    def leaves(*pieces):
        """The entries that a connection with that leaves."""
        before = len(open(path, encoding="utf-8").readlines())
        reads[0](Client(*pieces), ("127.0.0.1", 40000))
        return [json.loads(text) for text in open(path, encoding="utf-8").readlines()[before:]]

    def entry(n, **fields):
        return http(seq=n, at=f"{C.ANTENNA}:{C.OTHER}", **fields)
    head = "".join(["GET /api/info/public?_=1&x= HTTP/1.1\r\n",
                    *(f"{name}: {value}\r\n" for name, value in HEADERS)]).encode()
    query = [["_", "1"], ["x", ""]]
    for n, (what, pieces, headers) in enumerate((
            ("a whole head, in pieces", (head[:30], head[30:], b"\r\n"), HEADERS),
            ("a head cut after some headers", (head,), HEADERS),
            ("a head cut inside a header's name", (head + b"X-Cut",), HEADERS),
            ("a head cut after its request line", (head.partition(b"\r\n")[0],), [])), 1):
        came = leaves(*pieces)
        check(f"{what}: an entry with what came", [{**one, "t": 0} for one in came]
              == [{**entry(n, query=query, headers=headers), "t": 0}], flat(came))
    for what, pieces in (("a connection closed before its first byte", ()),
                         ("a blank request line", (b"\r\n",)),
                         ("one with headers under it", (b" \r\nHost: x\r\n\r\n",))):
        came = leaves(*pieces)
        check(f"{what}: no entry", came == [], flat(came))


def not_compared():
    print("=== what could not be compared, on journals by hand ===")
    good, moved = result([http()]), result([http(headers=HEADERS[::-1])])
    named = CASE._replace(must_have={C.SIMULATORS: [C.asks(80, C.ANTENNA)]})
    for what, case, theirs, ours, reasons in (
            ("the named entry, in neither", named, result([http(path="/")]),
             result([http(path="/")]), ["the Python one: the simulator's journal has no entry like",
                                        "the Rust one: the simulator's journal has no entry like"]),
            ("the named entry, with another Host", named, *[result([http(headers=[
                ["Host", f"{C.ANTENNA}:80"], *HEADERS[1:]])])] * 2, ["has no entry like"]),
            ("a case that names no entry, and nothing sent", CASE, result([]), result([]),
             ["the Python one: it sent nothing", "the Rust one: it sent nothing"]),
            ("another exit code of the Python one", named, result([http()], code=1, err="planted"),
             good, ["the Python one: it ended with 1, not 0\n  planted"]),
            ("a program that had to be killed", named, good, {**good, "code": None},
             ["the Rust one: it did not end in"]),
            ("both with another exit code", named, *[result([http()], code=2)] * 2,
             ["the Python one: it ended with 2, not 0", "the Rust one: it ended with 2, not 0"]),
            ("one that could not be run", named, good, {"failed": "planted"},
             ["the Rust one: planted"])):
        code, out = verdict((case, theirs, ours))
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {case.name}\n" in out and all(why in out for why in reasons)
              and "they differ" not in out, flat(out))
    code, out = verdict((named, good, {**moved, "code": 1}))
    check("another exit code of the Rust one, and another journal: exit code 2, and both told",
          code == 2 and "the Rust one: it ended with 1, not 0" in out
          and "they differ in headers:" in out, flat(out))
    code, out = verdict((named, good, moved), (named._replace(name="another"), good,
                                               {"failed": "planted"}),
                        (named._replace(name="the last"), good, good))
    check("a case that differs, one that could not be compared and one that is equal: exit code 2, "
          "and all told", code == 2 and f"DIFFERENCE     {CASE.name}\n" in out
          and "they differ in headers:" in out and "CANNOT COMPARE another\n" in out
          and "the Rust one: planted" in out and "equal          the last\n" in out
          and re.search(r"^3 cases in \d+ s: 1 differ, 1 could not be compared$", out, re.M),
          flat(out))
    for what, text in (("with a broken line", '{"v": 1, "kind"'), ("with no kind", '{"v": 1}\n'),
                       ("with an entry of another kind", '{"kind": "tcp"}\n'), ("that is not there",
                                                                                None)):
        path = os.path.join(BOX, "journal")
        if text is None:
            os.unlink(path)
        else:
            write("journal", text)
        try:
            why = f"read: {C.read(C.SIMULATORS, path, True)}"
        except _apart.Failed as e:
            why = str(e)
        check(f"a journal {what}: it cannot be read", why.startswith(
            "the simulator's journal cannot be read: "), why)
    silent = [case.name for case in C.CASES if not any(case.must_have.values())]
    check("each case of the script names an entry", C.CASES and not silent, str(silent))


# -- the steps of a journey, on journals written by hand -------------------------------------------

NOTHING = C.Keys([])
STATUS, DAILY = "/status.cgi", http(method="POST", path="/api/fw/update-check")
LOGIN, REFUSED = http(method="POST", path="/api/auth"), http(path=STATUS, status=403)
EVERY = "status_every_second"
AGAIN = ["password_again_login", "password_again_request"]


def at(second, entry):
    return {**entry, "t": 1_790_000_000 + second}


def every(seconds, times, entry, first=0.0):
    """That request, that many times, with that much between them."""
    return [at(first + seconds * n, entry) for n in range(times)]


def step(theirs, ours, differs=(), live=None, before=(), named=True):
    """The exit code and the output for a journey of one step with those journals, or of two, where
    `before` has what both sent in the first one."""
    steps = [C.Step(name, NOTHING, NOTHING) for name in (["the first"] if before else [])]
    steps.append(C.Step("the last", NOTHING, NOTHING, list(differs), live=live))
    journey = C.Journey("a journey by hand", ["--http"], steps)
    theirs, ours = ({"code": 0, "err": "", "steps": [*([list(before)] if before else []), sent]}
                    for sent in (theirs, ours))
    return told_of(journey, theirs, ours, named)


def told_of(journey, theirs, ours, named=True):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = _apart.verdict([journey], lambda case: case.args,
                              lambda case: C.went(case, theirs, ours, named))
    return code, out.getvalue()


def in_steps():
    print("=== the steps of a journey, on journals by hand ===")
    read, info, poll = http(path=STATUS), http(), http(path="/poll.cgi")
    entering, one = [LOGIN, at(1, DAILY), at(2, read)], [at(2, read)]
    seconds = [LOGIN, *every(1, 4, read, 2)]
    late = every(1, 3, read, 3)
    ends = [REFUSED, at(1, LOGIN), at(1.1, read)]
    lost = http(method="POST", path="/api/auth", status=403)
    equal = [
        ("the same requests, seconds apart", [info, read], [at(5, info), at(9, read)], {}),
        ("the daily check, named", entering, [LOGIN, *one], {"differs": ["daily_check"]}),
        ("Status every second, named", [LOGIN, read], seconds, {"differs": [EVERY]}),
        ("  1.19 s apart", [LOGIN, read], [LOGIN, *every(1.19, 4, read)], {"differs": [EVERY]}),
        ("  0.81 s apart", [LOGIN, read], [LOGIN, *every(0.81, 4, read)], {"differs": [EVERY]}),
        ("both, named in another order", entering, seconds, {"differs": [EVERY, "daily_check"]}),
        ("the login and the request once more, and Status, named", [REFUSED, lost],
         [REFUSED, lost, *ends[1:], *late], {"differs": [*AGAIN, EVERY]}),
        ("  with what was refused in the step before", [], [*ends[1:], *late],
         {"differs": [*AGAIN, EVERY], "before": [REFUSED, lost]}),
        ("a live step, with more of the same", every(1, 4, read), every(1, 9, read), {"live": 4}),
        ("  every 1.19 s and every second", every(1, 4, read), every(1.19, 4, read), {"live": 4}),
        ("  two requests, in another mix", [read, info, at(1, read), at(1, info)],
         [read, info, at(1, info), at(1, read)], {"live": 4})]
    for what, theirs, ours, how in equal:
        code, out = step(theirs, ours, **how)
        check(f"{what}: equal, exit code 0", code == 0 and "equal " in out, flat(out))
    differ = [
        ("two requests in another order", [info, read], [read, info], {}, "only one has it there"),
        ("one more", [info], [info, read], {}, "the Python one has no such entry there"),
        ("one fewer", [info, read], [info], {}, "the Rust one has no such entry there"),
        ("one more datagram", [info], [info, udp()], {}, "the Rust one, udp entry 1"),
        ("  in a live step", every(1, 4, read), [*every(1, 4, read), udp()], {"live": 4},
         "the Rust one, udp entry 1"),
        ("another first request in a live step", [read, info, at(1, read)],
         [info, read, at(1, read)], {"live": 4}, "only one has it there"),
        ("a request that only one sends in a live step", every(1, 4, read),
         [*every(1, 4, read), at(5, poll)], {"live": 4}, "the Python one has no such entry there"),
        ("a live step, every 1.21 s and every second", every(1, 4, read), every(1.21, 4, read),
         {"live": 4}, "at another rate, the Python one every 1.00 s and the Rust one every 1.21 s"),
        ("  every 0.79 s", every(1, 4, read), every(0.79, 4, read), {"live": 4},
         "at another rate, the Python one every 1.00 s and the Rust one every 0.79 s"),
        ("  only once in one of them", [*every(1, 4, read), info], [read, *every(1, 3, info, 1)],
         {"live": 4}, "at another rate, the Python one every 1.00 s and the Rust one once"),
        ("the daily check, not named", entering, [LOGIN, *one], {}, "/api/fw/update-check"),
        ("  sent by the Rust one", [LOGIN, *one], entering, {}, "/api/fw/update-check"),
        ("  sent by both, and named", entering, entering, {"differs": ["daily_check"]},
         "the Rust one, http entry 2"),
        ("  named, and not there", [LOGIN, *one], [LOGIN, *one], {"differs": ["daily_check"]},
         "daily_check: the Python one did not send it"),
        ("Status every second, not named", [LOGIN, read], seconds, {},
         "the Python one has no such entry there"),
        ("  named, and read once by both", [LOGIN, read], [LOGIN, read], {"differs": [EVERY]},
         f"{EVERY}: the Rust one did not read the status more times"),
        ("  0.5 s apart", [LOGIN, read], [LOGIN, *every(0.5, 7, read)], {"differs": [EVERY]},
         f"{EVERY}: the Rust one read the status every 0.50 s, not every second"),
        ("  1.3 s apart", [LOGIN, read], [LOGIN, *every(1.3, 4, read)], {"differs": [EVERY]},
         f"{EVERY}: the Rust one read the status every 1.30 s, not every second"),
        ("  once in the Rust one and never in the other", [LOGIN], [LOGIN, read],
         {"differs": [EVERY]}, f"{EVERY}: the Rust one read the status once"),
        ("  with another request among them", [LOGIN, read],
         [LOGIN, *every(1, 2, read), at(1.5, poll), *every(1, 2, read, 2)], {"differs": [EVERY]},
         "/poll.cgi"),
        ("the login once more, not named", [REFUSED], [REFUSED, *ends[1:]], {"differs": [AGAIN[1]]},
         f"{AGAIN[1]}: the Rust one sent nothing after that login"),
        ("  named, and not there", [REFUSED, lost], [REFUSED, lost, *late],
         {"differs": [AGAIN[0], EVERY]}, f"{AGAIN[0]}: the Rust one did not log in once more"),
        ("  twice more", [REFUSED], [REFUSED, at(0.5, lost), *ends[1:]], {"differs": AGAIN},
         "the Python one has no such entry there"),
        ("  with nothing after it", [REFUSED, lost], [REFUSED, lost, at(1, LOGIN)],
         {"differs": AGAIN}, f"{AGAIN[1]}: the Rust one sent nothing after that login"),
        ("  with another request after it than the refused one", [REFUSED, lost],
         [REFUSED, lost, at(1, LOGIN), at(1.1, info), *late], {"differs": [*AGAIN, EVERY]},
         f"{AGAIN[1]}: what the Rust one sent after that login is not what was refused"),
        ("  the refused one in the step before", [], [at(1, LOGIN), at(1.1, info), *late],
         {"differs": [*AGAIN, EVERY], "before": [REFUSED, lost]},
         f"{AGAIN[1]}: what the Rust one sent after that login is not what was refused"),
        ("  and the request once more, not named", [REFUSED, lost], [REFUSED, lost, *ends[1:]],
         {"differs": AGAIN[:1]}, "the Python one has no such entry there")]
    for what, theirs, ours, how, why in differ:
        code, out = step(theirs, ours, **how)
        check(f"{what}: different, exit code 1, with the step", code == 1 and why in out
              and "DIFFERENCE     a journey by hand\n  --http\n  in the step 'the last': " in out,
              flat(out))
    code, out = step(entering, entering, ["daily_check"], named=False)
    check("the Python program twice, in a step with a named difference: equal", code == 0,
          flat(out))
    code, out = step([LOGIN, read], seconds, [EVERY], named=False)
    check("  and nothing is taken out: different", code == 1, flat(out))
    refused = False
    try:
        step([info], [info], ["another"])
    except ValueError:
        refused = True
    check("a difference that the script has not cannot be named", refused)

    print("=== what could not be compared of a journey, by hand ===")
    journey = C.Journey("a journey by hand", [], [C.Step("alone", NOTHING, NOTHING)])
    good = {"code": 0, "err": "Its screen:\nplanted", "steps": [[info]]}
    for what, theirs, ours, reasons in (
            ("a program that could not go through it", good, {"failed": "planted"},
             ["the Rust one: planted"]),
            ("another exit code", {**good, "code": 1}, good,
             ["the Python one: it ended with 1, not 0. Its screen:\n  planted"]),
            ("both with another exit code", {**good, "code": 2}, {**good, "code": 3},
             ["the Python one: it ended with 2, not 0", "the Rust one: it ended with 3, not 0"]),
            ("nothing sent", {**good, "steps": [[]]}, {**good, "steps": [[]]},
             ["the Python one: it sent nothing", "the Rust one: it sent nothing"])):
        code, out = told_of(journey, theirs, ours)
        check(f"{what}: exit code 2, with the journey and the reason", code == 2
              and "CANNOT COMPARE a journey by hand\n" in out
              and all(why in out for why in reasons), flat(out))

    print("=== a step that searches, by hand ===")
    for kind, whole in (("udp", udp()), ("http", info)):
        other = {"udp": info, "http": udp()}[kind]
        journey = C.Journey("a journey by hand", [], [
            C.Step("the search", NOTHING, NOTHING, searches=kind),
            C.Step("the rest", NOTHING, NOTHING)])
        for what, theirs, ours, lacking in (
                ("nothing in both", [], [], ["Python", "Rust"]),
                ("only the other kind in both", [other], [other], ["Python", "Rust"]),
                ("nothing in the Python's", [], [whole], ["Python"]),
                ("nothing in the Rust's", [whole], [], ["Rust"])):
            code, out = told_of(journey, *({"code": 0, "err": "", "steps": [first, [whole, info]]}
                                           for first in (theirs, ours)))
            told = [name for name in ("Python", "Rust")
                    if f"the {name} one: in the step 'the search', it has no {kind} entry" in out]
            check(f"with {kind}, {what}: exit code 2, with the step", code == 2 and told == lacking
                  and "CANNOT COMPARE a journey by hand\n" in out, flat(out))
        code, out = told_of(journey, *[{"code": 0, "err": "", "steps": [[whole], [info]]}] * 2)
        check(f"with {kind}, one in both: equal, exit code 0", code == 0 and "equal " in out,
              flat(out))

    print("=== a live step with too little in it, by hand ===")
    read = http(path=STATUS)
    for theirs, ours in itertools.product(range(5), repeat=2):
        # (datagrams are no requests)
        code, out = step(*([*every(1, times, read), udp(), udp()] for times in (theirs, ours)),
                         live=5)
        told = {name: times for name, times in (("Python", theirs), ("Rust", ours)) if
                f"the {name} one: in the step 'the last', which is live, it has fewer than 3 "
                f"requests: {times}\n" in out}
        few = {name: times for name, times in (("Python", theirs), ("Rust", ours)) if times < 3}
        check(f"{theirs} requests and {ours}: " + ("exit code 2, with the step and how many" if few
                                                   else "equal, exit code 0"),
              code == (2 if few else 0) and told == few
              and ("CANNOT COMPARE a journey by hand\n" if few else "equal ") in out, flat(out))
    code, out = step([read], [read])
    check("one of each, in a step that is not live: equal, exit code 0", code == 0, flat(out))

    print("=== the journeys of the script ===")
    check("there are eleven", len(C.JOURNEYS) == 11, str(len(C.JOURNEYS)))
    goes_on = {journey.name: [(one.name, one.live) for one in journey.steps if one.live is not None]
               for journey in C.JOURNEYS}
    whole, six, over_https = ("a recent device, and then another one, up to airView",
                              "a connection to airOS 6, over HTTP",
                              "a connection to airOS 6 over HTTPS, with the TLS of 6.3.26")
    check("four of them have live steps: Graphs for 5 s, Alignment for 3 and airView for 10",
          {name: steps for name, steps in goes_on.items() if steps} == {
              "Stations and Graphs": [("Graphs", 5)], six: [("Alignment", 3)],
              over_https: [("Alignment", 3)], whole: [("Alignment", 3), ("airView", 10)]},
          str(goes_on))
    ends = [(journey.name, one.name, one.ends, one.before) for journey in C.JOURNEYS
            for one in journey.steps if one.ends]
    check("  and airView's, alone, ends with a spectrum, the same one each time", ends == [
        (whole, "airView", "/airviewdata.cgi",
         [("state", {"set": {"airview_period": 3600}})])], str(ends))
    recent = {journey.name: journey for journey in C.JOURNEYS if journey.recent}
    check("one starts with a recent device, whose address both show in its first step",
          [*recent] == [whole] and [one["target"] for one in recent[whole].recent]
          == [recent[whole].steps[0].python.there] == [recent[whole].steps[0].rust.there]
          and recent[whole].recent[0]["target"] != C.ANTENNA, str(recent))
    fronts = {journey.name: (journey.airos, journey.front, journey.args) for journey in C.JOURNEYS
              if journey.front}
    check("one goes over HTTPS, to an airOS 6, with no protocol in its arguments", fronts == {
        over_https: (6, 443, ["--user", C.USER, C.ANTENNA])}, str(fronts))
    searches = {journey.name: [one.searches for one in journey.steps if one.searches]
                for journey in C.JOURNEYS}
    check("the two that search say what each search must send", {name: kinds for name, kinds
          in searches.items() if kinds} == {"the search": ["udp"] * 3,
                                            "the active search": ["udp", "http"]}, str(searches))
    for journey in C.JOURNEYS:
        opened = [one for one in journey.steps if one.stays and one.live is None]
        check(f"{journey.name}: Status open for 3 s, in a step that is not live",
              opened and all(one.stays == 3 and one.rust.there == C.STATUS for one in opened),
              str(opened))
        last = journey.steps[-1]
        check("  and its last step, and no other, leaves both programs", all(
            keys.keys and keys.there is None for keys in (last.python, last.rust)) and not any(
            keys.keys and keys.there is None for one in journey.steps[:-1]
            for keys in (one.python, one.rust)), str(last))
        named = {name for one in journey.steps for name in one.differs}
        check("  and it names only the script's differences", named and named <= {*C.DIFFERENCES},
              str(named))

    print("=== where a live step is cut ===")
    page, spectrum = (json.dumps(http(path=path)) + "\n" for path in (STATUS, C.SPECTRUM))
    of_udp = json.dumps(udp()) + "\n"
    patience, C.PATIENCE = C.PATIENCE, 1
    try:
        for what, first, then, path, expected in (
                ("one whose last line is a status: after its spectrum", [spectrum, page],
                 [spectrum, page, spectrum], C.SPECTRUM, 3),
                ("one whose last line is a spectrum: after the next one", [page, spectrum],
                 [page, of_udp, spectrum, spectrum], C.SPECTRUM, 5),
                ("one with half a line", [page, spectrum[:20]], [spectrum[20:], page], C.SPECTRUM,
                 2),
                ("with any request: after the next one", [page, spectrum], [page], None, 3),
                ("with no spectrum more", [page, spectrum], [page, page], C.SPECTRUM, None),
                ("with no request more", [page, spectrum], [], None, None)):
            journal = write("cut", "".join(first))

            def goes_on(then=then, journal=journal):
                for more in then:
                    time.sleep(0.05)
                    with open(journal, "a", encoding="utf-8") as f:
                        f.write(more)
            with ThreadPoolExecutor(1) as pool:
                writes = pool.submit(goes_on)
                try:
                    found = C.cut(journal, True, path)
                except _apart.Failed as e:
                    found = str(e)
                writes.result()
            check(f"{what}: " + ("it says that no more requests came" if expected is None
                                 else f"{expected} lines"),
                  found == ("no more requests came" if expected is None else expected), str(found))
    finally:
        C.PATIENCE = patience

    print("=== one journey at a time ===")
    running, most, order = [], [], []

    def compare(case):
        running.append(case)
        order.append(case)
        time.sleep(0.05)
        most.append((case, len(running)))
        running.remove(case)
        return None, None
    with contextlib.redirect_stdout(io.StringIO()) as out:
        _apart.verdict([C.JOURNEYS[0], *C.CASES[:3], *C.JOURNEYS[1:3]], lambda case: [], compare,
                       alone=lambda case: isinstance(case, C.Journey))
    names = [text.split(None, 1)[1] for text in out.getvalue().splitlines()[:-1]]
    check("the searches at once, and then the journeys one after another; told in their order",
          {case.name for case in order[:3]} == {case.name for case in C.CASES[:3]}
          and order[3:] == C.JOURNEYS[:3]
          and all(count == 1 for case, count in most if isinstance(case, C.Journey))
          and any(count > 1 for case, count in most if isinstance(case, C.Case))
          and names == [case.name for case in (C.JOURNEYS[0], *C.CASES[:3], *C.JOURNEYS[1:3])],
          str((names, most)))


# -- the TLS of airOS 6.3.26 ---------------------------------------------------------------------

# Clients of the front of that journey, before a web of its own: what each one could agree with it.
CLIENTS = """import json, socket, ssl, sys
sys.path.insert(0, sys.argv[1])
import _apart, compare_journals as C, tls_front
_apart.loopback()
_apart.serve(C.ANTENNA, 80, b"planted")
front = next(journey for journey in C.JOURNEYS if journey.front)
tls_front.say = lambda line: None
offers = tls_front.context(sys.argv[2], *front.tls)
tls_front.listen((C.ANTENNA, front.front), offers, (C.ANTENNA, 80))
found = []
for low, high, ciphers in (("1.2", "1.2", front.tls[3]), ("1.2", "1.3", "DEFAULT"),
                           ("1.3", "1.3", "DEFAULT"),
                           ("1.2", "1.2", "ECDHE-RSA-AES128-GCM-SHA256")):
    client = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    client.check_hostname, client.verify_mode = False, ssl.CERT_NONE
    client.set_ciphers(ciphers)
    client.minimum_version, client.maximum_version = (tls_front.VERSIONS[v] for v in (low, high))
    try:
        with socket.create_connection((C.ANTENNA, front.front), timeout=10) as web, \\
                client.wrap_socket(web) as tls:
            tls.sendall(b"GET / HTTP/1.1\\r\\n\\r\\n")
            found.append([tls.version(), tls.cipher()[0], tls.recv(100).decode()])
    except OSError as e:
        found.append(type(e).__name__)
print(json.dumps(found))
"""


def as_airos_6():
    print("=== the TLS front of the journey of airOS 6 over HTTPS ===")
    folder = os.path.join(BOX, "tls")
    os.makedirs(folder)
    r = subprocess.run(["unshare", "-rn", sys.executable, "-c", CLIENTS, HERE, folder], text=True,
                       capture_output=True, timeout=120)
    taken = ["TLSv1.2", "ECDHE-RSA-AES256-GCM-SHA384", "planted"]
    found = json.loads(r.stdout) if r.returncode == 0 else r.stderr
    check("it takes TLS 1.2 with the cipher of 6.3.26, also from a client that has more",
          found[:2] == [taken, taken], str(found))
    check("  and it refuses TLS 1.3 alone, and another cipher",
          len(found) == 4 and all(isinstance(one, str) for one in found[2:]), str(found))


# -- the script, with stand-ins ------------------------------------------------------------------

# In the simulator's place: its journal has the lines that each connection sends it. HOW says what
# is wrong with it. Like the real one, it ends when its standard input does.
SIMULATOR = """import os, socket, sys, threading
how = os.environ["HOW"]
args = dict(zip(sys.argv[1:], sys.argv[2:]))
if how == "ends at once":
    sys.exit("planted: it cannot start")

def listen():
    web = socket.create_server((args["--mgmt-ip"], int(args["--port"])))
    while True:
        with web.accept()[0] as client:
            lines = client.makefile(encoding="utf-8").read()
            if how == "ends later":
                print("planted: it ends", file=sys.stderr, flush=True)
                os._exit(3)
            with open(args["--journal"], "a", encoding="utf-8") as journal:
                journal.write(lines[:-9] if how == "cuts its journal" else lines)

if how != "is deaf":
    threading.Thread(target=listen, daemon=True).start()
sys.stdin.read()
"""
# In the place of a program: it sends that simulator the lines that SAYS has for it.
PROGRAM = f"""import json, os, socket, sys
says = json.loads(os.environ["SAYS"])[WHO]
with socket.create_connection(({C.ANTENNA!r}, 80)) as web:
    web.sendall("".join(json.dumps(entry) + "\\n" for entry in says["journal"]).encode())
    web.shutdown(socket.SHUT_WR)
    web.recv(1)
if says["code"] is None:
    sys.stdin = open(os.pipe()[0])
    sys.stdin.read()
print("planted: it says so", file=sys.stderr)
sys.exit(says["code"])
"""
BUILT = "2026-01-02 03:04"
FIRST = C.CASES[0].name
GOOD = ([http()], 0)                   # what a program sends, and its exit code


def write(path, text, mode=0o644, when=None):
    """A file of the box, as old as `when` says, if it does; returns its path."""
    path = os.path.join(BOX, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, mode)
    if when:
        seconds = time.mktime(time.strptime(when, "%Y-%m-%d %H:%M"))
        os.utime(path, (seconds, seconds))
    return path


def box():
    """The script, and what it runs; the paths of the simulator and of the Rust program, and the
    command in that one's place."""
    for name in ("_apart.py", "_binary.py", "compare_journals.py", "tls_front.py"):
        os.makedirs(os.path.join(BOX, "tests"), exist_ok=True)
        shutil.copy(os.path.join(HERE, name), os.path.join(BOX, "tests"))
    stand_in = write("simulator.py", SIMULATOR)
    debug = write(f"rust/target/debug/{NAME}", "#!/bin/sh\nexec "
                  f'{shlex.join([sys.executable, "-I", stand_in])} "$@"\n', 0o755, BUILT)
    source = write("rust/src/lib.rs", "", when="2026-01-01 03:04")
    write(f"rust/target/debug/{NAME}.d", f"{debug}: {source}\n")
    # (without an __init__.py, an airos_tui installed elsewhere would go before this one)
    write("airos_tui/__init__.py", "")
    write("airos_tui/__main__.py", PROGRAM.replace("WHO", "0"))
    command = shlex.join([sys.executable, write("program.py", PROGRAM.replace("WHO", "1"))])
    rust = write("rust/target/debug/airos-tui", f'#!/bin/sh\nexec {command} "$@"\n', 0o755, BUILT)
    write("rust/target/debug/airos-tui.d", f"{rust}: {source}\n")
    return debug, rust, command


def stood_in(program, *args, theirs=GOOD, ours=GOOD, how="", **env):
    """How the box's script runs on FIRST, with that in the Rust program's place (none: the box's
    own), and with what each program sends and its exit code."""
    says = json.dumps([{"journal": journal, "code": code} for journal, code in (theirs, ours)])
    env = {**{k: v for k, v in os.environ.items() if k not in ("AIROS_SIM_BIN", "AIROS_TUI_BIN")},
           "HOW": how, "SAYS": says, **env}
    place = [] if program is None else ["--rust", program]
    return {"args": [sys.executable, os.path.join(BOX, "tests", "compare_journals.py"), *place,
                     *(args or [FIRST])], "env": env, "text": True, "stdout": subprocess.PIPE,
            "stderr": subprocess.STDOUT}


def script(program, *args, **how):
    """It, run: its exit code and its output."""
    r = subprocess.run(**stood_in(program, *args, **how), timeout=600)
    return r.returncode, r.stdout


def stand_ins():
    print("=== the script, with stand-ins for the simulator and the programs ===")
    debug, rust, program = box()
    code, out = script(program, theirs=([http(), udp(), udp()], 0), ours=([udp(), http(seq=9)], 0))
    check("equal journals: exit code 0, and first what it runs and when it was built", code == 0
          and out.splitlines()[:3] == [f"in the Rust program's place: {program}",
                                       f"its simulator: {debug} (built {BUILT})",
                                       f"equal          {FIRST}"], flat(out))
    moved = [http(headers=HEADERS[::-1])]
    code, out = script(program, ours=(moved, 0))
    check("a header in another place: exit code 1, with the case and both lines", code == 1
          and f"DIFFERENCE     {FIRST}\n" in out and line(http()) in out and line(moved[0]) in out,
          flat(out))
    code, out = script(None)
    check("with no --rust, the debug build of the Rust program: equal journals, exit code 0, and "
          "first the path of both and when each was built", code == 0
          and out.splitlines()[:3] == [f"the Rust program: {rust} (built {BUILT})",
                                       f"its simulator: {debug} (built {BUILT})",
                                       f"equal          {FIRST}"], flat(out))
    code, out = script(None, ours=(moved, 0))
    check("  and a header that it alone sends in another place: exit code 1, with its line as the "
          "Rust one's", code == 1 and f"the Python one, http entry 1: {line(http())}\n" in out
          and f"the Rust one, http entry 1: {line(moved[0])}\n" in out, flat(out))
    cases = [
        ("a simulator that ends as it starts", {"how": "ends at once"},
         "the simulator does not listen: planted: it cannot start"),
        ("one that ends by itself later", {"how": "ends later"},
         "the simulator ended by itself: planted: it ends"),
        ("a journal that is cut", {"how": "cuts its journal"},
         "the simulator's journal cannot be read: JSONDecodeError"),
        ("the named entry is not there", {"theirs": ([http(path="/")], 0),
                                          "ours": ([http(path="/")], 0)},
         "the simulator's journal has no entry like"),
        ("another exit code", {"ours": ([http()], 1)},
         "the Rust one: it ended with 1, not 0\n  planted: it says so"),
        ("a command that is not there", {"program": os.path.join(BOX, "nothing")},
         "FileNotFoundError"),
        ("unshare, not allowed", {"PATH": os.pathsep.join([os.path.join(BOX, "bin"),
                                                           os.environ["PATH"]])},
         "unshare: planted: Operation not permitted")]
    write("bin/unshare", "#!/bin/sh\necho 'unshare: planted: Operation not permitted' >&2\n"
          "exit 1\n", 0o755)
    with ThreadPoolExecutor(2) as pool:
        results = pool.map(lambda case: script(**{"program": program, **case[1]}), cases)
    for (what, _, why), (code, out) in zip(cases, results):
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {FIRST}\n" in out and why in out, flat(out))
    empty = os.path.join(BOX, "empty")
    os.makedirs(empty)
    code, out = script(program, PATH=empty)
    check("no unshare: exit code 2, it says so, and nothing starts", code == 2
          and out == "cannot compare: there is no unshare\n", flat(out))
    tools = ("unshare", "ip", "openssl", "tmux", "dialog")
    for missing in ("tmux", "dialog"):
        for tool in tools:
            if tool != missing:
                write(f"no-{missing}/{tool}", "#!/bin/sh\n", 0o755)
        code, out = script(program, C.JOURNEYS[0].name, PATH=os.path.join(BOX, f"no-{missing}"))
        check(f"a journey with no {missing}: exit code 2, it says so, and nothing starts",
              code == 2 and out == f"cannot compare: there is no {missing}\n", flat(out))
    for what, args, said in (
            ("a case that there is not", ["no such case"], "no case has that name"),
            ("no command in the Rust program's place", ["--rust", "", FIRST],
             "--rust needs a command")):
        code, out = script(program, *args)
        check(f"{what}: exit code 2, and it says so", code == 2 and said in out, flat(out))

    with tempfile.TemporaryDirectory(prefix="j") as folder:
        process = subprocess.Popen(**stood_in(program, ours=([http()], None), TMPDIR=folder))
        late, busy = time.monotonic() + 60, []
        while not any("program.py" in one for one in busy) and time.monotonic() < late:
            time.sleep(0.05)
            # (the script has the program's name too, in its arguments)
            busy = [one for one in left(folder) if "--inside" not in one]
        process.terminate()                  # (it alone, and not what it started)
        out, _ = process.communicate(timeout=60)
        check("a SIGTERM to the script in the middle of a search: exit code 130, and it compares "
              "nothing", process.returncode == 130 and "1 cases in" not in out
              and "Traceback" not in out, f"{process.returncode} {flat(out)}")
        check("  with a program and the simulator running", all(
            any(name in one for one in busy) for name in ("program.py", "simulator.py")), str(busy))
        check("  and nothing of it is left", left(folder) == [], str(left(folder)))

    # (with less patience, for what never comes)
    apart = os.path.join(BOX, "tests", "_apart.py")
    text = open(apart, encoding="utf-8").read()
    hasty = re.sub(r"^PATIENCE = \d+", "PATIENCE = 8", text, flags=re.M)
    check("(the box's copy has less patience)", hasty != text)
    write("tests/_apart.py", hasty)
    with ThreadPoolExecutor(2) as pool:
        deaf, endless = pool.map(lambda kw: script(program, **kw), (
            {"how": "is deaf"}, {"ours": ([http()], None)}))
    for what, (code, out), why in (
            ("a simulator that never listens", deaf, "the simulator does not listen: "),
            ("a program that never ends", endless, "the Rust one: it did not end in 8 s")):
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {FIRST}\n" in out and why in out, flat(out))


# -- the script, on the Rust simulator -------------------------------------------------------------

# In the place of the Python program: it goes through every step, and then it does not end, not even
# as its terminal is closed.
ENDLESS = """import signal, subprocess, sys, time
signal.signal(signal.SIGHUP, signal.SIG_IGN)
subprocess.run([sys.executable, "-m", "airos_tui", *sys.argv[1:]])
print("planted: it does not end", flush=True)
time.sleep(1000)
"""
# The journey of these tests
SIX = next(journey.name for journey in C.JOURNEYS if journey.airos == 6)


def command(tests, program, *cases):
    """The script of that folder, with the real simulator and that in the Rust program's place."""
    return {"args": [sys.executable, os.path.join(tests, "compare_journals.py"), "--rust",
                     shlex.join(program), *cases], "text": True,
            "env": {**os.environ, "AIROS_SIM_BIN": SIM_CMD[0]}, "stdout": subprocess.PIPE,
            "stderr": subprocess.STDOUT}


def left(folder):
    """What is left of the script's cases, whose folders are in that one: them, and the processes
    that were started with one of them in their arguments or in their environment."""
    found = os.listdir(folder)
    for process in filter(str.isdigit, os.listdir("/proc")):
        for what in ("cmdline", "environ"):
            with contextlib.suppress(OSError):
                if f"{folder}/airos-tui-apart-".encode() in open(f"/proc/{process}/{what}",
                                                                 "rb").read():
                    found.append(open(f"/proc/{process}/cmdline").read().replace("\0", " "))
    return found


def whole():
    print("=== the script, on the Rust simulator ===")

    def real(*program, cases=()):
        """It, with that in the Rust program's place: its exit code, its output, and what it says of
        each case."""
        r = subprocess.run(**command(HERE, [sys.executable, *program], *cases), timeout=900)
        return r.returncode, r.stdout, {
            case.name: said for case in everything for said in ("equal", "DIFFERENCE")
            if f"\n{said:<15}{case.name}\n" in r.stdout}

    everything = [*C.CASES, *C.JOURNEYS]
    code, out, said = real("-m", "airos_tui")
    check("the Python program twice: equal in every search and in every journey, exit code 0",
          code == 0 and said == {case.name: "equal" for case in everything}, flat(out))

    def copy(name, path, old, new):
        """A copy of the program with that in one of its files, in the place of that."""
        folder = os.path.join(BOX, name, "airos_tui")
        shutil.copytree(PACKAGE, folder, ignore=shutil.ignore_patterns("__pycache__"))
        path = os.path.join(folder, *path)
        text = open(path, encoding="utf-8").read()
        check(f"(the copy {name} has its change)", text.count(old) == 1)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text.replace(old, new))
        return folder
    agent, accept = '"User-Agent": USER_AGENT', '"Accept": "*/*"'
    moved = copy("moved", ("device", "discovery.py"), f"{agent}, {accept}", f"{accept}, {agent}")
    code, out, said = real(moved, cases=[case.name for case in C.CASES])
    asks = {case.name: any(like["kind"] == "http" for entries in case.must_have.values()
                           for like in entries) for case in C.CASES}
    check("a copy of it that sends a header in another place: different in each case with a "
          "request, and in no other, exit code 1", code == 1 and set(asks.values()) == {True, False}
          and said == {name: "DIFFERENCE" if any_request else "equal"
                       for name, any_request in asks.items()}
          and set(re.findall(r"they differ in (.*):$", out, re.M)) == {"headers"}, flat(out))
    reads = '        self.status = self.dev.status()\n        ntp = date_settings('
    twice = copy("twice", ("screens", "app.py"), reads, reads.replace(
        "        ntp", "        self.dev.status()\n        ntp"))
    code, out, said = real(twice, cases=[SIX])
    check("a copy of it that reads the status once more on entering Status: different, with that "
          "request and in that step, exit code 1", code == 1 and said == {SIX: "DIFFERENCE"}
          and "in the step 'connecting, and Status': only one has it there:\n" in out
          and "the Python one has no such entry there\n" in out
          and out.count('"path": "/status.cgi"') == 1, flat(out))
    ends_badly()


def ends_badly():
    """Programs that do not go through their steps, with less patience, and Ctrl+C in the middle of
    a journey: what is said, and that nothing is left."""
    print("=== a journey that cannot be gone through, and what is left of it ===")
    tests = os.path.join(BOX, "hasty", "tests")
    shutil.copytree(PACKAGE, os.path.join(BOX, "hasty", "airos_tui"),
                    ignore=shutil.ignore_patterns("__pycache__"))
    os.makedirs(tests)
    for name in ("_apart.py", "_binary.py", "compare_journals.py", "tls_front.py"):
        shutil.copy(os.path.join(HERE, name), tests)
    apart = os.path.join(tests, "_apart.py")
    text = open(apart, encoding="utf-8").read()
    with open(apart, "w", encoding="utf-8") as f:
        f.write(re.sub(r"^PATIENCE = \d+", "PATIENCE = 20", text, flags=re.M))
    endless = [sys.executable, write("endless.py", ENDLESS)]
    silent = ["sh", "-c", "echo planted: its screen; exec sleep 1000"]
    for what, program, step, why, screen in (
            ("a program that does not show what it must", silent, "connecting, and Status",
             "'Esc back' did not come in 20 s", "planted: its screen"),
            ("one that does not end, not even with its terminal", endless, "leaving",
             "it did not end in 20 s", "planted: it does not end")):
        with tempfile.TemporaryDirectory(prefix="j") as folder:   # (a socket's path must be short)
            how = command(tests, program, SIX)
            how["env"]["TMPDIR"] = folder
            r = subprocess.run(**how, timeout=300)
            check(f"{what}: exit code 2, with its step, the reason and its screen",
                  r.returncode == 2 and f"CANNOT COMPARE {SIX}\n" in r.stdout
                  and f"the Rust one: in the step {step!r}, {why}. Its screen:\n" in r.stdout
                  and screen in r.stdout and "the Python one:" not in r.stdout, flat(r.stdout))
            check("  and nothing of it is left", left(folder) == [], str(left(folder)))
    with tempfile.TemporaryDirectory(prefix="j") as folder:
        how = command(HERE, [sys.executable, "-m", "airos_tui"], SIX)
        how["env"]["TMPDIR"] = folder
        process = subprocess.Popen(**how, start_new_session=True)
        late, sent = time.monotonic() + 60, []
        while len(sent) < 2 and time.monotonic() < late:
            time.sleep(0.05)
            sent = [case for case in os.listdir(folder) for path in [os.path.join(
                folder, case, "journal")] if os.path.exists(path) and os.path.getsize(path)]
        busy = left(folder)
        os.killpg(process.pid, signal.SIGINT)            # (what a terminal does with Ctrl+C)
        out, _ = process.communicate(timeout=60)
        check("Ctrl+C in the middle of a journey: exit code 130, and it compares nothing",
              process.returncode == 130 and "1 cases in" not in out and "Traceback" not in out,
              f"{process.returncode} {flat(out)}")
        check("  with both programs, tmux and the simulator running", len(sent) == 2 and all(
            any(name in one for one in busy) for name in ("tmux", "airos_tui", NAME)), str(busy))
        check("  and nothing of it is left", left(folder) == [], str(left(folder)))


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    os.makedirs(BOX)
    try:
        may_differ()
        may_not_differ()
        said()
        other_web()
        not_compared()
        in_steps()
        as_airos_6()
        stand_ins()
        if RUST_SIM:
            whole()
        else:
            print("(the script on the Rust simulator: with AIROS_SIM=rust)")
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
